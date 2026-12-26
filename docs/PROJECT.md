# Project Reference

## Architecture Overview
OpenRibbon is a scrolling window manager for Windows 10/11 organized as a 4-crate Rust workspace:
- **`openribbon-core`**: Platform-independent strip state machine (`MonitorStrip`, `Column`, `SpringAxis` damped harmonic oscillator, 8 preset grid layouts, TOML config schema).
- **`openribbon-win32`**: Windows platform layer (`windows-rs`) handling monitor enumeration, smart window filtering, DWM invisible-border compensation, `DeferWindowPos` batch positioning, `DWMWA_CLOAK` off-screen anti-bleed, `SetWinEventHook` lifecycle tracking, `WH_KEYBOARD_LL` / `WH_MOUSE_LL` input hooks, and Named Pipe IPC.
- **`openribbon-cli`**: Lightweight CLI (`openribbon.exe`) and `openribbon://` / `ribbon://` URL scheme dispatcher communicating over `\\.\pipe\openribbon-ipc`.
- **`openribbon-app`**: Background daemon, 60/120Hz spring animation tick loop, `tray-icon` system tray menu, and `egui` settings window.

## Tech Stack
- **Language / Runtime**: Rust (MSVC toolchain) — *TBD: verify/install on host*
- **Win32 Bindings**: `windows` (`windows-rs`)
- **UI**: `tray-icon`, `egui` / `eframe`
- **Config & CLI**: `serde`, `toml`, `clap`
- **License**: MIT

## Directory Structure
```text
openribbon/
├── AGENTS.md
├── LICENSE                    # (pending scaffold)
├── Cargo.toml                 # (pending scaffold)
├── crates/
│   ├── openribbon-core/       # (pending scaffold)
│   ├── openribbon-win32/      # (pending scaffold)
│   ├── openribbon-cli/        # (pending scaffold)
│   └── openribbon-app/        # (pending scaffold)
└── docs/
    ├── DECISIONS.md
    ├── HANDOFF.md
    ├── PLANS.md
    ├── PRD.md
    ├── PROJECT.md
    ├── TASKS.md
    └── UPDATES.md
```

## Environment & Setup
- OS: Windows 10 / 11
- Toolchain: Rust (MSVC) via `rustup` (not yet verified on `PATH`)
- Config path (runtime): `%APPDATA%\OpenRibbon\config.toml`

## Build, Run & Test Commands
- **Test**: `cargo test --workspace`
- **Build (Release)**: `cargo build --release --workspace`
- **Run Daemon**: `cargo run -p openribbon-app`
- **CLI**: `cargo run -p openribbon-cli -- <command>`

## Key Flows & Integrations
1. **Window Lifecycle**: Startup enumerates existing windows, including minimized windows by saved bounds. The foreground window stays in view. `SetWinEventHook` tracks show, destroy, hide, focus, minimize, restore and uncloak events. The strip computes placements and Win32 restores minimized windows as they enter view.
2. **Input**: `WH_KEYBOARD_LL` / `WH_MOUSE_LL` captures `Ctrl+Alt` chords, `Win+Alt` grid layouts, and `Alt + Scroll` pan deltas -> dispatches to `Engine` -> updates `SpringAxis` target.
3. **IPC**: `openribbon-cli` sends JSON commands over `\\.\pipe\openribbon-ipc` to `openribbon-app`.
