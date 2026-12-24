use anyhow::{bail, Context, Result};
use clap::{Parser, Subcommand};
use openribbon_core::{Command, Direction, LayoutMode};
use std::io::Write;

#[cfg(target_os = "windows")]
const PIPE_NAME: &str = r"\\.\pipe\openribbon-ipc";
#[cfg(target_os = "macos")]
const SOCKET_PATH: &str = "/tmp/openribbon.sock";

#[derive(Parser)]
#[command(name = "openribbon", about = "CLI & URL dispatcher for OpenRibbon")]
struct Cli {
    #[command(subcommand)]
    cmd: CliCmd,
}

#[derive(Subcommand)]
enum CliCmd {
    /// Focus west, east, first, or last column
    Focus { target: String },
    /// Move/swap column west, east, or next-display
    Move { target: String },
    /// Set width ratio (0.25..1.0), cycle, or full
    Width { value: String },
    /// Jump to 1-based column index
    Jump { index: usize },
    /// Stack focused column with next
    Stack,
    /// Unstack focused column
    Unstack,
    /// Toggle floating on focused window
    Float,
    /// Switch layout: chain, 2, 3, 2+1, 1+2, 4, 5, 6
    Layout { mode: String },
    /// Pause or resume tiling
    Pause,
    /// Reload config.toml
    Reload,
    /// Handle an openribbon:// or ribbon:// URL
    OpenUrl { url: String },
}

fn parse_url_command(raw: &str) -> Result<Command> {
    let trimmed = raw
        .strip_prefix("openribbon://")
        .or_else(|| raw.strip_prefix("ribbon://"))
        .context("URL must start with openribbon:// or ribbon://")?;
    let (action, query) = trimmed.split_once('?').unwrap_or((trimmed, ""));
    let mut params = std::collections::HashMap::new();
    for pair in query.split('&').filter(|p| !p.is_empty()) {
        if let Some((k, v)) = pair.split_once('=') {
            params.insert(k.to_ascii_lowercase(), v.to_ascii_lowercase());
        }
    }
    match action.trim_end_matches('/').to_ascii_lowercase().as_str() {
        "focus" => match params.get("dir").map(String::as_str) {
            Some("west") | Some("left") => Ok(Command::Focus { dir: Direction::West }),
            Some("east") | Some("right") => Ok(Command::Focus { dir: Direction::East }),
            Some("first") => Ok(Command::FocusFirst),
            Some("last") => Ok(Command::FocusLast),
            _ => bail!("focus requires ?dir=west|east|first|last"),
        },
        "width" => {
            let ratio: f64 = params
                .get("ratio")
                .context("width requires ?ratio=0.5")?
                .parse()?;
            Ok(Command::SetWidth { ratio })
        }
        "layout" => {
            let mode_str = params.get("mode").context("layout requires ?mode=...")?;
            let mode = LayoutMode::from_name(mode_str).context("unknown layout mode")?;
            Ok(Command::SetLayout { mode })
        }
        "float" => Ok(Command::ToggleFloat),
        "stack" => Ok(Command::StackWithNext),
        "unstack" => Ok(Command::Unstack),
        other => bail!("unsupported URL action: {other}"),
    }
}

fn to_command(cli: CliCmd) -> Result<Command> {
    match cli {
        CliCmd::Focus { target } => match target.to_ascii_lowercase().as_str() {
            "west" | "left" => Ok(Command::Focus { dir: Direction::West }),
            "east" | "right" => Ok(Command::Focus { dir: Direction::East }),
            "first" => Ok(Command::FocusFirst),
            "last" => Ok(Command::FocusLast),
            _ => bail!("unknown focus target: {target}"),
        },
        CliCmd::Move { target } => match target.to_ascii_lowercase().as_str() {
            "west" | "left" => Ok(Command::Swap { dir: Direction::West }),
            "east" | "right" => Ok(Command::Swap { dir: Direction::East }),
            "next-display" | "display" => Ok(Command::MoveToNextDisplay),
            _ => bail!("unknown move target: {target}"),
        },
        CliCmd::Width { value } => match value.to_ascii_lowercase().as_str() {
            "cycle" => Ok(Command::CycleWidth),
            "full" => Ok(Command::FullWidth),
            other => Ok(Command::SetWidth {
                ratio: other.parse().context("invalid width ratio")?,
            }),
        },
        CliCmd::Jump { index } => Ok(Command::Jump { index }),
        CliCmd::Stack => Ok(Command::StackWithNext),
        CliCmd::Unstack => Ok(Command::Unstack),
        CliCmd::Float => Ok(Command::ToggleFloat),
        CliCmd::Layout { mode } => Ok(Command::SetLayout {
            mode: LayoutMode::from_name(&mode).context("unknown layout mode")?,
        }),
        CliCmd::Pause => Ok(Command::TogglePause),
        CliCmd::Reload => Ok(Command::ReloadConfig),
        CliCmd::OpenUrl { url } => parse_url_command(&url),
    }
}

fn main() -> Result<()> {
    let cli = Cli::parse();
    let cmd = to_command(cli.cmd)?;
    let line = serde_json::to_string(&cmd)?;
    #[cfg(target_os = "windows")]
    {
        let mut pipe = std::fs::OpenOptions::new()
            .write(true)
            .open(PIPE_NAME)
            .context("could not connect to OpenRibbon daemon (is openribbon-app running?)")?;
        writeln!(pipe, "{line}")?;
    }
    #[cfg(target_os = "macos")]
    {
        let mut sock = std::os::unix::net::UnixStream::connect(SOCKET_PATH)
            .context("could not connect to OpenRibbon daemon (is openribbon-app running?)")?;
        writeln!(sock, "{line}")?;
    }
    Ok(())
}
