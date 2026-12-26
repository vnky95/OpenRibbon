use openribbon_core::{Rect, RuleAction, WindowId, WindowPlacement, WindowRule};
use std::collections::{HashMap, HashSet};
use std::ffi::c_void;
use std::mem::size_of;
use windows::Win32::Foundation::{CloseHandle, BOOL, HANDLE, HWND, LPARAM, RECT, TRUE};
use windows::Win32::Graphics::Dwm::{
    DwmGetWindowAttribute, DwmSetWindowAttribute, DWMWA_BORDER_COLOR, DWMWA_CLOAK, DWMWA_CLOAKED,
    DWMWA_COLOR_DEFAULT, DWMWA_EXTENDED_FRAME_BOUNDS,
};
use windows::Win32::Graphics::Gdi::{
    EnumDisplayMonitors, GetMonitorInfoW, MonitorFromWindow, HDC, HMONITOR, MONITORINFO,
    MONITOR_DEFAULTTONEAREST,
};
use windows::Win32::Security::{GetTokenInformation, TokenElevation, TOKEN_ELEVATION, TOKEN_QUERY};
use windows::Win32::System::Threading::{
    GetCurrentProcess, OpenProcess, OpenProcessToken, QueryFullProcessImageNameW,
    PROCESS_NAME_WIN32, PROCESS_QUERY_LIMITED_INFORMATION,
};
use windows::Win32::UI::HiDpi::{
    SetProcessDpiAwarenessContext, DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2,
};
use windows::Win32::UI::WindowsAndMessaging::{
    BeginDeferWindowPos, DeferWindowPos, EndDeferWindowPos, EnumWindows, FindWindowW,
    GetClassNameW, GetForegroundWindow, GetSystemMetrics, GetWindow, GetWindowLongW,
    GetWindowPlacement, GetWindowRect, GetWindowTextW, GetWindowThreadProcessId, IsIconic,
    IsWindow, IsWindowVisible, IsZoomed, SetForegroundWindow, SetWindowPos, ShowWindow,
    GWL_EXSTYLE, GWL_STYLE, GW_OWNER, HWND_TOP, HWND_TOPMOST, SM_CXVIRTUALSCREEN,
    SM_XVIRTUALSCREEN, SWP_HIDEWINDOW, SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOSIZE, SWP_NOZORDER,
    SWP_SHOWWINDOW, SW_SHOWMINNOACTIVE, SW_SHOWNOACTIVATE, WINDOWPLACEMENT, WS_CAPTION, WS_CHILD,
    WS_EX_NOACTIVATE, WS_EX_TOOLWINDOW, WS_THICKFRAME,
};

#[derive(Debug, Clone)]
pub struct MonitorInfo {
    pub id: isize,
    pub monitor_area: Rect,
    pub work_area: Rect,
}

pub fn enable_dpi_awareness() {
    unsafe {
        let _ = SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
    }
}

pub fn enumerate_monitors() -> Vec<MonitorInfo> {
    unsafe extern "system" fn callback(
        hmon: HMONITOR,
        _hdc: HDC,
        _rect: *mut RECT,
        data: LPARAM,
    ) -> BOOL {
        let list = &mut *(data.0 as *mut Vec<MonitorInfo>);
        let mut mi = MONITORINFO {
            cbSize: size_of::<MONITORINFO>() as u32,
            ..Default::default()
        };
        if GetMonitorInfoW(hmon, &mut mi).as_bool() {
            let m = mi.rcMonitor;
            let r = mi.rcWork;
            list.push(MonitorInfo {
                id: hmon.0 as isize,
                monitor_area: Rect::new(m.left, m.top, m.right - m.left, m.bottom - m.top),
                work_area: Rect::new(r.left, r.top, r.right - r.left, r.bottom - r.top),
            });
        }
        TRUE
    }

    let mut monitors = Vec::new();
    unsafe {
        let _ = EnumDisplayMonitors(
            HDC::default(),
            None,
            Some(callback),
            LPARAM(&mut monitors as *mut _ as isize),
        );
    }
    monitors
}

pub fn monitor_for_window(win: WindowId) -> isize {
    unsafe { MonitorFromWindow(HWND(win as *mut c_void), MONITOR_DEFAULTTONEAREST).0 as isize }
}

pub fn foreground_window() -> Option<WindowId> {
    let hwnd = unsafe { GetForegroundWindow() };
    if hwnd.0.is_null() {
        None
    } else {
        Some(hwnd.0 as WindowId)
    }
}

pub fn focus_window(win: WindowId) {
    unsafe {
        let hwnd = HWND(win as *mut c_void);
        if IsWindow(hwnd).as_bool() {
            let _ = SetForegroundWindow(hwnd);
        }
    }
}

pub fn window_rect(win: WindowId) -> Option<Rect> {
    unsafe {
        let hwnd = HWND(win as *mut c_void);
        let mut r = RECT::default();
        if IsWindow(hwnd).as_bool() && GetWindowRect(hwnd, &mut r).is_ok() {
            Some(Rect::new(r.left, r.top, r.right - r.left, r.bottom - r.top))
        } else {
            None
        }
    }
}

pub fn set_overlay_window_pos(title: &str, rect: Rect, visible: bool) {
    unsafe {
        let wide: Vec<u16> = title.encode_utf16().chain(std::iter::once(0)).collect();
        if let Ok(hwnd) = FindWindowW(None, windows::core::PCWSTR(wide.as_ptr())) {
            if !hwnd.0.is_null() {
                if visible {
                    let _ = SetWindowPos(
                        hwnd,
                        HWND_TOPMOST,
                        rect.x,
                        rect.y,
                        rect.width,
                        rect.height,
                        SWP_NOACTIVATE | SWP_SHOWWINDOW,
                    );
                } else {
                    let _ = SetWindowPos(
                        hwnd,
                        HWND_TOPMOST,
                        0,
                        0,
                        0,
                        0,
                        SWP_NOACTIVATE | SWP_NOMOVE | SWP_NOSIZE | SWP_HIDEWINDOW,
                    );
                }
            }
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FilterVerdict {
    Manage,
    Float,
    Ignore,
}

fn process_elevated(process: HANDLE) -> Option<bool> {
    unsafe {
        let mut token = HANDLE::default();
        OpenProcessToken(process, TOKEN_QUERY, &mut token).ok()?;
        let mut elevation = TOKEN_ELEVATION::default();
        let mut bytes = 0;
        let result = GetTokenInformation(
            token,
            TokenElevation,
            Some((&mut elevation as *mut TOKEN_ELEVATION).cast()),
            size_of::<TOKEN_ELEVATION>() as u32,
            &mut bytes,
        );
        let _ = CloseHandle(token);
        result.ok().map(|()| elevation.TokenIsElevated != 0)
    }
}

pub fn running_elevated() -> bool {
    process_elevated(unsafe { GetCurrentProcess() }) == Some(true)
}

pub fn restart_elevated() -> std::io::Result<()> {
    use std::os::windows::ffi::OsStrExt;
    use windows::core::{w, PCWSTR};
    use windows::Win32::UI::Shell::ShellExecuteW;
    use windows::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;

    let exe = std::env::current_exe()?;
    let path: Vec<u16> = exe.as_os_str().encode_wide().chain(Some(0)).collect();
    let result = unsafe {
        ShellExecuteW(
            None,
            w!("runas"),
            PCWSTR(path.as_ptr()),
            None,
            None,
            SW_SHOWNORMAL,
        )
    };
    if result.0 as isize <= 32 {
        return Err(std::io::Error::last_os_error());
    }
    Ok(())
}

fn is_app_frame(style: u32, class: &str, exe: &str) -> bool {
    (style & WS_CAPTION.0 != 0 && style & WS_THICKFRAME.0 != 0)
        || matches!(
            class,
            "TaskManagerWindow" | "CabinetWClass" | "ExploreWClass" | "ApplicationFrameWindow"
        )
        || (class == "Windows.UI.Core.CoreWindow" && exe == "systemsettings.exe")
}

pub fn classify_window(win: WindowId, rules: &[WindowRule]) -> FilterVerdict {
    classify(win, rules, false)
}

fn classify(win: WindowId, rules: &[WindowRule], include_minimized: bool) -> FilterVerdict {
    let hwnd = HWND(win as *mut c_void);
    unsafe {
        if !IsWindow(hwnd).as_bool() || !IsWindowVisible(hwnd).as_bool() {
            return FilterVerdict::Ignore;
        }
        let style = GetWindowLongW(hwnd, GWL_STYLE) as u32;
        let ex_style = GetWindowLongW(hwnd, GWL_EXSTYLE) as u32;

        if style & WS_CHILD.0 != 0 || ex_style & (WS_EX_TOOLWINDOW.0 | WS_EX_NOACTIVATE.0) != 0 {
            return FilterVerdict::Ignore;
        }
        if let Ok(owner) = GetWindow(hwnd, GW_OWNER) {
            if !owner.0.is_null() {
                return FilterVerdict::Ignore;
            }
        }
        // Ignore windows cloaked by Windows (e.g., on another Virtual Desktop).
        let mut cloaked: u32 = 0;
        let _ = DwmGetWindowAttribute(
            hwnd,
            DWMWA_CLOAKED,
            &mut cloaked as *mut u32 as *mut c_void,
            size_of::<u32>() as u32,
        );
        if cloaked != 0 {
            return FilterVerdict::Ignore;
        }

        let rect = if IsIconic(hwnd).as_bool() {
            // GetWindowRect reports the taskbar icon's dimensions while minimized.
            let mut placement = WINDOWPLACEMENT {
                length: size_of::<WINDOWPLACEMENT>() as u32,
                ..Default::default()
            };
            if !include_minimized || GetWindowPlacement(hwnd, &mut placement).is_err() {
                return FilterVerdict::Ignore;
            }
            placement.rcNormalPosition
        } else {
            let mut rect = RECT::default();
            if GetWindowRect(hwnd, &mut rect).is_err() {
                return FilterVerdict::Ignore;
            }
            rect
        };
        if (rect.right - rect.left) < 120 || (rect.bottom - rect.top) < 80 {
            return FilterVerdict::Ignore;
        }

        let class = window_class_name(hwnd);
        let (exe, elevated_task_manager) = window_process(hwnd, &class);
        if elevated_task_manager && !running_elevated() {
            // Windows blocks placement across this privilege boundary. Don't reserve a column.
            return FilterVerdict::Ignore;
        }
        if !is_app_frame(style, &class, &exe) {
            return FilterVerdict::Ignore;
        }
        let title = window_title(hwnd);

        for rule in rules {
            let exe_match = rule
                .app_exe
                .as_ref()
                .map(|e| exe == e.to_ascii_lowercase())
                .unwrap_or(true);
            let class_match = rule
                .class_name
                .as_ref()
                .map(|c| class == *c)
                .unwrap_or(true);
            let title_match = rule
                .title_contains
                .as_ref()
                .map(|t| title.contains(t))
                .unwrap_or(true);
            if exe_match && class_match && title_match {
                return match rule.action {
                    RuleAction::Float => FilterVerdict::Float,
                    RuleAction::Ignore => FilterVerdict::Ignore,
                };
            }
        }
        FilterVerdict::Manage
    }
}

pub fn enumerate_manageable_windows(
    rules: &[WindowRule],
    include_minimized: bool,
) -> Vec<(WindowId, FilterVerdict)> {
    struct Ctx<'a> {
        rules: &'a [WindowRule],
        include_minimized: bool,
        out: Vec<(WindowId, FilterVerdict)>,
    }

    unsafe extern "system" fn callback(hwnd: HWND, data: LPARAM) -> BOOL {
        let ctx = &mut *(data.0 as *mut Ctx);
        let id = hwnd.0 as WindowId;
        let verdict = classify(id, ctx.rules, ctx.include_minimized);
        if verdict != FilterVerdict::Ignore {
            ctx.out.push((id, verdict));
        }
        TRUE
    }

    let mut ctx = Ctx {
        rules,
        include_minimized,
        out: Vec::new(),
    };
    unsafe {
        let _ = EnumWindows(Some(callback), LPARAM(&mut ctx as *mut _ as isize));
    }
    ctx.out
}

/// Computes invisible DWM border offsets `(left, top, right, bottom)` so visual edges align cleanly.
fn dwm_border_insets(hwnd: HWND) -> (i32, i32, i32, i32) {
    unsafe {
        let mut wr = RECT::default();
        let mut er = RECT::default();
        if GetWindowRect(hwnd, &mut wr).is_ok()
            && DwmGetWindowAttribute(
                hwnd,
                DWMWA_EXTENDED_FRAME_BOUNDS,
                &mut er as *mut RECT as *mut c_void,
                size_of::<RECT>() as u32,
            )
            .is_ok()
        {
            return (
                er.left - wr.left,
                er.top - wr.top,
                wr.right - er.right,
                wr.bottom - er.bottom,
            );
        }
        (0, 0, 0, 0)
    }
}

pub fn set_window_cloaked(win: WindowId, cloak: bool) -> bool {
    unsafe {
        let hwnd = HWND(win as *mut c_void);
        if !IsWindow(hwnd).as_bool() {
            return false;
        }
        let val: BOOL = if cloak { TRUE } else { BOOL(0) };
        DwmSetWindowAttribute(
            hwnd,
            DWMWA_CLOAK,
            &val as *const BOOL as *const c_void,
            size_of::<BOOL>() as u32,
        )
        .is_ok()
    }
}

/// Sets a light-blue (`#60A5FA`) Windows 11 DWM border on the focused window, or resets to default.
pub fn set_focused_border(win: WindowId, focused: bool) {
    unsafe {
        let hwnd = HWND(win as *mut c_void);
        if !IsWindow(hwnd).as_bool() {
            return;
        }
        // COLORREF is 0x00BBGGRR -> RGB(96, 165, 250) = 0x00FAA560
        let color: u32 = if focused {
            0x00FA_A560
        } else {
            DWMWA_COLOR_DEFAULT
        };
        let _ = DwmSetWindowAttribute(
            hwnd,
            DWMWA_BORDER_COLOR,
            &color as *const u32 as *const c_void,
            size_of::<u32>() as u32,
        );
    }
}

#[derive(Default)]
pub struct WindowPositions {
    parked: HashMap<WindowId, Rect>,
    grid_minimized: HashSet<WindowId>,
}

impl WindowPositions {
    pub fn should_remove_on_minimize(&self, win: WindowId) -> bool {
        // A queued notification can arrive after a rapid switch back to a larger grid.
        !self.grid_minimized.contains(&win)
            && unsafe { IsIconic(HWND(win as *mut c_void)).as_bool() }
    }

    fn minimize_overflow(&mut self, win: WindowId) {
        unsafe {
            let hwnd = HWND(win as *mut c_void);
            if IsIconic(hwnd).as_bool() {
                return;
            }
            // Clear any Chain parking or cloak before minimizing to the taskbar.
            self.release(win);
            let _ = ShowWindow(hwnd, SW_SHOWMINNOACTIVE);
            if IsIconic(hwnd).as_bool() {
                self.grid_minimized.insert(win);
            }
        }
    }

    fn park(&mut self, win: WindowId, area: Rect) {
        let Some(mut rect) = window_rect(win) else {
            return;
        };
        rect.x = rect
            .x
            .clamp(area.x, (area.right() - rect.width).max(area.x));
        rect.y = rect
            .y
            .clamp(area.y, (area.bottom() - rect.height).max(area.y));
        unsafe {
            let right = GetSystemMetrics(SM_XVIRTUALSCREEN) + GetSystemMetrics(SM_CXVIRTUALSCREEN);
            if SetWindowPos(
                HWND(win as *mut c_void),
                HWND_TOP,
                right,
                rect.y,
                0,
                0,
                SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE,
            )
            .is_ok()
            {
                self.parked.insert(win, rect);
            }
        }
    }

    pub fn release(&mut self, win: WindowId) {
        if self.grid_minimized.remove(&win) {
            unsafe {
                let hwnd = HWND(win as *mut c_void);
                if IsWindowVisible(hwnd).as_bool() && IsIconic(hwnd).as_bool() {
                    let _ = ShowWindow(hwnd, SW_SHOWNOACTIVATE);
                }
            }
        }
        if let Some(rect) = self.parked.remove(&win) {
            unsafe {
                let _ = SetWindowPos(
                    HWND(win as *mut c_void),
                    HWND_TOP,
                    rect.x,
                    rect.y,
                    0,
                    0,
                    SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE,
                );
            }
        }
        set_window_cloaked(win, false);
    }

    pub fn release_all(&mut self, windows: &[WindowId]) {
        for &win in windows {
            self.release(win);
        }
    }

    pub fn apply_placements(
        &mut self,
        placements: &[WindowPlacement],
        chain_area: Option<Rect>,
        is_animating: bool,
        windows_moving_right: bool,
    ) -> Vec<(WindowId, i32)> {
        let mut clamped = Vec::new();
        unsafe {
            let mut x_shift: i32 = 0;
            let mut prev_x: Option<i32> = None;
            let mut moves: Vec<(HWND, i32, i32, i32, i32)> = Vec::with_capacity(placements.len());

            for p in placements {
                let hwnd = HWND(p.window as *mut c_void);
                if !IsWindow(hwnd).as_bool() {
                    continue;
                }
                if p.cloak {
                    let Some(area) = chain_area else {
                        self.minimize_overflow(p.window);
                        continue;
                    };
                    if IsIconic(hwnd).as_bool() {
                        continue;
                    }
                    // Foreign windows can reject DWMWA_CLOAK. Never leave their last
                    // partially visible frame covering the next Chain column.
                    if self.parked.contains_key(&p.window) || set_window_cloaked(p.window, true) {
                        continue;
                    }
                    self.park(p.window, area);
                    continue;
                }
                self.grid_minimized.remove(&p.window);
                if IsIconic(hwnd).as_bool() || IsZoomed(hwnd).as_bool() {
                    // Restore only visible columns without stealing focus at startup.
                    let _ = ShowWindow(hwnd, SW_SHOWNOACTIVATE);
                }
                let is_new_col = prev_x.map(|px| p.rect.x > px).unwrap_or(true);
                if prev_x.map(|px| p.rect.x < px).unwrap_or(false) {
                    x_shift = 0;
                }
                let target_x = if is_animating {
                    p.rect.x
                } else {
                    p.rect.x + x_shift
                };
                let (bl, bt, br, bb) = dwm_border_insets(hwnd);
                let x = target_x - bl;
                let y = p.rect.y - bt;
                let w = (p.rect.width + bl + br).max(1);
                let h = (p.rect.height + bt + bb).max(1);

                if is_animating {
                    // During active slide, always enqueue without reading potentially stale DWM rects.
                    moves.push((hwnd, x, y, w, h));
                } else {
                    let mut cur_vis = RECT::default();
                    let has_cur = DwmGetWindowAttribute(
                        hwnd,
                        DWMWA_EXTENDED_FRAME_BOUNDS,
                        &mut cur_vis as *mut RECT as *mut c_void,
                        size_of::<RECT>() as u32,
                    )
                    .is_ok();

                    let already_there = has_cur
                        && (cur_vis.left - target_x).abs() <= 1
                        && (cur_vis.top - p.rect.y).abs() <= 1
                        && ((cur_vis.right - cur_vis.left) - p.rect.width).abs() <= 1
                        && ((cur_vis.bottom - cur_vis.top) - p.rect.height).abs() <= 1;

                    if !already_there || self.parked.contains_key(&p.window) {
                        moves.push((hwnd, x, y, w, h));
                    } else {
                        set_window_cloaked(p.window, false);
                    }

                    // Chain accounts for minimum widths in the strip itself.
                    if chain_area.is_none() && is_new_col && has_cur {
                        let actual_w = cur_vis.right - cur_vis.left;
                        if actual_w > p.rect.width + 2 {
                            x_shift += actual_w - p.rect.width;
                        }
                    }
                }
                prev_x = Some(p.rect.x);
            }

            if windows_moving_right {
                moves.reverse();
            }

            if !moves.is_empty() {
                let mut batch_ok = false;
                if let Ok(mut hdwp) = BeginDeferWindowPos(moves.len() as i32) {
                    let mut ok = true;
                    for &(hwnd, x, y, w, h) in &moves {
                        match DeferWindowPos(
                            hdwp,
                            hwnd,
                            HWND_TOP,
                            x,
                            y,
                            w,
                            h,
                            SWP_NOZORDER | SWP_NOACTIVATE,
                        ) {
                            Ok(next) => hdwp = next,
                            Err(_) => {
                                ok = false;
                                break;
                            }
                        }
                    }
                    if ok && EndDeferWindowPos(hdwp).is_ok() {
                        batch_ok = true;
                    }
                }
                if !batch_ok {
                    moves.retain(|&(hwnd, x, y, w, h)| {
                        SetWindowPos(hwnd, HWND_TOP, x, y, w, h, SWP_NOZORDER | SWP_NOACTIVATE)
                            .is_ok()
                    });
                }
                if chain_area.is_some() {
                    // Compare outer sizes after the synchronous resize. The previous
                    // frame's DWM bounds may still reflect a different width preset.
                    for &(hwnd, _, _, requested, _) in &moves {
                        let win = hwnd.0 as WindowId;
                        if let Some(actual) = window_rect(win) {
                            let extra = actual.width - requested;
                            if extra > 0 {
                                if let Some(p) = placements.iter().find(|p| p.window == win) {
                                    clamped.push((win, p.rect.width + extra));
                                }
                            }
                        }
                    }
                }
            }
            // Reveal returning windows only after moving them to the new frame.
            for &(hwnd, ..) in &moves {
                let win = hwnd.0 as WindowId;
                self.parked.remove(&win);
                set_window_cloaked(win, false);
            }
        }
        clamped
    }
}

#[test]
fn shrinking_grid_minimizes_only_overflow_and_expanding_restores_it() {
    use openribbon_core::{LayoutMode, MonitorStrip};
    use windows::core::w;
    use windows::Win32::UI::WindowsAndMessaging::{
        CreateWindowExW, DestroyWindow, WS_OVERLAPPEDWINDOW,
    };

    unsafe {
        let mut positions = WindowPositions::default();
        let mut strip = MonitorStrip::new(0, 0, 0.5);
        let area = Rect::new(-4000, 0, 1800, 960);
        let mut windows = Vec::new();
        for _ in 0..6 {
            let hwnd = CreateWindowExW(
                Default::default(),
                w!("STATIC"),
                w!("OpenRibbon grid test"),
                WS_OVERLAPPEDWINDOW,
                area.x,
                area.y,
                600,
                480,
                None,
                None,
                None,
                None,
            )
            .unwrap();
            let _ = ShowWindow(hwnd, SW_SHOWNOACTIVATE);
            windows.push(hwnd);
            strip.insert_beside_focus(hwnd.0 as WindowId, area);
        }
        let mut states = Vec::new();
        for mode in [LayoutMode::Grid6, LayoutMode::Grid4, LayoutMode::Grid6] {
            strip.layout_mode = mode;
            positions.apply_placements(&strip.compute_placements(area), None, false, false);
            states.push(
                windows
                    .iter()
                    .map(|&h| IsIconic(h).as_bool())
                    .collect::<Vec<_>>(),
            );
        }
        // A previously minimized window must stay minimized when management ends.
        let _ = ShowWindow(windows[5], SW_SHOWMINNOACTIVE);
        let manual = windows[5].0 as WindowId;
        let automatic = windows[4].0 as WindowId;
        strip.layout_mode = LayoutMode::Grid4;
        positions.apply_placements(&strip.compute_placements(area), None, false, false);
        let keep_automatic = !positions.should_remove_on_minimize(automatic);
        let remove_manual = positions.should_remove_on_minimize(manual);
        positions.release_all(&[automatic, manual]);
        let released = !IsIconic(windows[4]).as_bool() && IsIconic(windows[5]).as_bool();
        for hwnd in windows {
            DestroyWindow(hwnd).unwrap();
        }
        assert_eq!(states[0], [false; 6]);
        assert_eq!(states[1], [false, false, false, false, true, true]);
        assert_eq!(states[2], [false; 6]);
        assert!(keep_automatic && remove_manual && released);
    }
}

#[test]
fn system_frames_can_use_custom_chrome_without_admitting_shell_surfaces() {
    assert!(is_app_frame(0, "TaskManagerWindow", "taskmgr.exe"));
    assert!(is_app_frame(0, "CabinetWClass", "explorer.exe"));
    assert!(is_app_frame(
        0,
        "ApplicationFrameWindow",
        "applicationframehost.exe"
    ));
    assert!(is_app_frame(
        0,
        "Windows.UI.Core.CoreWindow",
        "systemsettings.exe"
    ));
    assert!(!is_app_frame(
        0,
        "Windows.UI.Core.CoreWindow",
        "searchhost.exe"
    ));
    assert!(!is_app_frame(0, "Shell_TrayWnd", "explorer.exe"));
}

#[test]
fn startup_discovers_minimized_window_and_restores_it_when_visible() {
    use windows::core::w;
    use windows::Win32::UI::WindowsAndMessaging::{
        CreateWindowExW, DestroyWindow, SW_SHOWMINNOACTIVE, WS_OVERLAPPEDWINDOW,
    };

    unsafe {
        let hwnd = CreateWindowExW(
            Default::default(),
            w!("STATIC"),
            w!("OpenRibbon startup test"),
            WS_OVERLAPPEDWINDOW,
            -2000,
            0,
            640,
            480,
            None,
            None,
            None,
            None,
        )
        .unwrap();
        let win = hwnd.0 as WindowId;
        let _ = ShowWindow(hwnd, SW_SHOWMINNOACTIVE);
        let startup = enumerate_manageable_windows(&[], true);
        let ordinary = classify_window(win, &[]);
        let mut positions = WindowPositions::default();
        let area = Rect::new(-2000, 0, 1280, 720);
        let mut placement = WindowPlacement {
            window: win,
            rect: area,
            cloak: true,
        };
        positions.apply_placements(&[placement], Some(area), false, false);
        let stayed_minimized = IsIconic(hwnd).as_bool();
        placement.cloak = false;
        positions.apply_placements(&[placement], Some(area), false, false);
        let restored = !IsIconic(hwnd).as_bool();
        DestroyWindow(hwnd).unwrap();
        assert!(startup.contains(&(win, FilterVerdict::Manage)));
        assert_eq!(ordinary, FilterVerdict::Ignore);
        assert!(stayed_minimized && restored);
    }
}

#[test]
fn rejected_cloak_parking_restores_hidden_test_window() {
    use windows::core::w;
    use windows::Win32::UI::WindowsAndMessaging::{CreateWindowExW, DestroyWindow, WS_POPUP};

    unsafe {
        let hwnd = CreateWindowExW(
            Default::default(),
            w!("STATIC"),
            w!(""),
            WS_POPUP,
            -100,
            10,
            320,
            240,
            None,
            None,
            None,
            None,
        )
        .unwrap();
        let win = hwnd.0 as WindowId;
        let mut positions = WindowPositions::default();
        positions.park(win, Rect::new(0, 0, 1920, 1080));
        let parked = window_rect(win).unwrap();
        positions.release(win);
        let restored = window_rect(win).unwrap();
        DestroyWindow(hwnd).unwrap();
        assert!(
            parked.x >= GetSystemMetrics(SM_XVIRTUALSCREEN) + GetSystemMetrics(SM_CXVIRTUALSCREEN)
        );
        assert_eq!(restored, Rect::new(0, 10, 320, 240));
    }
}

fn window_class_name(hwnd: HWND) -> String {
    let mut buf = [0u16; 256];
    let len = unsafe { GetClassNameW(hwnd, &mut buf) };
    String::from_utf16_lossy(&buf[..len.max(0) as usize])
}

fn window_title(hwnd: HWND) -> String {
    let mut buf = [0u16; 512];
    let len = unsafe { GetWindowTextW(hwnd, &mut buf) };
    String::from_utf16_lossy(&buf[..len.max(0) as usize])
}

fn window_process(hwnd: HWND, class: &str) -> (String, bool) {
    unsafe {
        let task_manager = class == "TaskManagerWindow";
        let mut pid: u32 = 0;
        GetWindowThreadProcessId(hwnd, Some(&mut pid));
        if pid == 0 {
            return (String::new(), task_manager);
        }
        let Ok(proc) = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid) else {
            return (String::new(), task_manager);
        };
        let mut buf = [0u16; 512];
        let mut size = buf.len() as u32;
        let result = QueryFullProcessImageNameW(
            proc,
            PROCESS_NAME_WIN32,
            windows::core::PWSTR(buf.as_mut_ptr()),
            &mut size,
        );
        let exe = if result.is_ok() {
            let path = String::from_utf16_lossy(&buf[..size as usize]);
            path.rsplit('\\').next().unwrap_or("").to_ascii_lowercase()
        } else {
            String::new()
        };
        let elevated = task_manager_requires_admin(class, &exe, || process_elevated(proc));
        let _ = CloseHandle(proc);
        (exe, elevated)
    }
}

fn task_manager_requires_admin(
    class: &str,
    exe: &str,
    elevated: impl FnOnce() -> Option<bool>,
) -> bool {
    (class == "TaskManagerWindow" || exe == "taskmgr.exe") && elevated().unwrap_or(true)
}

#[test]
fn task_manager_checks_elevation_without_blocking_other_apps() {
    assert!(process_elevated(unsafe { GetCurrentProcess() }).is_some());
    assert!(task_manager_requires_admin("TaskManagerWindow", "", || {
        Some(true)
    }));
    assert!(task_manager_requires_admin("TaskManagerWindow", "", || {
        None
    }));
    assert!(task_manager_requires_admin(
        "Other",
        "taskmgr.exe",
        || Some(true)
    ));
    assert!(!task_manager_requires_admin(
        "TaskManagerWindow",
        "taskmgr.exe",
        || Some(false)
    ));
    assert!(!task_manager_requires_admin(
        "CabinetWClass",
        "explorer.exe",
        || panic!()
    ));
}
