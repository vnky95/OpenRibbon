# Execution Plans

## Active Plan
- [ ] Manual desktop verification of `target\release\openribbon-app.exe` and `target\release\openribbon.exe` on Windows 10/11

## Queued / Upcoming Plans
- GitHub Actions CI workflow for automated `cargo test` and Windows release builds.

## Completed Plans
- [x] **2026-12-24 — Full Ribbon v1 Parity for Windows (`openribbon`)**:
  - Phase 0: Installed `stable-x86_64-pc-windows-gnullvm` + `LLVM-MinGW`, scaffolded Cargo workspace and MIT `LICENSE`.
  - Phase 1: Implemented `openribbon-core` (`SpringAxis`, `MonitorStrip`, `Column`, 8 grid layouts, TOML `config`) with 6 passing unit tests.
  - Phase 2: Implemented `openribbon-win32` (`DeferWindowPos` + `DWMWA_CLOAK`, `SetWinEventHook`, `WH_KEYBOARD_LL`, `WH_MOUSE_LL`, Named Pipe IPC).
  - Phase 3: Implemented `openribbon-cli` (`openribbon.exe` + `openribbon://` / `ribbon://` URL dispatcher).
  - Phase 4: Implemented `openribbon-app` (60Hz spring daemon, `tray-icon` menu, `egui` settings UI).
  - Phase 5: `cargo test --workspace` (6 passed) and `cargo build --release --workspace` (clean, 0 warnings).
