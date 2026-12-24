# Updates Log

Reverse-chronological log of file edits and brief descriptions of what changed.
Add new entries at the **top** below this line.

---

## 2026-12-24 18:54 — v0.1.4: Tray-Only Mode, Atomic Scroll, Anti-Overlap & Pause Shortcut
- **Summary**: Added `windows_subsystem = "windows"` (tray-only background app without CMD), `BeginDeferWindowPos` atomic frame positioning + `x_shift` anti-overlap for clamped `1/4` windows, 120Hz (`8ms`) spring tick, `Ctrl+Alt+P` pause/resume shortcut, `CheckMenuItem` tray checkmarks, `openribbon-macos` crate, Inno Setup installer (`vnky95`), and cross-platform `README.md`.
- **Files Edited**: `crates/openribbon-core/src/{config,layouts,strip}.rs`, `crates/openribbon-win32/src/{hooks,lib,window}.rs`, `crates/openribbon-app/src/{main,snap_overlay,tray}.rs`, `crates/openribbon-cli/src/main.rs`, `crates/openribbon-macos/`, `installer/OpenRibbon.iss`, `.github/workflows/{ci,release}.yml`, `README.md`.

---

## 2026-12-24 14:32 — Implemented OpenRibbon & Built Release Binaries
- **Summary**: Implemented all 4 crates (`openribbon-core`, `openribbon-win32`, `openribbon-cli`, `openribbon-app`), passed `cargo test --workspace` (6/6), and built `cargo build --release --workspace` cleanly.
- **Files Created/Edited**:
  - `Cargo.toml`, `LICENSE`, `README.md`
  - `crates/openribbon-core/` (`Cargo.toml`, `src/lib.rs`, `src/spring.rs`, `src/layouts.rs`, `src/strip.rs`, `src/config.rs`)
  - `crates/openribbon-win32/` (`Cargo.toml`, `src/lib.rs`, `src/window.rs`, `src/hooks.rs`, `src/ipc.rs`)
  - `crates/openribbon-cli/` (`Cargo.toml`, `src/main.rs`)
  - `crates/openribbon-app/` (`Cargo.toml`, `src/main.rs`, `src/tray.rs`, `src/settings_ui.rs`)
  - `docs/HANDOFF.md`, `docs/TASKS.md`, `docs/PLANS.md`, `docs/UPDATES.md`

---

## 2026-12-24 14:05 — Initialized Project Memory
- **Summary**: Bootstrapped OpenRibbon project memory (`AGENTS.md` and `docs/`) based on reverse-engineering of `meetribbon.app` and user design-tree decisions.
- **Files Edited**:
  - `AGENTS.md` — Added Rust/MIT rules and `docs/` memory pointers.
  - `docs/PRD.md`, `docs/PROJECT.md`, `docs/PLANS.md`, `docs/TASKS.md`, `docs/DECISIONS.md`, `docs/UPDATES.md`, `docs/HANDOFF.md` — Populated initial requirements, architecture, ADRs, tasks, and handoff state.
