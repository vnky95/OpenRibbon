pub mod hooks;
pub mod ipc;
pub mod window;

pub use hooks::{spawn_hook_thread, update_hook_config, PlatformEvent};
pub use ipc::{spawn_ipc_server, PIPE_NAME};
pub use window::{
    apply_placements, classify_window, enable_dpi_awareness, enumerate_manageable_windows,
    enumerate_monitors, focus_window, foreground_window, monitor_for_window, set_focused_border,
    set_overlay_window_pos, uncloak_all, window_rect, FilterVerdict, MonitorInfo,
};
