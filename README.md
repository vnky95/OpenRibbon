# OpenRibbon

A free, open-source (MIT) **scrolling & grid window manager for Windows 10/11**, written in Rust — built as a free, open-source Windows alternative to [Ribbon](https://meetribbon.app/).

Instead of cramping windows into tiny tiles as you open more apps, **Chain (Scrolling Strip)** mode keeps each window at a readable column width (`1/4`, `1/3`, `1/2`, `2/3`, `3/4`, `Full`) on an endless horizontal strip per monitor—or switch instantly to **2–12 window grid layouts** via hotkeys, the system tray, or the **Bottom-Edge Drag-to-Snap Overlay**.

---

## Features

- **Chain (Scrolling Strip)** *(Default)*: New windows open beside the focused column without shrinking existing ones. Smoothly glide along the strip with `Alt + Scroll` or keyboard chords.
- **2–12 Window Grid Layouts**: Switch between `Chain`, `2`, `3`, `2+1`, `1+2`, `4`, `5`, `6`, `7`, `8`, `9` (`3×3`), `10` (`4+4+2`), `11` (`4+4+3`), and `12` (`3×4`).
- **Focused Window Highlight (Windows 11)**: Light-blue (`#60A5FA`) DWM border around the active window in `Chain` mode.
- **Bottom-Edge Drag-to-Snap Overlay**: Drag any window to the bottom edge of your screen to pop up a visual layout & zone picker without conflicting with Windows's top/left/right Snap.
- **Stacks & Floating**: Stack multiple windows into one column (`Ctrl+Alt+S`), unstack (`Ctrl+Alt+Shift+S`), or float any window (`Ctrl+Alt+Space`).
- **Multi-Monitor Independent Strips**: Each display keeps its own strip/layout, with `DWMWA_CLOAK` off-screen anti-bleed so hidden strip columns never bleed onto adjacent monitors.
- **Tray-Only Background Daemon**: Runs cleanly in the Windows system tray without keeping a CMD/PowerShell window open.
- **CLI, URL Scheme & TOML Config**: Control everything via `openribbon.exe`, `openribbon://` URLs, or `%APPDATA%\OpenRibbon\config.toml`.

---

## Installation

### Option 1: Windows Installer (Recommended)
1. Download **`OpenRibbon-Setup-x64.exe`** from [Releases](https://github.com/vnky95/OpenRibbon/releases).
2. Run the installer. *(Note: Because the binary is not signed with a paid Authenticode certificate, Windows SmartScreen may show "Windows protected your PC" — click **More info** → **Run anyway**.)*
3. Optional installer tasks:
   - Start OpenRibbon automatically when Windows starts
   - Add `openribbon` CLI to user `PATH`
   - Register `openribbon://` URL protocol handler

### Option 2: Portable ZIP
Download **`OpenRibbon-windows-x64.zip`** from [Releases](https://github.com/vnky95/OpenRibbon/releases), extract, and run `openribbon-app.exe`.

To tile an elevated Task Manager, right-click the OpenRibbon tray icon, select **Restart as administrator (Task Manager)...** and approve the Windows prompt. The new instance rescans open windows and starts in Chain. Without elevation, Task Manager stays independent when Windows restricts access.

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

### Grid Layouts (`Win + Alt`)
| Shortcut | Layout |
| --- | --- |
| `Win+Alt+\` | `Chain` (Scrolling Strip) |
| `Win+Alt+2` | `2` — Side by Side |
| `Win+Alt+3` | `3` — Three in a Row |
| `Win+Alt+Left` / `Right` | `2+1` / `1+2` |
| `Win+Alt+Shift+Left` / `Right` | Swap the focused window with the previous or next visible grid window, reading left to right across rows. Focus follows the moved window. |
| `Win+Alt+4` | `4` — 2×2 Grid |
| `Win+Alt+5` | `5` — Top 3 + Bottom 2 |
| `Win+Alt+6` | `6` — 2×3 Grid |
| `Win+Alt+7` | `7` — 7-Window Grid |
| `Win+Alt+8` | `8` — 2×4 Grid |
| `Win+Alt+9` | `9` — 3×3 Grid |
| Tray / Snap Overlay / CLI | `10` (`4+4+2`), `11` (`4+4+3`), `12` (`3×4`) |

### Mouse / Trackpad
- **`Alt + Scroll`** (vertical or horizontal): Pan along the `Chain` strip and focus the landed column.
- **Drag window to bottom edge**: Opens the Drag-to-Snap layout & zone overlay.

---

## CLI & URL Scheme

```powershell
openribbon focus east
openribbon width 0.5
openribbon layout chain
openribbon layout 6
openribbon move next-display
openribbon open-url "openribbon://width?ratio=0.5"
```

---

## Configuration

Settings are stored in `%APPDATA%\OpenRibbon\config.toml` (auto-created on first launch) and can also be adjusted from **Tray → Settings...**:
- `spring_duration_ms`, `spring_damping`
- `gap_px` (default `0`), `margin_px` (default `0`), `default_width_ratio` (default `0.5`)
- `[[rules]]` to auto-`float` or `ignore` specific `app_exe`, `class_name`, or `title_contains`
- `[[keybinds]]` to customize any shortcut

---

## Build from Source

Requires Rust (`stable` MSVC or `x86_64-pc-windows-gnullvm`):

```powershell
cargo test --workspace
cargo build --release --workspace
```

## License
MIT — see [LICENSE](LICENSE).
