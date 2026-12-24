# OpenRibbon

Open-source (MIT) scrolling window manager for Windows 10/11, written in Rust.

Windows sit in columns on a continuous horizontal strip per monitor—open a new window beside your focused column without shrinking existing ones, glide along the strip with `Alt + Scroll`, stack/tab windows, or switch to 8 preset grid layouts.

## Features
- **Horizontal Scrolling Strip** with damped-spring physics (`SpringAxis`)
- **Persistent Column Widths** (`1/4`, `1/3`, `1/2`, `2/3`, `3/4`, `Full`)
- **Stacks & Floating** (`StackWithNext`, `Unstack`, `ToggleFloat`)
- **8 Preset Layouts** (`Chain`, `2`, `3`, `2+1`, `1+2`, `4`, `5`, `6`)
- **Multi-Monitor Independent Strips** with `DWMWA_CLOAK` off-screen anti-bleed
- **Alt + Mouse/Trackpad Scroll** horizontal strip panning
- **TOML Config** (`%APPDATA%\OpenRibbon\config.toml`) + `[[rules]]`
- **CLI & URL Scheme** (`openribbon focus east`, `openribbon://width?ratio=0.5`)

## Default Shortcuts
- `Ctrl+Alt+Left/Right` — Focus previous / next column
- `Ctrl+Alt+Shift+Left/Right` — Swap with neighbour
- `Ctrl+Alt+R` — Cycle width (`1/3 -> 1/2 -> 2/3 -> Full`)
- `Ctrl+Alt+F` — Full width
- `Ctrl+Alt+S` / `Ctrl+Alt+Shift+S` — Stack with next / Unstack
- `Ctrl+Alt+Space` — Toggle floating
- `Ctrl+Alt+1..4` — Jump to column 1–4
- `Ctrl+Alt+[` / `]` — Focus first / last column
- `Ctrl+Alt+N` — Move focused window to next display
- `Win+Alt+2..6`, `Win+Alt+Left/Right`, `Win+Alt+\` — Grid layouts & back to Chain

## Build & Run
```powershell
cargo test --workspace
cargo build --release --workspace
```
