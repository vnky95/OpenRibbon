# Updates Log

Reverse-chronological log of file edits and brief descriptions of what changed.
Add new entries at the **top** below this line.

---

## 2026-12-26 — OpenRibbon v0.1.7 released
- Committed as `b6e4653`, tagged `v0.1.7` and pushed to GitHub.
- All 18 tests passed locally. GitHub CI and the Release workflow succeeded, with Windows installer and ZIP assets.

---

## 2026-12-26 — Grid window swaps
- Updated `crates/openribbon-core/src/{config,strip}.rs`, `crates/openribbon-win32/src/hooks.rs`, `crates/openribbon-app/src/main.rs` and `README.md` for focused swaps across visible grid rows and existing shortcut lists.
- Updated `docs/{HANDOFF,TASKS,DECISIONS,UPDATES}.md`. All 18 tests passed and the release build succeeded. Local changes await desktop testing.

---

## 2026-12-26 — OpenRibbon v0.1.6 released
- Committed and pushed as `a75e551`, tagged `v0.1.6`.
- GitHub CI and Release workflows succeeded. The Windows installer and ZIP were attached to the GitHub release.

---

## 2026-12-26 — Task Manager permissions
- Updated `crates/openribbon-win32/{Cargo.toml,src/window.rs}`, `crates/openribbon-app/src/{main,tray}.rs` and `README.md` with Task Manager elevation checks and an optional administrator restart. Updated `crates/openribbon-core/src/strip.rs` to close the gap after column removal.
- Updated `docs/{HANDOFF,TASKS,DECISIONS,UPDATES}.md`. All 15 tests passed and release built. Live UAC and Task Manager placement still need verification.

---

## 2026-12-26 — Minimize windows beyond grid capacity
- Updated `crates/openribbon-win32/src/{window,hooks}.rs` and `crates/openribbon-app/src/main.rs` to distinguish automatic grid minimization from user actions. Updated `docs/{HANDOFF,TASKS,DECISIONS,UPDATES}.md`.
- Reproduced the six-to-four failure with disposable windows and verified restoration on expansion and release. All 13 tests passed and the release build succeeded.

---

## 2026-12-26 — Startup and system app discovery
- Updated `crates/openribbon-app/src/main.rs` and `crates/openribbon-win32/src/{hooks,window}.rs` for startup focus, minimized windows, system frames, delayed focus checks and restore/uncloak events. Closed process handles after executable lookup.
- Updated `docs/{HANDOFF,TASKS,PROJECT,DECISIONS,UPDATES}.md`. All 12 tests passed and the release build succeeded. A read-only desktop scan detected Task Manager and minimized Explorer. Live scrolling with the reported apps remains unverified.

---

## 2026-12-26 — Chain scrolling overlap
- Updated `crates/openribbon-core/src/strip.rs`, `crates/openribbon-app/src/main.rs` and `crates/openribbon-win32/src/{window,lib}.rs` to reserve accepted widths during scrolling and restore windows parked after failed cloaking. Added strip and Win32 regression tests.
- Removed unused anyhow from `crates/openribbon-win32/Cargo.toml` and `Cargo.lock`. Updated `docs/{HANDOFF,TASKS,DECISIONS,UPDATES}.md`.
- All 10 tests passed and the release build succeeded. User desktop verification pending.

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
