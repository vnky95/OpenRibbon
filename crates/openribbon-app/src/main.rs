#![cfg_attr(target_os = "windows", windows_subsystem = "windows")]

mod settings_ui;
mod snap_overlay;
mod tray;

use anyhow::Result;
use openribbon_core::{Command, Config, LayoutMode, MonitorStrip, Rect, WindowId};
use openribbon_win32::{
    classify_window, enable_dpi_awareness, enumerate_manageable_windows, enumerate_monitors,
    focus_window, foreground_window, monitor_for_window, set_focused_border,
    set_overlay_window_pos, spawn_hook_thread, spawn_ipc_server, update_hook_config, window_rect,
    FilterVerdict, MonitorInfo, PlatformEvent, WindowPositions,
};
use snap_overlay::{monitor_overlay_bounds, spawn_snap_overlay, OverlayState, OVERLAY_TITLE};
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use tray::{TrayAction, TrayController};
use windows::Win32::UI::WindowsAndMessaging::{
    DispatchMessageW, PeekMessageW, TranslateMessage, MSG, PM_REMOVE,
};

fn config_file_path() -> PathBuf {
    let base = std::env::var_os("APPDATA")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("."));
    base.join("OpenRibbon").join("config.toml")
}

fn load_or_create_config(path: &PathBuf) -> Config {
    if let Ok(raw) = std::fs::read_to_string(path) {
        if let Ok(cfg) = Config::from_toml_str(&raw) {
            return cfg;
        }
    }
    let cfg = Config::default();
    if let Some(parent) = path.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    if let Ok(s) = cfg.to_toml_string() {
        let _ = std::fs::write(path, s);
    }
    cfg
}

struct DaemonState {
    positions: WindowPositions,
    cfg: Config,
    cfg_path: PathBuf,
    monitors: Vec<MonitorInfo>,
    strips: HashMap<isize, MonitorStrip>,
    active_monitor: isize,
    paused: bool,
    dirty: bool,
    overlay: Arc<Mutex<OverlayState>>,
    overlay_shown: bool,
    mouse_down_win: Option<(WindowId, Rect)>,
    highlighted_win: Option<WindowId>,
    pending_focus: Option<(WindowId, Instant)>,
    last_pan_at: Option<Instant>,
    last_tray_layout: Option<LayoutMode>,
    last_tray_paused: bool,
}

impl DaemonState {
    fn new(cfg: Config, cfg_path: PathBuf, overlay: Arc<Mutex<OverlayState>>) -> Self {
        let monitors = enumerate_monitors();
        let mut strips = HashMap::new();
        for m in &monitors {
            strips.insert(
                m.id,
                MonitorStrip::new(cfg.gap_px, cfg.margin_px, cfg.default_width_ratio),
            );
        }
        let active_monitor = monitors.first().map(|m| m.id).unwrap_or(0);
        let mut state = Self {
            positions: WindowPositions::default(),
            cfg,
            cfg_path,
            monitors,
            strips,
            active_monitor,
            paused: false,
            dirty: true,
            overlay,
            overlay_shown: false,
            mouse_down_win: None,
            highlighted_win: None,
            pending_focus: None,
            last_pan_at: None,
            last_tray_layout: None,
            last_tray_paused: false,
        };
        state.scan_existing_windows(true);
        tracing::info!(
            "Initialized {} monitor(s), {} managed window(s)",
            state.monitors.len(),
            state.all_managed_windows().len()
        );
        state
    }

    fn work_area(&self, mon_id: isize) -> Rect {
        self.monitors
            .iter()
            .find(|m| m.id == mon_id)
            .map(|m| m.work_area)
            .unwrap_or_else(|| Rect::new(0, 0, 1920, 1080))
    }

    fn scan_existing_windows(&mut self, startup: bool) {
        let foreground = foreground_window();
        for (win, verdict) in enumerate_manageable_windows(&self.cfg.rules, startup) {
            if !self.tracks(win) {
                self.adopt(win, verdict);
            }
        }
        // EnumWindows lists the frontmost windows first. Insertion focuses the
        // last column, which would otherwise scroll past the active app at launch.
        for monitor in &self.monitors {
            let Some(strip) = self.strips.get_mut(&monitor.id) else {
                continue;
            };
            if startup {
                strip.focus_first(monitor.work_area);
            }
            if foreground.is_some_and(|win| strip.focus_window(win, monitor.work_area)) {
                self.active_monitor = monitor.id;
            }
            if startup {
                strip.scroll_x.snap_to(strip.scroll_x.target);
            }
        }
    }

    fn tracks(&self, win: WindowId) -> bool {
        self.strips.values().any(|strip| strip.contains_window(win))
    }

    fn adopt(&mut self, win: WindowId, verdict: FilterVerdict) {
        if verdict == FilterVerdict::Ignore {
            return;
        }
        let mon = monitor_for_window(win);
        let wa = self.work_area(mon);
        let strip = self.strips.entry(mon).or_insert_with(|| {
            MonitorStrip::new(
                self.cfg.gap_px,
                self.cfg.margin_px,
                self.cfg.default_width_ratio,
            )
        });
        if verdict == FilterVerdict::Float {
            strip.floating.push(win);
        } else {
            strip.insert_beside_focus(win, wa);
        }
    }

    fn discover(&mut self, win: WindowId) {
        if self.paused || self.tracks(win) {
            return;
        }
        let verdict = classify_window(win, &self.cfg.rules);
        self.adopt(win, verdict);
        if verdict == FilterVerdict::Manage {
            self.active_monitor = monitor_for_window(win);
            self.dirty = true;
        }
    }

    fn all_managed_windows(&self) -> Vec<WindowId> {
        self.strips
            .values()
            .flat_map(|s| s.columns.iter().flat_map(|c| c.windows.iter().copied()))
            .collect()
    }

    fn handle_event(&mut self, ev: PlatformEvent, tx: &Sender<PlatformEvent>) {
        match ev {
            PlatformEvent::WindowShow(win) => self.discover(win),
            // Layout-driven minimization keeps the window's place for a larger grid.
            PlatformEvent::WindowMinimize(win) if !self.positions.should_remove_on_minimize(win) => {}
            PlatformEvent::WindowMinimize(win) | PlatformEvent::WindowDestroy(win) => {
                for (&mon, strip) in self.strips.iter_mut() {
                    let wa = self
                        .monitors
                        .iter()
                        .find(|m| m.id == mon)
                        .map(|m| m.work_area)
                        .unwrap_or_else(|| Rect::new(0, 0, 1920, 1080));
                    if strip.remove_window(win, wa) {
                        self.positions.release(win);
                        break;
                    }
                }
            }
            PlatformEvent::WindowFocus(win) => {
                // Ignore async focus bounce while actively panning/navigating the strip.
                if self
                    .last_pan_at
                    .map(|t| t.elapsed() < Duration::from_millis(220))
                    .unwrap_or(false)
                {
                    return;
                }
                let mut found = false;
                for (&mon, strip) in self.strips.iter_mut() {
                    let wa = self
                        .monitors
                        .iter()
                        .find(|m| m.id == mon)
                        .map(|m| m.work_area)
                        .unwrap_or_else(|| Rect::new(0, 0, 1920, 1080));
                    if strip.focus_window(win, wa) {
                        self.active_monitor = mon;
                        found = true;
                        break;
                    }
                }
                if !found && !self.paused {
                    self.discover(win);
                    // A hosted app may still be sizing its frame when focus arrives.
                    if !self.tracks(win) {
                        self.pending_focus =
                            Some((win, Instant::now() + Duration::from_millis(350)));
                    }
                }
            }
            PlatformEvent::MouseLeftDown => {
                if !self.paused {
                    self.mouse_down_win = foreground_window().and_then(|w| window_rect(w).map(|r| (w, r)));
                }
            }
            PlatformEvent::WindowMoveSizeStart(win) => {
                if !self.paused {
                    if let Ok(mut ov) = self.overlay.lock() {
                        ov.dragging_win = Some(win);
                    }
                }
            }
            PlatformEvent::WindowMoveSizeEnd(_) => {
                self.monitors = enumerate_monitors();
                self.mouse_down_win = None;
                if let Ok(mut ov) = self.overlay.lock() {
                    ov.visible = false;
                    ov.dragging_win = None;
                    ov.hovered = None;
                    ov.wake();
                }
                if self.overlay_shown {
                    set_overlay_window_pos(OVERLAY_TITLE, Rect::new(0, 0, 0, 0), false);
                    self.overlay_shown = false;
                }
            }
            PlatformEvent::DragMove { x, y } => {
                if self.paused {
                    return;
                }
                // Fallback for custom-titlebar apps that don't emit EVENT_SYSTEM_MOVESIZESTART
                if let Some((w, start_rect)) = self.mouse_down_win {
                    if let Some(cur) = window_rect(w) {
                        if cur.x != start_rect.x || cur.y != start_rect.y {
                            if let Ok(mut ov) = self.overlay.lock() {
                                if ov.dragging_win.is_none() {
                                    ov.dragging_win = Some(w);
                                }
                            }
                        }
                    }
                }
                let mon = self
                    .monitors
                    .iter()
                    .find(|m| {
                        x >= m.monitor_area.x
                            && x < m.monitor_area.right()
                            && y >= m.monitor_area.y
                            && y < m.monitor_area.bottom()
                    })
                    .cloned();
                if let Some(m) = mon {
                    let mut sync_pos: Option<(Rect, bool)> = None;
                    if let Ok(mut ov) = self.overlay.lock() {
                        if ov.dragging_win.is_some() {
                            let bounds = monitor_overlay_bounds(m.work_area);
                            let in_trigger = y >= m.work_area.bottom() - 48;
                            let near_overlay = ov.visible && y >= bounds.y - 40;
                            let want_visible = in_trigger || near_overlay;
                            ov.visible = want_visible;
                            ov.bounds = bounds;
                            ov.work_width = m.work_area.width;
                            ov.cursor_x = x;
                            ov.cursor_y = y;
                            ov.update_hover();
                            ov.wake();
                            if want_visible != self.overlay_shown {
                                sync_pos = Some((bounds, want_visible));
                            }
                        }
                    }
                    if let Some((bounds, vis)) = sync_pos {
                        set_overlay_window_pos(OVERLAY_TITLE, bounds, vis);
                        self.overlay_shown = vis;
                    }
                }
            }
            PlatformEvent::DragEnd { x, y } => {
                self.mouse_down_win = None;
                let drop_target = if let Ok(mut ov) = self.overlay.lock() {
                    ov.cursor_x = x;
                    ov.cursor_y = y;
                    ov.update_hover();
                    let res = if ov.visible {
                        ov.dragging_win.and_then(|w| ov.hovered.map(|(m, s)| (w, m, s)))
                    } else {
                        None
                    };
                    ov.visible = false;
                    ov.dragging_win = None;
                    ov.hovered = None;
                    ov.wake();
                    res
                } else {
                    None
                };
                if self.overlay_shown {
                    set_overlay_window_pos(OVERLAY_TITLE, Rect::new(0, 0, 0, 0), false);
                    self.overlay_shown = false;
                }
                if let Some((win, mode, slot)) = drop_target {
                    tracing::info!("SnapToZone: win={win} mode={mode:?} slot={slot}");
                    self.handle_command(Command::SnapToZone { win, mode, slot }, tx);
                }
            }
            PlatformEvent::PanDelta(px) => {
                if self.paused {
                    return;
                }
                self.last_pan_at = Some(Instant::now());
                let mon = foreground_window()
                    .map(monitor_for_window)
                    .unwrap_or(self.active_monitor);
                let wa = self.work_area(mon);
                if let Some(strip) = self.strips.get_mut(&mon) {
                    let _ = strip.pan_by(px, wa);
                }
            }
            PlatformEvent::Command(cmd) => self.handle_command(cmd, tx),
        }
    }

    fn handle_command(&mut self, cmd: Command, _tx: &Sender<PlatformEvent>) {
        if let Command::TogglePause = cmd {
            self.paused = !self.paused;
            if self.paused {
                self.positions.release_all(&self.all_managed_windows());
            } else {
                self.scan_existing_windows(false);
                self.dirty = true;
            }
            return;
        }
        if let Command::ReloadConfig = cmd {
            self.cfg = load_or_create_config(&self.cfg_path);
            update_hook_config(
                &self.cfg.keybinds,
                self.cfg.scroll_pan.enabled,
                self.cfg.scroll_pan.sensitivity,
            );
            return;
        }
        if self.paused {
            return;
        }
        let foreground = foreground_window();
        let mon = foreground
            .map(monitor_for_window)
            .unwrap_or(self.active_monitor);
        self.active_monitor = mon;
        let wa = self.work_area(mon);

        match cmd {
            Command::MoveToNextDisplay => {
                if self.monitors.len() < 2 {
                    return;
                }
                let cur_idx = self.monitors.iter().position(|m| m.id == mon).unwrap_or(0);
                let next_mon = self.monitors[(cur_idx + 1) % self.monitors.len()].id;
                let next_wa = self.work_area(next_mon);
                let Some(win) = self.strips.get(&mon).and_then(|s| s.focused_window()) else {
                    return;
                };
                if let Some(src) = self.strips.get_mut(&mon) {
                    src.remove_window(win, wa);
                }
                if let Some(dst) = self.strips.get_mut(&next_mon) {
                    dst.insert_beside_focus(win, next_wa);
                }
                self.active_monitor = next_mon;
                focus_window(win);
            }
            other => {
                let Some(strip) = self.strips.get_mut(&mon) else {
                    return;
                };
                match other {
                    Command::Focus { dir } => {
                        self.last_pan_at = Some(Instant::now());
                        let delta = match dir {
                            openribbon_core::Direction::West => -1,
                            openribbon_core::Direction::East => 1,
                        };
                        let _ = strip.focus_delta(delta, wa);
                    }
                    Command::FocusFirst => {
                        self.last_pan_at = Some(Instant::now());
                        let _ = strip.focus_first(wa);
                    }
                    Command::FocusLast => {
                        self.last_pan_at = Some(Instant::now());
                        let _ = strip.focus_last(wa);
                    }
                    Command::Jump { index } => {
                        self.last_pan_at = Some(Instant::now());
                        let _ = strip.jump_to(index, wa);
                    }
                    Command::Swap { dir } => {
                        strip.swap_with_neighbour(dir, wa);
                    }
                    Command::GridSwap { dir } => {
                        if let Some(win) = foreground {
                            if strip.swap_grid_window(win, dir, wa) {
                                self.last_pan_at = None;
                            }
                        }
                    }
                    Command::SetWidth { ratio } => strip.set_width(ratio, wa),
                    Command::CycleWidth => strip.cycle_width(wa),
                    Command::FullWidth => strip.set_width(1.0, wa),
                    Command::StackWithNext => {
                        strip.stack_with_next(wa);
                    }
                    Command::Unstack => {
                        strip.unstack(wa);
                    }
                    Command::ToggleFloat => {
                        if let Some(w) = foreground_window().or_else(|| strip.focused_window()) {
                            if strip.toggle_floating(w, wa) {
                                self.positions.release(w);
                            }
                        }
                    }
                    Command::SetLayout { mode } => {
                        strip.layout_mode = mode;
                        if mode == LayoutMode::Chain {
                            strip.ensure_focused_visible(wa);
                        }
                    }
                    Command::SnapToZone { win, mode, slot } => {
                        if !strip.contains_window(win)
                            && classify_window(win, &self.cfg.rules) == FilterVerdict::Ignore
                        {
                            return;
                        }
                        strip.place_window_at_slot(win, mode, slot, wa);
                        focus_window(win);
                    }
                    _ => {}
                }
            }
        }
    }

    fn sync_focus_border(&mut self) {
        let want = if self.paused {
            None
        } else {
            self.strips
                .get(&self.active_monitor)
                .filter(|s| s.layout_mode == LayoutMode::Chain)
                .and_then(|s| s.focused_window())
        };
        if want != self.highlighted_win || self.dirty {
            if want != self.highlighted_win {
                if let Some(prev) = self.highlighted_win {
                    set_focused_border(prev, false);
                }
            }
            if let Some(next) = want {
                set_focused_border(next, true);
            }
            self.highlighted_win = want;
        }
    }

    fn step_and_apply(&mut self, dt: f64) -> bool {
        if let Some((win, deadline)) = self.pending_focus {
            if Instant::now() >= deadline {
                self.pending_focus = None;
                if foreground_window() == Some(win) {
                    self.discover(win);
                }
            }
        }
        if let Some(t) = self.last_pan_at {
            if t.elapsed() >= Duration::from_millis(140) {
                self.last_pan_at = None;
                if let Some(win) = self
                    .strips
                    .get(&self.active_monitor)
                    .and_then(|s| s.focused_window())
                {
                    focus_window(win);
                }
            }
        }
        self.sync_focus_border();
        if self.paused {
            return false;
        }
        let mut animating = false;
        for m in &self.monitors {
            if let Some(strip) = self.strips.get_mut(&m.id) {
                let was_unsettled = !strip.scroll_x.is_settled();
                let mut windows_moving_right = false;
                if was_unsettled {
                    let prev_scroll = strip.scroll_x.value;
                    let next_scroll = strip.scroll_x.step(
                        dt,
                        self.cfg.spring_duration_ms,
                        self.cfg.spring_damping,
                    );
                    windows_moving_right = next_scroll < prev_scroll;
                    animating = true;
                }
                if self.dirty || was_unsettled {
                    let still_moving = !strip.scroll_x.is_settled();
                    let chain_area =
                        (strip.layout_mode == LayoutMode::Chain).then_some(m.work_area);
                    let clamped = self.positions.apply_placements(
                        &strip.compute_placements(m.work_area),
                        chain_area,
                        still_moving,
                        windows_moving_right,
                    );
                    if !clamped.is_empty() {
                        for (win, width) in clamped {
                            strip.record_minimum_width(win, width);
                        }
                        strip.ensure_focused_visible(m.work_area);
                        self.positions.apply_placements(
                            &strip.compute_placements(m.work_area),
                            chain_area,
                            still_moving,
                            windows_moving_right,
                        );
                    }
                }
            }
        }
        self.dirty = false;
        animating
    }
}

fn pump_win32_messages() {
    unsafe {
        let mut msg = MSG::default();
        while PeekMessageW(&mut msg, None, 0, 0, PM_REMOVE).as_bool() {
            let _ = TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
    }
}

fn main() -> Result<()> {
    enable_dpi_awareness();
    tracing_subscriber::fmt::init();
    let cfg_path = config_file_path();
    let cfg = load_or_create_config(&cfg_path);

    let (tx, rx): (Sender<PlatformEvent>, Receiver<PlatformEvent>) = mpsc::channel();
    spawn_hook_thread(
        tx.clone(),
        cfg.keybinds.clone(),
        cfg.scroll_pan.enabled,
        cfg.scroll_pan.sensitivity,
    );
    spawn_ipc_server(tx.clone());

    let overlay = spawn_snap_overlay();
    let tray = TrayController::new()?;
    let mut state = DaemonState::new(cfg, cfg_path.clone(), overlay);
    let mut last_tick = Instant::now();

    loop {
        pump_win32_messages();

        if let Some(action) = tray.poll_action() {
            match action {
                TrayAction::SetLayout(mode) => {
                    state.handle_command(Command::SetLayout { mode }, &tx);
                    state.dirty = true;
                }
                TrayAction::TogglePause => {
                    state.handle_command(Command::TogglePause, &tx);
                    state.dirty = true;
                }
                TrayAction::ReloadConfig => {
                    state.handle_command(Command::ReloadConfig, &tx);
                    state.dirty = true;
                }
                TrayAction::OpenSettings => {
                    let tx_save = tx.clone();
                    settings_ui::open_settings_window(
                        state.cfg.clone(),
                        cfg_path.clone(),
                        Box::new(move |_new_cfg| {
                            let _ = tx_save.send(PlatformEvent::Command(Command::ReloadConfig));
                        }),
                    );
                }
                TrayAction::RestartElevated | TrayAction::Exit => {
                    if let Some(prev) = state.highlighted_win.take() {
                        set_focused_border(prev, false);
                    }
                    state.positions.release_all(&state.all_managed_windows());
                    if matches!(action, TrayAction::RestartElevated) {
                        if let Err(err) = openribbon_win32::window::restart_elevated() {
                            tracing::warn!("Administrator restart cancelled or failed: {err}");
                            state.dirty = true;
                            continue;
                        }
                    }
                    break;
                }
            }
        }

        while let Ok(ev) = rx.try_recv() {
            state.handle_event(ev, &tx);
            state.dirty = true;
        }

        let now = Instant::now();
        let dt = (now - last_tick).as_secs_f64();
        last_tick = now;
        let animating = state.step_and_apply(dt);

        if let Some(mode) = state
            .strips
            .get(&state.active_monitor)
            .map(|s| s.layout_mode)
        {
            if state.last_tray_layout != Some(mode) {
                tray.set_active_layout(mode);
                state.last_tray_layout = Some(mode);
            }
        }
        if state.last_tray_paused != state.paused {
            tray.set_paused(state.paused);
            state.last_tray_paused = state.paused;
        }

        std::thread::sleep(Duration::from_millis(if animating { 16 } else { 32 }));
    }
    Ok(())
}
