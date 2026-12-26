use openribbon_core::{Command, KeybindEntry, WindowId};
use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{mpsc::Sender, Arc, Mutex, OnceLock};
use windows::Win32::Foundation::{HINSTANCE, LPARAM, LRESULT, WPARAM};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::Accessibility::{SetWinEventHook, UnhookWinEvent, HWINEVENTHOOK};
use windows::Win32::UI::Input::KeyboardAndMouse::{
    GetAsyncKeyState, VK_CONTROL, VK_LCONTROL, VK_LMENU, VK_LSHIFT, VK_LWIN, VK_MENU, VK_RCONTROL,
    VK_RMENU, VK_RSHIFT, VK_RWIN, VK_SHIFT,
};
use windows::Win32::UI::WindowsAndMessaging::{
    CallNextHookEx, DispatchMessageW, GetMessageW, SetWindowsHookExW, TranslateMessage,
    UnhookWindowsHookEx, EVENT_OBJECT_DESTROY, EVENT_OBJECT_HIDE, EVENT_OBJECT_SHOW,
    EVENT_OBJECT_UNCLOAKED, EVENT_SYSTEM_FOREGROUND, EVENT_SYSTEM_MINIMIZEEND,
    EVENT_SYSTEM_MINIMIZESTART, EVENT_SYSTEM_MOVESIZEEND, EVENT_SYSTEM_MOVESIZESTART, HHOOK,
    KBDLLHOOKSTRUCT, MSG, MSLLHOOKSTRUCT, WH_KEYBOARD_LL, WH_MOUSE_LL, WINEVENT_OUTOFCONTEXT,
    WM_KEYDOWN, WM_LBUTTONDOWN, WM_LBUTTONUP, WM_MOUSEHWHEEL, WM_MOUSEMOVE, WM_MOUSEWHEEL,
    WM_SYSKEYDOWN,
};

#[derive(Debug, Clone)]
pub enum PlatformEvent {
    Command(Command),
    PanDelta(f64),
    WindowShow(WindowId),
    WindowMinimize(WindowId),
    WindowDestroy(WindowId),
    WindowFocus(WindowId),
    WindowMoveSizeStart(WindowId),
    WindowMoveSizeEnd(WindowId),
    MouseLeftDown,
    DragMove { x: i32, y: i32 },
    DragEnd { x: i32, y: i32 },
}

static IS_DRAGGING: AtomicBool = AtomicBool::new(false);
static LBTN_DOWN: AtomicBool = AtomicBool::new(false);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
struct Chord {
    ctrl: bool,
    alt: bool,
    shift: bool,
    win: bool,
    vk: u32,
}

struct HookState {
    tx: Sender<PlatformEvent>,
    binds: HashMap<Chord, Command>,
    scroll_pan_enabled: bool,
    scroll_sensitivity: f64,
}

static HOOK_STATE: OnceLock<Arc<Mutex<HookState>>> = OnceLock::new();

fn parse_vk(token: &str) -> Option<u32> {
    match token.to_ascii_lowercase().as_str() {
        "left" => Some(0x25),
        "up" => Some(0x26),
        "right" => Some(0x27),
        "down" => Some(0x28),
        "space" => Some(0x20),
        "oem4" | "[" => Some(0xDB),
        "oem5" | "\\" => Some(0xDC),
        "oem6" | "]" => Some(0xDD),
        s if s.len() == 1 => {
            let b = s.as_bytes()[0].to_ascii_uppercase();
            if b.is_ascii_alphanumeric() {
                Some(b as u32)
            } else {
                None
            }
        }
        _ => None,
    }
}

fn parse_chord(s: &str) -> Option<Chord> {
    let mut chord = Chord {
        ctrl: false,
        alt: false,
        shift: false,
        win: false,
        vk: 0,
    };
    for part in s.split('+') {
        match part.trim().to_ascii_lowercase().as_str() {
            "ctrl" | "control" => chord.ctrl = true,
            "alt" | "opt" | "option" => chord.alt = true,
            "shift" => chord.shift = true,
            "win" | "super" | "cmd" => chord.win = true,
            other => chord.vk = parse_vk(other)?,
        }
    }
    if chord.vk != 0 {
        Some(chord)
    } else {
        None
    }
}

fn build_bind_map(entries: &[KeybindEntry]) -> HashMap<Chord, Command> {
    let mut map = HashMap::new();
    for e in entries {
        if let Some(c) = parse_chord(&e.chord) {
            map.insert(c, e.command.clone());
        }
    }
    // Earlier config files stored the entire shortcut list. Respect existing
    // chords (including aliases) and explicit remaps of the new commands.
    if map
        .values()
        .any(|cmd| matches!(cmd, Command::SetLayout { .. }))
        && !map
            .values()
            .any(|cmd| matches!(cmd, Command::GridSwap { .. }))
    {
        for entry in openribbon_core::config::default_keybinds() {
            if let Command::GridSwap { .. } = entry.command {
                if let Some(chord) = parse_chord(&entry.chord) {
                    map.entry(chord).or_insert(entry.command);
                }
            }
        }
    }
    map
}

#[test]
fn grid_swap_upgrade_respects_custom_chords() {
    use openribbon_core::{Config, Direction};
    let mut entries = Config::default().keybinds;
    let left = parse_chord("Win+Alt+Shift+Left").unwrap();
    let right = parse_chord("Win+Alt+Shift+Right").unwrap();
    assert!(matches!(
        build_bind_map(&entries)[&left],
        Command::GridSwap {
            dir: Direction::West
        }
    ));
    entries.retain(|e| !matches!(e.command, Command::GridSwap { .. }));
    entries.push(KeybindEntry {
        chord: "Shift+Alt+Win+Left".into(),
        command: Command::ToggleFloat,
    });
    let binds = build_bind_map(&entries);
    assert!(matches!(binds[&left], Command::ToggleFloat));
    assert!(matches!(
        binds[&right],
        Command::GridSwap {
            dir: Direction::East
        }
    ));
    assert!(build_bind_map(&[]).is_empty());
}

pub fn update_hook_config(entries: &[KeybindEntry], scroll_enabled: bool, sensitivity: f64) {
    if let Some(state) = HOOK_STATE.get() {
        if let Ok(mut guard) = state.lock() {
            guard.binds = build_bind_map(entries);
            guard.scroll_pan_enabled = scroll_enabled;
            guard.scroll_sensitivity = sensitivity;
        }
    }
}

fn is_down(vk: i32) -> bool {
    unsafe { (GetAsyncKeyState(vk) as u16 & 0x8000) != 0 }
}

unsafe extern "system" fn kb_proc(code: i32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    if code >= 0 && (wparam.0 as u32 == WM_KEYDOWN || wparam.0 as u32 == WM_SYSKEYDOWN) {
        let kb = &*(lparam.0 as *const KBDLLHOOKSTRUCT);
        let chord = Chord {
            ctrl: is_down(VK_CONTROL.0 as i32)
                || is_down(VK_LCONTROL.0 as i32)
                || is_down(VK_RCONTROL.0 as i32),
            alt: is_down(VK_MENU.0 as i32)
                || is_down(VK_LMENU.0 as i32)
                || is_down(VK_RMENU.0 as i32),
            shift: is_down(VK_SHIFT.0 as i32)
                || is_down(VK_LSHIFT.0 as i32)
                || is_down(VK_RSHIFT.0 as i32),
            win: is_down(VK_LWIN.0 as i32) || is_down(VK_RWIN.0 as i32),
            vk: kb.vkCode,
        };
        if let Some(state) = HOOK_STATE.get() {
            if let Ok(guard) = state.lock() {
                if let Some(cmd) = guard.binds.get(&chord) {
                    tracing::info!("Hotkey matched: {:?} -> {:?}", chord, cmd);
                    let _ = guard.tx.send(PlatformEvent::Command(cmd.clone()));
                    return LRESULT(1);
                }
            }
        }
    }
    CallNextHookEx(HHOOK::default(), code, wparam, lparam)
}

unsafe extern "system" fn mouse_proc(code: i32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    let msg = wparam.0 as u32;
    if code >= 0 {
        if msg == WM_LBUTTONDOWN {
            LBTN_DOWN.store(true, Ordering::Relaxed);
            if let Some(state) = HOOK_STATE.get() {
                if let Ok(guard) = state.lock() {
                    let _ = guard.tx.send(PlatformEvent::MouseLeftDown);
                }
            }
        } else if msg == WM_MOUSEMOVE
            && (IS_DRAGGING.load(Ordering::Relaxed) || LBTN_DOWN.load(Ordering::Relaxed))
        {
            let ms = &*(lparam.0 as *const MSLLHOOKSTRUCT);
            if let Some(state) = HOOK_STATE.get() {
                if let Ok(guard) = state.lock() {
                    let _ = guard.tx.send(PlatformEvent::DragMove {
                        x: ms.pt.x,
                        y: ms.pt.y,
                    });
                }
            }
        } else if msg == WM_LBUTTONUP {
            let was_dragging = IS_DRAGGING.swap(false, Ordering::Relaxed)
                || LBTN_DOWN.swap(false, Ordering::Relaxed);
            if was_dragging {
                let ms = &*(lparam.0 as *const MSLLHOOKSTRUCT);
                if let Some(state) = HOOK_STATE.get() {
                    if let Ok(guard) = state.lock() {
                        let _ = guard.tx.send(PlatformEvent::DragEnd {
                            x: ms.pt.x,
                            y: ms.pt.y,
                        });
                    }
                }
            }
        } else if msg == WM_MOUSEWHEEL || msg == WM_MOUSEHWHEEL {
            let alt_down = is_down(VK_MENU.0 as i32);
            if alt_down {
                let ms = &*(lparam.0 as *const MSLLHOOKSTRUCT);
                let wheel_delta = ((ms.mouseData >> 16) as i16) as f64;
                if let Some(state) = HOOK_STATE.get() {
                    if let Ok(guard) = state.lock() {
                        if guard.scroll_pan_enabled {
                            // Negative wheel delta scrolls right along the strip.
                            let px = -wheel_delta * 1.2 * guard.scroll_sensitivity;
                            let _ = guard.tx.send(PlatformEvent::PanDelta(px));
                            return LRESULT(1);
                        }
                    }
                }
            }
        }
    }
    CallNextHookEx(HHOOK::default(), code, wparam, lparam)
}

unsafe extern "system" fn win_event_proc(
    _hook: HWINEVENTHOOK,
    event: u32,
    hwnd: windows::Win32::Foundation::HWND,
    id_object: i32,
    _id_child: i32,
    _thread: u32,
    _time: u32,
) {
    if id_object != 0 || hwnd.0.is_null() {
        return;
    }
    let id = hwnd.0 as WindowId;
    let ev = match event {
        EVENT_OBJECT_SHOW | EVENT_OBJECT_UNCLOAKED | EVENT_SYSTEM_MINIMIZEEND => {
            PlatformEvent::WindowShow(id)
        }
        EVENT_SYSTEM_MINIMIZESTART => PlatformEvent::WindowMinimize(id),
        EVENT_OBJECT_DESTROY | EVENT_OBJECT_HIDE => PlatformEvent::WindowDestroy(id),
        EVENT_SYSTEM_FOREGROUND => PlatformEvent::WindowFocus(id),
        EVENT_SYSTEM_MOVESIZESTART => {
            IS_DRAGGING.store(true, Ordering::Relaxed);
            PlatformEvent::WindowMoveSizeStart(id)
        }
        EVENT_SYSTEM_MOVESIZEEND => {
            IS_DRAGGING.store(false, Ordering::Relaxed);
            PlatformEvent::WindowMoveSizeEnd(id)
        }
        _ => return,
    };
    if let Some(state) = HOOK_STATE.get() {
        if let Ok(guard) = state.lock() {
            let _ = guard.tx.send(ev);
        }
    }
}

pub fn spawn_hook_thread(
    tx: Sender<PlatformEvent>,
    entries: Vec<KeybindEntry>,
    scroll_enabled: bool,
    scroll_sensitivity: f64,
) {
    let _ = HOOK_STATE.set(Arc::new(Mutex::new(HookState {
        tx,
        binds: build_bind_map(&entries),
        scroll_pan_enabled: scroll_enabled,
        scroll_sensitivity,
    })));

    std::thread::spawn(move || unsafe {
        let hmod: HINSTANCE = GetModuleHandleW(None).map(|m| m.into()).unwrap_or_default();
        let kb = match SetWindowsHookExW(WH_KEYBOARD_LL, Some(kb_proc), hmod, 0) {
            Ok(h) => {
                tracing::info!("WH_KEYBOARD_LL installed");
                Some(h)
            }
            Err(e) => {
                tracing::error!("WH_KEYBOARD_LL failed: {e}");
                None
            }
        };
        let ms = match SetWindowsHookExW(WH_MOUSE_LL, Some(mouse_proc), hmod, 0) {
            Ok(h) => {
                tracing::info!("WH_MOUSE_LL installed");
                Some(h)
            }
            Err(e) => {
                tracing::error!("WH_MOUSE_LL failed: {e}");
                None
            }
        };
        let ev_show = SetWinEventHook(
            EVENT_OBJECT_DESTROY,
            EVENT_OBJECT_HIDE,
            None,
            Some(win_event_proc),
            0,
            0,
            WINEVENT_OUTOFCONTEXT,
        );
        let ev_uncloak = SetWinEventHook(
            EVENT_OBJECT_UNCLOAKED,
            EVENT_OBJECT_UNCLOAKED,
            None,
            Some(win_event_proc),
            0,
            0,
            WINEVENT_OUTOFCONTEXT,
        );
        let ev_fg = SetWinEventHook(
            EVENT_SYSTEM_FOREGROUND,
            EVENT_SYSTEM_MINIMIZEEND,
            None,
            Some(win_event_proc),
            0,
            0,
            WINEVENT_OUTOFCONTEXT,
        );

        let mut msg = MSG::default();
        while GetMessageW(&mut msg, None, 0, 0).as_bool() {
            let _ = TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }

        if let Some(h) = kb {
            let _ = UnhookWindowsHookEx(h);
        }
        if let Some(h) = ms {
            let _ = UnhookWindowsHookEx(h);
        }
        let _ = UnhookWinEvent(ev_show);
        let _ = UnhookWinEvent(ev_uncloak);
        let _ = UnhookWinEvent(ev_fg);
    });
}
