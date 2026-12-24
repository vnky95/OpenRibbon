#[cfg(target_os = "macos")]
pub mod hooks;
#[cfg(target_os = "macos")]
pub mod ipc;
#[cfg(target_os = "macos")]
pub mod window;

#[cfg(target_os = "macos")]
pub use hooks::{spawn_hook_thread, update_hook_config, PlatformEvent};
#[cfg(target_os = "macos")]
pub use ipc::{spawn_ipc_server, SOCKET_PATH};
#[cfg(target_os = "macos")]
pub use window::{
    apply_placements, classify_window, enable_dpi_awareness, enumerate_manageable_windows,
    enumerate_monitors, focus_window, foreground_window, monitor_for_window, uncloak_all,
    FilterVerdict, MonitorInfo,
};
