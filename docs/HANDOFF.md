# Agent Handoff

> Living snapshot for incoming AI agents (Antigravity, Codex, Claude Code, etc.).
> Overwrite sections below on each handoff so the next agent can resume immediately.

- **Last Updated**: 2026-12-26
- **Last Agent / Session**: Codex — Task Manager elevation and closing the rightmost window

## Current Status
Local release changes for v0.1.6.

## What Was Just Completed
- Chain uses measured minimum widths. If DWM refuses to cloak a window, move it beyond the virtual desktop and restore it on release.
- User confirmed the overlap fix. Startup now includes minimized windows and preserves foreground focus. Hooks track restore and uncloak events.
- User confirmed grid overflow, Control Panel and Settings. Normal launches skip elevated Task Manager. The tray offers an administrator restart. Closing the last column now clamps scroll to the remaining width.
- All 15 workspace tests passed and the release build succeeded. The old running binary was renamed to `openribbon-app-before-task-manager-fix.exe`.

## Active Blockers / Open Questions
- **PATH note when building**: System `C:\MinGW\bin` contains a 32-bit `dlltool.exe`; when running `cargo` from a shell, ensure `LLVM-MinGW` bin precedes or replaces `C:\MinGW\bin` in `PATH`.

## Exact Next Steps
1. Exit the old instance and launch the new release. Verify the tray administrator restart, cancellation, Task Manager tiling and closing. Live elevation was not tested.
2. Check pause and quit after scrolling a window fully out of view.

## Key Files to Read First
- `AGENTS.md`
- `Cargo.toml`
- `docs/TASKS.md`
- `docs/DECISIONS.md`
