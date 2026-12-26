use openribbon_core::LayoutMode;
use tray_icon::menu::{CheckMenuItem, Menu, MenuEvent, MenuItem, PredefinedMenuItem};
use tray_icon::{Icon, TrayIcon, TrayIconBuilder};

#[derive(Debug, Clone, Copy)]
pub enum TrayAction {
    SetLayout(LayoutMode),
    TogglePause,
    ReloadConfig,
    OpenSettings,
    RestartElevated,
    Exit,
}

pub struct TrayController {
    _tray: TrayIcon,
    layout_items: Vec<(tray_icon::menu::MenuId, LayoutMode, CheckMenuItem)>,
    pause_item: CheckMenuItem,
    reload_id: tray_icon::menu::MenuId,
    settings_id: tray_icon::menu::MenuId,
    restart_id: tray_icon::menu::MenuId,
    exit_id: tray_icon::menu::MenuId,
}

impl TrayController {
    pub fn new() -> anyhow::Result<Self> {
        let menu = Menu::new();
        let mut layout_items = Vec::new();
        for mode in LayoutMode::ALL {
            let checked = mode == LayoutMode::Chain;
            let item = CheckMenuItem::new(mode.label(), true, checked, None);
            layout_items.push((item.id().clone(), mode, item.clone()));
            menu.append(&item)?;
        }
        menu.append(&PredefinedMenuItem::separator())?;

        let pause_item = CheckMenuItem::new("Pause (Ctrl+Alt+P)", true, false, None);
        let reload_item = MenuItem::new("Reload config.toml", true, None);
        let settings_item = MenuItem::new("Settings...", true, None);
        let elevated = openribbon_win32::window::running_elevated();
        let restart = MenuItem::new(
            if elevated {
                "Running as administrator"
            } else {
                "Restart as administrator (Task Manager)..."
            },
            !elevated,
            None,
        );
        let exit_item = MenuItem::new("Exit OpenRibbon", true, None);

        let reload_id = reload_item.id().clone();
        let settings_id = settings_item.id().clone();
        let exit_id = exit_item.id().clone();

        menu.append(&pause_item)?;
        menu.append(&reload_item)?;
        menu.append(&settings_item)?;
        menu.append(&restart)?;
        menu.append(&PredefinedMenuItem::separator())?;
        menu.append(&exit_item)?;

        let icon = build_ribbon_icon()?;
        let tray = TrayIconBuilder::new()
            .with_menu(Box::new(menu))
            .with_tooltip("OpenRibbon — Scrolling Window Manager")
            .with_icon(icon)
            .build()?;

        Ok(Self {
            _tray: tray,
            layout_items,
            pause_item,
            reload_id,
            settings_id,
            restart_id: restart.id().clone(),
            exit_id,
        })
    }

    pub fn set_active_layout(&self, active: LayoutMode) {
        for (_, mode, item) in &self.layout_items {
            item.set_checked(*mode == active);
        }
    }

    pub fn set_paused(&self, paused: bool) {
        self.pause_item.set_checked(paused);
    }

    pub fn poll_action(&self) -> Option<TrayAction> {
        if let Ok(ev) = MenuEvent::receiver().try_recv() {
            if ev.id == *self.pause_item.id() {
                return Some(TrayAction::TogglePause);
            }
            if ev.id == self.reload_id {
                return Some(TrayAction::ReloadConfig);
            }
            if ev.id == self.settings_id {
                return Some(TrayAction::OpenSettings);
            }
            if ev.id == self.restart_id {
                return Some(TrayAction::RestartElevated);
            }
            if ev.id == self.exit_id {
                return Some(TrayAction::Exit);
            }
            for (id, mode, _) in &self.layout_items {
                if ev.id == *id {
                    return Some(TrayAction::SetLayout(*mode));
                }
            }
        }
        None
    }
}

fn build_ribbon_icon() -> anyhow::Result<Icon> {
    let mut rgba = Vec::with_capacity(16 * 16 * 4);
    for y in 0..16 {
        for x in 0..16 {
            let border = x == 0 || x == 15 || y == 0 || y == 15;
            let bar = (3..=6).contains(&x) && (3..=12).contains(&y)
                || (8..=12).contains(&x) && (3..=12).contains(&y);
            if border {
                rgba.extend_from_slice(&[30, 64, 175, 255]);
            } else if bar {
                rgba.extend_from_slice(&[248, 250, 252, 255]);
            } else {
                rgba.extend_from_slice(&[59, 130, 246, 255]);
            }
        }
    }
    Ok(Icon::from_rgba(rgba, 16, 16)?)
}
