# Tasks

## In Progress
- [ ] User desktop verification of Grid swaps across row boundaries
- [ ] Verify administrator restart and live Task Manager placement before and after launch
- [ ] Manual verification on Windows 10/11 desktop (single & multi-monitor)

## Pending
- [ ] GitHub Actions CI workflow for automated tests and Windows release builds

## Completed
- [x] Publish v0.1.7 Grid swap release. CI and release workflow passed.
- [x] Add focused Grid swaps with Win+Alt+Shift+Left/Right and support existing shortcut configs
- [x] Publish v0.1.6 commit and release assets on GitHub
- [x] User verified Settings, Control Panel and grid overflow. Added Task Manager elevation handling and closed the gap after removing the last column.
- [x] Minimize grid overflow and restore it when slots become available. Verified with six disposable Win32 windows.
- [x] User verified Chain overlap fix
- [x] Include minimized windows at startup and handle system app frames, restore and uncloak events
- [x] Account for minimum window widths during Chain scrolling and handle rejected DWM cloak requests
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
