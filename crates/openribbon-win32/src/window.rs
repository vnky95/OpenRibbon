use anyhow::Result;
use openribbon_core::{Rect, RuleAction, WindowId, WindowPlacement, WindowRule};
use std::ffi::c_void;
use std::mem::size_of;
use windows::Win32::Foundation::{BOOL, HWND, LPARAM, RECT, TRUE};
use windows::Win32::Graphics::Dwm::{
    DwmGetWindowAttribute, DwmSetWindowAttribute, DWMWA_BORDER_COLOR, DWMWA_CLOAK, DWMWA_CLOAKED,
    DWMWA_COLOR_DEFAULT, DWMWA_EXTENDED_FRAME_BOUNDS,
};
use windows::Win32::Graphics::Gdi::{
    EnumDisplayMonitors, GetMonitorInfoW, MonitorFromWindow, HDC, HMONITOR, MONITORINFO,
    MONITOR_DEFAULTTONEAREST,
};
use windows::Win32::System::Threading::{
    OpenProcess, QueryFullProcessImageNameW, PROCESS_NAME_WIN32, PROCESS_QUERY_LIMITED_INFORMATION,
};
use windows::Win32::UI::HiDpi::{
    SetProcessDpiAwarenessContext, DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2,
};
use windows::Win32::UI::WindowsAndMessaging::{
    BeginDeferWindowPos, DeferWindowPos, EndDeferWindowPos, EnumWindows, FindWindowW,
    GetClassNameW, GetForegroundWindow, GetWindow, GetWindowLongW, GetWindowRect, GetWindowTextW,
    GetWindowThreadProcessId, IsIconic, IsWindow, IsWindowVisible, IsZoomed, SetForegroundWindow,
    SetWindowPos, ShowWindow, GWL_EXSTYLE, GWL_STYLE, GW_OWNER, HWND_TOP, HWND_TOPMOST,
    SWP_HIDEWINDOW, SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOSIZE, SWP_NOZORDER, SWP_SHOWWINDOW,
    SW_RESTORE, WS_CAPTION, WS_EX_NOACTIVATE, WS_EX_TOOLWINDOW, WS_THICKFRAME,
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

pub fn classify_window(win: WindowId, rules: &[WindowRule]) -> FilterVerdict {
    let hwnd = HWND(win as *mut c_void);
    unsafe {
        if !IsWindow(hwnd).as_bool() || !IsWindowVisible(hwnd).as_bool() || IsIconic(hwnd).as_bool()
        {
            return FilterVerdict::Ignore;
        }
        let style = GetWindowLongW(hwnd, GWL_STYLE) as u32;
        let ex_style = GetWindowLongW(hwnd, GWL_EXSTYLE) as u32;

        if (ex_style & WS_EX_TOOLWINDOW.0) != 0 || (ex_style & WS_EX_NOACTIVATE.0) != 0 {
            return FilterVerdict::Ignore;
        }
        if let Ok(owner) = GetWindow(hwnd, GW_OWNER) {
            if !owner.0.is_null() {
                return FilterVerdict::Ignore;
            }
        }
        if (style & WS_CAPTION.0) == 0 || (style & WS_THICKFRAME.0) == 0 {
            return FilterVerdict::Ignore;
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

        let mut rect = RECT::default();
        if GetWindowRect(hwnd, &mut rect).is_err() {
            return FilterVerdict::Ignore;
        }
        if (rect.right - rect.left) < 120 || (rect.bottom - rect.top) < 80 {
            return FilterVerdict::Ignore;
        }

        let exe = window_exe_name(hwnd).to_ascii_lowercase();
        let class = window_class_name(hwnd);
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

pub fn enumerate_manageable_windows(rules: &[WindowRule]) -> Vec<(WindowId, FilterVerdict)> {
    struct Ctx<'a> {
        rules: &'a [WindowRule],
        out: Vec<(WindowId, FilterVerdict)>,
    }

    unsafe extern "system" fn callback(hwnd: HWND, data: LPARAM) -> BOOL {
        let ctx = &mut *(data.0 as *mut Ctx);
        let id = hwnd.0 as WindowId;
        let verdict = classify_window(id, ctx.rules);
        if verdict != FilterVerdict::Ignore {
            ctx.out.push((id, verdict));
        }
        TRUE
    }

    let mut ctx = Ctx {
        rules,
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

pub fn set_window_cloaked(win: WindowId, cloak: bool) {
    unsafe {
        let hwnd = HWND(win as *mut c_void);
        if !IsWindow(hwnd).as_bool() {
            return;
        }
        let val: BOOL = if cloak { TRUE } else { BOOL(0) };
        let _ = DwmSetWindowAttribute(
            hwnd,
            DWMWA_CLOAK,
            &val as *const BOOL as *const c_void,
            size_of::<BOOL>() as u32,
        );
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
        let color: u32 = if focused { 0x00FA_A560 } else { DWMWA_COLOR_DEFAULT };
        let _ = DwmSetWindowAttribute(
            hwnd,
            DWMWA_BORDER_COLOR,
            &color as *const u32 as *const c_void,
            size_of::<u32>() as u32,
        );
    }
}

pub fn uncloak_all(windows: &[WindowId]) {
    for &w in windows {
        set_window_cloaked(w, false);
    }
}

pub fn apply_placements(
    placements: &[WindowPlacement],
    is_animating: bool,
    windows_moving_right: bool,
) -> Result<()> {
    if placements.is_empty() {
        return Ok(());
    }
    unsafe {
        let mut x_shift: i32 = 0;
        let mut prev_x: Option<i32> = None;
        let mut moves: Vec<(HWND, i32, i32, i32, i32)> = Vec::with_capacity(placements.len());

        for p in placements {
            let hwnd = HWND(p.window as *mut c_void);
            if !IsWindow(hwnd).as_bool() {
                continue;
            }
            set_window_cloaked(p.window, p.cloak);
            if p.cloak {
                continue;
            }
            if IsZoomed(hwnd).as_bool() {
                let _ = ShowWindow(hwnd, SW_RESTORE);
            }
            let is_new_col = prev_x.map(|px| p.rect.x > px).unwrap_or(true);
            if prev_x.map(|px| p.rect.x < px).unwrap_or(false) {
                x_shift = 0;
            }
            let target_x = if is_animating { p.rect.x } else { p.rect.x + x_shift };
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

                if !already_there {
                    moves.push((hwnd, x, y, w, h));
                }

                // Only apply minimum-width anti-overlap shift when settled (never mid-slide).
                if is_new_col && has_cur {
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
                for (hwnd, x, y, w, h) in moves {
                    let _ = SetWindowPos(hwnd, HWND_TOP, x, y, w, h, SWP_NOZORDER | SWP_NOACTIVATE);
                }
            }
        }
    }
    Ok(())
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

fn window_exe_name(hwnd: HWND) -> String {
    unsafe {
        let mut pid: u32 = 0;
        GetWindowThreadProcessId(hwnd, Some(&mut pid));
        if pid == 0 {
            return String::new();
        }
        let Ok(proc) = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid) else {
            return String::new();
        };
        let mut buf = [0u16; 512];
        let mut size = buf.len() as u32;
        if QueryFullProcessImageNameW(proc, PROCESS_NAME_WIN32, windows::core::PWSTR(buf.as_mut_ptr()), &mut size).is_ok() {
            let path = String::from_utf16_lossy(&buf[..size as usize]);
            return path.rsplit('\\').next().unwrap_or("").to_string();
        }
        String::new()
    }
}
