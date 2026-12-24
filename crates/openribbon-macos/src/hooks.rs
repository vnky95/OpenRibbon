use openribbon_core::{Command, KeybindEntry, WindowId};
use std::sync::mpsc::Sender;

#[derive(Debug, Clone)]
pub enum PlatformEvent {
    Command(Command),
    PanDelta(f64),
    WindowShow(WindowId),
    WindowDestroy(WindowId),
    WindowFocus(WindowId),
    WindowMoveSizeStart(WindowId),
    WindowMoveSizeEnd(WindowId),
    MouseLeftDown,
    DragMove { x: i32, y: i32 },
    DragEnd { x: i32, y: i32 },
}

pub fn update_hook_config(_entries: &[KeybindEntry], _scroll_enabled: bool, _sensitivity: f64) {}

pub fn spawn_hook_thread(
    _tx: Sender<PlatformEvent>,
    _entries: Vec<KeybindEntry>,
    _scroll_enabled: bool,
    _scroll_sensitivity: f64,
) {
    tracing::info!("macOS hook thread initialized (CLI/Tray/AX active)");
}
