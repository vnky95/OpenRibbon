# OpenRibbon

A free, open-source (MIT) **scrolling & grid window manager for Windows 10/11 and macOS**, written in Rust — built as a free, open-source alternative to [Ribbon](https://meetribbon.app/).

Instead of cramping windows into tiny tiles as you open more apps, **Chain (Scrolling Strip)** mode keeps each window at a readable column width (`1/4`, `1/3`, `1/2`, `2/3`, `3/4`, `Full`) on an endless horizontal strip per monitor—or switch instantly to **2–12 window grid layouts** via hotkeys, the system tray / menu bar, or the **Bottom-Edge Drag-to-Snap Overlay** (Windows).

---

## Features

- **Chain (Scrolling Strip)** *(Default)*: New windows open beside the focused column without shrinking existing ones. Smoothly glide along the strip with `Alt + Scroll` or keyboard chords.
- **2–12 Window Grid Layouts**: Switch between `Chain`, `2`, `3`, `2+1`, `1+2`, `4`, `5`, `6`, `7`, `8`, `9` (`3×3`), `10` (`4+4+2`), `11` (`4+4+3`), and `12` (`3×4`).
- **Focused Window Highlight (Windows 11)**: Light-blue (`#60A5FA`) DWM border around the active window in `Chain` mode.
- **Bottom-Edge Drag-to-Snap Overlay (Windows)**: Drag any window to the bottom edge of your screen to pop up a visual layout & zone picker without conflicting with Windows's top/left/right Snap.
- **Stacks & Floating**: Stack multiple windows into one column (`Ctrl+Alt+S`), unstack (`Ctrl+Alt+Shift+S`), or float any window (`Ctrl+Alt+Space`).
- **Multi-Monitor Independent Strips**: Each display keeps its own strip/layout, with `DWMWA_CLOAK` off-screen anti-bleed on Windows.
- **CLI, URL Scheme & TOML Config**: Control everything via `openribbon`, `openribbon://` URLs, or `config.toml`.

---

## Installation

### Windows 10 / 11
1. Download **`OpenRibbon-Setup-x64.exe`** (installer) or **`OpenRibbon-windows-x64.zip`** (portable) from [Releases](https://github.com/vnky95/OpenRibbon/releases).
2. Run the installer. *(Note: Unsigned binaries may show Windows SmartScreen — click **More info** → **Run anyway**.)*
3. Optional installer tasks: auto-start on login, add `openribbon` CLI to user `PATH`, register `openribbon://` URL protocol.

### macOS
1. Download **`OpenRibbon-macos.tar.gz`** from [Releases](https://github.com/vnky95/OpenRibbon/releases) and extract:
   ```bash
   tar -xzf OpenRibbon-macos.tar.gz
   ```
2. If macOS Gatekeeper blocks the unsigned binary:
   ```bash
   xattr -cr openribbon-app openribbon
   ```
3. Grant Accessibility permission in **System Settings → Privacy & Security → Accessibility** so OpenRibbon can move/resize windows, then run `./openribbon-app`.

---

## Controls & Shortcuts

### Strip Navigation (`Ctrl + Alt`)
| Shortcut | Action |
| --- | --- |
| `Ctrl+Alt+Left` / `Right` | Focus previous / next column |
| `Ctrl+Alt+Shift+Left` / `Right` | Swap column with neighbour |
| `Ctrl+Alt+R` | Cycle column width (`1/3 → 1/2 → 2/3 → Full`) |
| `Ctrl+Alt+F` | Full width (`1.0`) |
| `Ctrl+Alt+S` / `Ctrl+Alt+Shift+S` | Stack with next / Unstack |
| `Ctrl+Alt+Space` | Toggle floating |
| `Ctrl+Alt+P` | Toggle pause / resume all scrolling & tiling |
| `Ctrl+Alt+1..4` | Jump to column 1–4 |
| `Ctrl+Alt+[` / `]` | Focus first / last column |
| `Ctrl+Alt+N` | Move focused window to next display |

### Grid Layouts (`Win + Alt` on Windows)
| Shortcut | Layout |
| --- | --- |
| `Win+Alt+\` | `Chain` (Scrolling Strip) |
| `Win+Alt+2` | `2` — Side by Side |
| `Win+Alt+3` | `3` — Three in a Row |
| `Win+Alt+Left` / `Right` | `2+1` / `1+2` |
| `Win+Alt+4` | `4` — 2×2 Grid |
| `Win+Alt+5` | `5` — Top 3 + Bottom 2 |
| `Win+Alt+6` | `6` — 2×3 Grid |
| `Win+Alt+7` | `7` — 7-Window Grid |
| `Win+Alt+8` | `8` — 2×4 Grid |
| `Win+Alt+9` | `9` — 3×3 Grid |
| Tray / Snap Overlay / CLI | `10` (`4+4+2`), `11` (`4+4+3`), `12` (`3×4`) |

### Mouse / Trackpad (Windows)
- **`Alt + Scroll`** (vertical or horizontal): Pan along the `Chain` strip and focus the landed column.
- **Drag window to bottom edge**: Opens the Drag-to-Snap layout & zone overlay.

---

## CLI & URL Scheme

```bash
openribbon focus east
openribbon width 0.5
openribbon layout chain
openribbon layout 6
openribbon move next-display
openribbon open-url "openribbon://width?ratio=0.5"
```

---

## Configuration

- **Windows**: `%APPDATA%\OpenRibbon\config.toml`
- **macOS**: `./OpenRibbon/config.toml` (or via **Tray → Settings...**)

Configurable options: `spring_duration_ms`, `spring_damping`, `gap_px` (default `0`), `margin_px` (default `0`), `default_width_ratio` (default `0.5`), `[[rules]]`, and `[[keybinds]]`.

---

## Build from Source

Requires Rust (`stable`):

```bash
cargo test --workspace
cargo build --release --workspace
```

*(On macOS, build the macOS crates with `cargo build --release -p openribbon-app -p openribbon-cli`.)*

## License
MIT — see [LICENSE](LICENSE).
