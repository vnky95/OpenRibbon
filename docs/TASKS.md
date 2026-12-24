# Tasks

## In Progress
- [ ] Manual verification on Windows 10/11 desktop (single & multi-monitor)

## Pending
- [ ] GitHub Actions CI workflow for automated tests and Windows release builds

## Completed
- [x] Reverse-engineered `meetribbon.app` feature set and `ribbon-launch.mp4`
- [x] Completed design-tree interview (`/grill-me`) for Windows architecture
- [x] Initialized project memory (`AGENTS.md` and `docs/`)
- [x] Verified/installed Rust toolchain (`rustc 1.100.1`, `stable-x86_64-pc-windows-gnullvm` + `LLVM-MinGW`)
- [x] Scaffolded Cargo workspace (`Cargo.toml`, `LICENSE`, `README.md`, 4 crates)
- [x] Implemented `openribbon-core` (`SpringAxis`, `MonitorStrip`, `Column`, 8 grid layouts, TOML config) + 6 unit tests
- [x] Implemented `openribbon-win32` (monitor enum, smart window filter, DWM border compensation, `DeferWindowPos` + `DWMWA_CLOAK`, `SetWinEventHook`, `WH_KEYBOARD_LL`, `WH_MOUSE_LL`, Named Pipe IPC)
- [x] Implemented `openribbon-cli` (`focus`, `move`, `width`, `jump`, `stack`, `unstack`, `float`, `layout`, `open-url`)
- [x] Implemented `openribbon-app` (daemon loop, `tray-icon` menu, `egui` settings UI)
- [x] Ran `cargo test --workspace` (6 passed) and `cargo build --release --workspace` (0 warnings)
