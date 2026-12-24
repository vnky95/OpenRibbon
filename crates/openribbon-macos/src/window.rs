use anyhow::Result;
use core_foundation::array::{CFArrayGetCount, CFArrayGetValueAtIndex, CFArrayRef};
use core_foundation::base::{CFRelease, CFTypeRef, TCFType};
use core_foundation::boolean::CFBoolean;
use core_foundation::dictionary::{CFDictionaryGetValueIfPresent, CFDictionaryRef};
use core_foundation::number::CFNumber;
use core_foundation::string::CFString;
use core_graphics::display::{
    kCGNullWindowID, kCGWindowListExcludeDesktopElements, kCGWindowListOptionOnScreenOnly,
    CGDisplay, CGDisplayBounds, CGGetActiveDisplayList, CGWindowListCopyWindowInfo,
};
use openribbon_core::{Rect, WindowId, WindowPlacement, WindowRule};
use std::ffi::c_void;
use std::ptr;

#[repr(C)]
struct CGPoint {
    x: f64,
    y: f64,
}

#[repr(C)]
struct CGSize {
    width: f64,
    height: f64,
}

type AXUIElementRef = *const c_void;
type AXValueRef = *const c_void;

const K_AX_VALUE_CGPOINT_TYPE: i32 = 1;
const K_AX_VALUE_CGSIZE_TYPE: i32 = 2;

#[link(name = "ApplicationServices", kind = "framework")]
extern "C" {
    fn AXIsProcessTrusted() -> bool;
    fn AXUIElementCreateApplication(pid: i32) -> AXUIElementRef;
    fn AXUIElementCopyAttributeValue(
        element: AXUIElementRef,
        attribute: *const c_void,
        value: *mut CFTypeRef,
    ) -> i32;
    fn AXUIElementSetAttributeValue(
        element: AXUIElementRef,
        attribute: *const c_void,
        value: CFTypeRef,
    ) -> i32;
    fn AXValueCreate(the_type: i32, value_ptr: *const c_void) -> AXValueRef;
}

#[derive(Debug, Clone)]
pub struct MonitorInfo {
    pub id: isize,
    pub monitor_area: Rect,
    pub work_area: Rect,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FilterVerdict {
    Manage,
    Float,
    Ignore,
}

pub fn enable_dpi_awareness() {
    if unsafe { !AXIsProcessTrusted() } {
        tracing::warn!("macOS Accessibility permission not granted yet (System Settings -> Privacy & Security -> Accessibility)");
    }
}

pub fn enumerate_monitors() -> Vec<MonitorInfo> {
    let mut ids = [0u32; 16];
    let mut count = 0u32;
    unsafe {
        if CGGetActiveDisplayList(16, ids.as_mut_ptr(), &mut count) != 0 {
            return vec![MonitorInfo {
                id: 1,
                monitor_area: Rect::new(0, 0, 1440, 900),
                work_area: Rect::new(0, 25, 1440, 875),
            }];
        }
    }
    ids[..count as usize]
        .iter()
        .map(|&id| {
            let b = unsafe { CGDisplayBounds(id) };
            let r = Rect::new(
                b.origin.x as i32,
                b.origin.y as i32,
                b.size.width as i32,
                b.size.height as i32,
            );
            // Leave 25px at top for macOS menu bar on primary display
            let top_pad = if id == CGDisplay::main().id { 25 } else { 0 };
            let wa = Rect::new(r.x, r.y + top_pad, r.width, (r.height - top_pad).max(1));
            MonitorInfo {
                id: id as isize,
                monitor_area: r,
                work_area: wa,
            }
        })
        .collect()
}

pub fn monitor_for_window(_win: WindowId) -> isize {
    CGDisplay::main().id as isize
}

pub fn foreground_window() -> Option<WindowId> {
    None
}

pub fn focus_window(win: WindowId) {
    let pid = win as i32;
    if pid <= 0 {
        return;
    }
    unsafe {
        let app = AXUIElementCreateApplication(pid);
        if !app.is_null() {
            let attr = CFString::new("AXFrontmost");
            let val = CFBoolean::true_value();
            let _ = AXUIElementSetAttributeValue(
                app,
                attr.as_concrete_TypeRef() as *const c_void,
                val.as_CFTypeRef(),
            );
            CFRelease(app);
        }
    }
}

pub fn classify_window(_win: WindowId, _rules: &[WindowRule]) -> FilterVerdict {
    FilterVerdict::Manage
}

/// Enumerates on-screen normal-layer windows, keyed by owning PID (`WindowId = pid`).
pub fn enumerate_manageable_windows(_rules: &[WindowRule]) -> Vec<(WindowId, FilterVerdict)> {
    let mut out = Vec::new();
    let mut seen_pids = Vec::new();
    unsafe {
        let list: CFArrayRef = CGWindowListCopyWindowInfo(
            kCGWindowListOptionOnScreenOnly | kCGWindowListExcludeDesktopElements,
            kCGNullWindowID,
        );
        if list.is_null() {
            return out;
        }
        let count = CFArrayGetCount(list);
        let k_layer = CFString::new("kCGWindowLayer");
        let k_pid = CFString::new("kCGWindowOwnerPID");

        for i in 0..count {
            let dict = CFArrayGetValueAtIndex(list, i) as CFDictionaryRef;
            if dict.is_null() {
                continue;
            }
            let mut layer_ref: *const c_void = ptr::null();
            let mut pid_ref: *const c_void = ptr::null();
            if CFDictionaryGetValueIfPresent(
                dict,
                k_layer.as_concrete_TypeRef() as *const c_void,
                &mut layer_ref,
            ) == 0
                || CFDictionaryGetValueIfPresent(
                    dict,
                    k_pid.as_concrete_TypeRef() as *const c_void,
                    &mut pid_ref,
                ) == 0
            {
                continue;
            }
            let layer = CFNumber::wrap_under_get_rule(layer_ref as _).to_i32().unwrap_or(-1);
            let pid = CFNumber::wrap_under_get_rule(pid_ref as _).to_i32().unwrap_or(0);
            if layer == 0 && pid > 0 && !seen_pids.contains(&pid) {
                seen_pids.push(pid);
                out.push((pid as WindowId, FilterVerdict::Manage));
            }
        }
        CFRelease(list as CFTypeRef);
    }
    out
}

pub fn uncloak_all(_windows: &[WindowId]) {}

pub fn apply_placements(placements: &[WindowPlacement]) -> Result<()> {
    let k_focused_win = CFString::new("AXFocusedWindow");
    let k_pos = CFString::new("AXPosition");
    let k_size = CFString::new("AXSize");

    for p in placements {
        if p.cloak {
            continue;
        }
        let pid = p.window as i32;
        if pid <= 0 {
            continue;
        }
        unsafe {
            let app = AXUIElementCreateApplication(pid);
            if app.is_null() {
                continue;
            }
            let mut win_ref: CFTypeRef = ptr::null();
            let rc = AXUIElementCopyAttributeValue(
                app,
                k_focused_win.as_concrete_TypeRef() as *const c_void,
                &mut win_ref,
            );
            if rc == 0 && !win_ref.is_null() {
                let pt = CGPoint {
                    x: p.rect.x as f64,
                    y: p.rect.y as f64,
                };
                let sz = CGSize {
                    width: p.rect.width as f64,
                    height: p.rect.height as f64,
                };
                let ax_pt = AXValueCreate(K_AX_VALUE_CGPOINT_TYPE, &pt as *const _ as *const c_void);
                let ax_sz = AXValueCreate(K_AX_VALUE_CGSIZE_TYPE, &sz as *const _ as *const c_void);
                if !ax_pt.is_null() {
                    let _ = AXUIElementSetAttributeValue(
                        win_ref,
                        k_pos.as_concrete_TypeRef() as *const c_void,
                        ax_pt,
                    );
                    CFRelease(ax_pt);
                }
                if !ax_sz.is_null() {
                    let _ = AXUIElementSetAttributeValue(
                        win_ref,
                        k_size.as_concrete_TypeRef() as *const c_void,
                        ax_sz,
                    );
                    CFRelease(ax_sz);
                }
                CFRelease(win_ref);
            }
            CFRelease(app);
        }
    }
    Ok(())
}
