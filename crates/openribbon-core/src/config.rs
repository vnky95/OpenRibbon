use crate::layouts::LayoutMode;
use crate::strip::Direction;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "kebab-case")]
pub enum Command {
    Focus { dir: Direction },
    FocusFirst,
    FocusLast,
    Jump { index: usize },
    Swap { dir: Direction },
    MoveToNextDisplay,
    SetWidth { ratio: f64 },
    CycleWidth,
    FullWidth,
    StackWithNext,
    Unstack,
    ToggleFloat,
    SetLayout { mode: LayoutMode },
    SnapToZone { win: isize, mode: LayoutMode, slot: usize },
    TogglePause,
    ReloadConfig,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum RuleAction {
    Float,
    Ignore,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WindowRule {
    pub app_exe: Option<String>,
    pub title_contains: Option<String>,
    pub class_name: Option<String>,
    pub action: RuleAction,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScrollPanConfig {
    pub enabled: bool,
    pub sensitivity: f64,
}

impl Default for ScrollPanConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            sensitivity: 1.0,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct KeybindEntry {
    pub chord: String,
    pub command: Command,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Config {
    pub spring_duration_ms: f64,
    pub spring_damping: f64,
    pub gap_px: i32,
    pub margin_px: i32,
    pub default_width_ratio: f64,
    pub scroll_pan: ScrollPanConfig,
    pub keybinds: Vec<KeybindEntry>,
    pub rules: Vec<WindowRule>,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            spring_duration_ms: 380.0,
            spring_damping: 0.92,
            gap_px: 0,
            margin_px: 0,
            default_width_ratio: 0.5,
            scroll_pan: ScrollPanConfig::default(),
            keybinds: default_keybinds(),
            rules: vec![
                WindowRule {
                    app_exe: Some("Taskmgr.exe".into()),
                    title_contains: None,
                    class_name: None,
                    action: RuleAction::Float,
                },
                WindowRule {
                    app_exe: Some("SnippingTool.exe".into()),
                    title_contains: None,
                    class_name: None,
                    action: RuleAction::Float,
                },
            ],
        }
    }
}

pub fn default_keybinds() -> Vec<KeybindEntry> {
    vec![
        KeybindEntry { chord: "Ctrl+Alt+Right".into(), command: Command::Focus { dir: Direction::East } },
        KeybindEntry { chord: "Ctrl+Alt+Left".into(), command: Command::Focus { dir: Direction::West } },
        KeybindEntry { chord: "Ctrl+Alt+Shift+Right".into(), command: Command::Swap { dir: Direction::East } },
        KeybindEntry { chord: "Ctrl+Alt+Shift+Left".into(), command: Command::Swap { dir: Direction::West } },
        KeybindEntry { chord: "Ctrl+Alt+R".into(), command: Command::CycleWidth },
        KeybindEntry { chord: "Ctrl+Alt+F".into(), command: Command::FullWidth },
        KeybindEntry { chord: "Ctrl+Alt+S".into(), command: Command::StackWithNext },
        KeybindEntry { chord: "Ctrl+Alt+Shift+S".into(), command: Command::Unstack },
        KeybindEntry { chord: "Ctrl+Alt+Space".into(), command: Command::ToggleFloat },
        KeybindEntry { chord: "Ctrl+Alt+P".into(), command: Command::TogglePause },
        KeybindEntry { chord: "Ctrl+Alt+N".into(), command: Command::MoveToNextDisplay },
        KeybindEntry { chord: "Ctrl+Alt+1".into(), command: Command::Jump { index: 1 } },
        KeybindEntry { chord: "Ctrl+Alt+2".into(), command: Command::Jump { index: 2 } },
        KeybindEntry { chord: "Ctrl+Alt+3".into(), command: Command::Jump { index: 3 } },
        KeybindEntry { chord: "Ctrl+Alt+4".into(), command: Command::Jump { index: 4 } },
        KeybindEntry { chord: "Ctrl+Alt+Oem4".into(), command: Command::FocusFirst }, // [
        KeybindEntry { chord: "Ctrl+Alt+Oem6".into(), command: Command::FocusLast },  // ]
        KeybindEntry { chord: "Win+Alt+2".into(), command: Command::SetLayout { mode: LayoutMode::Grid2 } },
        KeybindEntry { chord: "Win+Alt+3".into(), command: Command::SetLayout { mode: LayoutMode::Grid3 } },
        KeybindEntry { chord: "Win+Alt+Left".into(), command: Command::SetLayout { mode: LayoutMode::Grid2Plus1 } },
        KeybindEntry { chord: "Win+Alt+Right".into(), command: Command::SetLayout { mode: LayoutMode::Grid1Plus2 } },
        KeybindEntry { chord: "Win+Alt+4".into(), command: Command::SetLayout { mode: LayoutMode::Grid4 } },
        KeybindEntry { chord: "Win+Alt+5".into(), command: Command::SetLayout { mode: LayoutMode::Grid5 } },
        KeybindEntry { chord: "Win+Alt+6".into(), command: Command::SetLayout { mode: LayoutMode::Grid6 } },
        KeybindEntry { chord: "Win+Alt+7".into(), command: Command::SetLayout { mode: LayoutMode::Grid7 } },
        KeybindEntry { chord: "Win+Alt+8".into(), command: Command::SetLayout { mode: LayoutMode::Grid8 } },
        KeybindEntry { chord: "Win+Alt+9".into(), command: Command::SetLayout { mode: LayoutMode::Grid9 } },
        KeybindEntry { chord: "Win+Alt+Oem5".into(), command: Command::SetLayout { mode: LayoutMode::Chain } },
    ]
}

impl Config {
    pub fn from_toml_str(s: &str) -> Result<Self, toml::de::Error> {
        toml::from_str(s)
    }

    pub fn to_toml_string(&self) -> Result<String, toml::ser::Error> {
        toml::to_string_pretty(self)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_config_roundtrips_toml() {
        let cfg = Config::default();
        let s = cfg.to_toml_string().unwrap();
        let parsed = Config::from_toml_str(&s).unwrap();
        assert_eq!(parsed.gap_px, cfg.gap_px);
        assert_eq!(parsed.keybinds.len(), cfg.keybinds.len());
    }
}
