# Architecture Decisions

Record non-obvious engineering decisions here so future agents understand **why** a choice was made before changing it.

## ADR-001: Rust Workspace with `windows-rs` + `tray-icon` / `egui`
Status: Accepted
Decision:
Build OpenRibbon as a 4-crate Rust workspace (`openribbon-core`, `openribbon-win32`, `openribbon-cli`, `openribbon-app`) using `windows-rs` for Win32/DWM APIs and `tray-icon` + `egui` for system tray and settings UI.
Reason:
Matches Ribbon's own Rust core (`ribbon-core` / `SpringAxis`), produces a fast native single binary with zero runtime overhead, and cleanly separates testable layout math from Win32 side effects.
Tradeoff:
Requires MSVC Rust toolchain to build and direct Win32/DWM interop code.
Revisit:
If rich native Windows 11 Mica/WinUI settings views become necessary and `egui` proves limiting.

## ADR-002: MIT License
Status: Accepted
Decision:
License the repository under the MIT License.
Reason:
Maximizes open-source adoption, forks, and community contributions.
Tradeoff:
Permits proprietary downstream derivatives.
Revisit:
Never (unless project owners explicitly decide to relicense future versions).

## ADR-003: Off-Screen Anti-Bleed via `DWMWA_CLOAK` + `DeferWindowPos`
Status: Accepted
Decision:
Position visible/partially-visible columns via `BeginDeferWindowPos` / `DeferWindowPos` / `EndDeferWindowPos`, and cloak completely off-screen columns using `DwmSetWindowAttribute(DWMWA_CLOAK)`.
Reason:
On multi-monitor Windows setups, moving a window past a monitor's edge without hiding/cloaking causes it to bleed onto the adjacent monitor. `DWMWA_CLOAK` hides the window visually without minimizing it or triggering app minimize/pause handlers.
Tradeoff:
Requires careful uncloaking on shutdown/crash (must uncloak all managed windows on exit/panic hook).
Revisit:
If any target apps misbehave when cloaked (e.g., pausing rendering), consider off-screen virtual-bounds clamping as a fallback per-rule.

**2026-12-26 amendment** — When a Chain window rejects cloaking, park it past the virtual desktop's right edge. Save an on-screen position for pause, float and quit. A forced process exit can bypass that restoration. Use the width actually accepted after a resize as a lower bound until the window leaves the strip so scrolling and visibility checks use the same geometry.

**2026-12-26 grid amendment** — Minimize windows without a grid slot to the taskbar. Track which windows OpenRibbon minimized so their minimize events preserve strip order and pause or exit restores only those windows. Chain still uses cloaking and parking.

## ADR-004: Default Global Hotkeys (`Ctrl+Alt` Strip, `Win+Alt` Grids) & `Alt + Scroll` Panning
Status: Accepted
Decision:
Use `Ctrl+Alt` for strip navigation/manipulation, `Win+Alt` for the 8 preset grid layouts (via `WH_KEYBOARD_LL`), and `Alt + Mouse/Trackpad Scroll` (via `WH_MOUSE_LL`) for smooth horizontal panning. All bindings are customizable in `config.toml`.
Reason:
Mirrors Ribbon's macOS `Ctrl+Opt` / `Cmd+Ctrl` ergonomics while avoiding Windows `Win+Left/Right` Snap and `Win+1..9` taskbar conflicts, and works reliably across all Windows mice and Precision Touchpads.
Tradeoff:
Low-level hooks (`WH_KEYBOARD_LL` / `WH_MOUSE_LL`) require a dedicated message-pump thread and must return quickly to avoid input lag.
Revisit:
If users request native 3-finger Precision Touchpad gesture interception in v2.

**Grid swaps** — Use Win+Alt+Shift+Left/Right to exchange the focused window with the previous or next visible slot in reading order. Cross row boundaries and stop at the ends of the grid. Preserve Chain stack sizes and skip minimized overflow. Older configs with layout commands inherit these shortcuts in memory unless already assigned or remapped.

## ADR-005: Smart Auto-Filter + TOML `[[rules]]`
Status: Accepted
Decision:
Automatically filter managed windows using `WS_VISIBLE`, `WS_CAPTION`, `WS_THICKFRAME`, non-toolwindow, non-owned, virtual-desktop awareness (`DWMWA_CLOAKED`), and minimum size, supplemented by user `[[rules]]` in `config.toml` for `float` / `ignore`.
Reason:
Prevents splash screens, dialogs, and system overlays from hijacking the strip while keeping configuration minimal.
Tradeoff:
Some non-standard borderless/custom-chrome apps may need an explicit `[[rules]]` entry.
Revisit:
Add a Tray "Inspect Active Window" helper if users struggle to find `app_exe`/`class_name` for custom rules.

**Task Manager (2026-12-26)** — Skip elevated Task Manager when OpenRibbon lacks elevation. Treat unreadable Task Manager tokens conservatively. The user can restart through the tray with Windows UAC approval. The new process rescans windows and starts in Chain.

**2026-12-26 amendment** — Startup checks minimized windows against their saved dimensions. Only columns entering the viewport restore their windows. A later explicit minimize removes the window until restore. Known system frames can omit standard chrome, while owner, child, tool, cloak and user rule checks still apply. Elevated windows may require a matching administrator launch.
