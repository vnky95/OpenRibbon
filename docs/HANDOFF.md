# Agent Handoff

> Living snapshot for incoming AI agents (Antigravity, Codex, Claude Code, etc.).
> Overwrite sections below on each handoff so the next agent can resume immediately.

- **Last Updated**: 2026-12-26
- **Last Agent / Session**: Codex — Grid swaps release

## Current Status
Grid swaps are being released as v0.1.7. All 18 tests passed and the workspace release build succeeded before version bump.

## What Was Just Completed
- Chain uses measured minimum widths. If DWM refuses to cloak a window, move it beyond the virtual desktop and restore it on release.
- User confirmed the overlap fix. Startup now includes minimized windows and preserves foreground focus. Hooks track restore and uncloak events.
- User confirmed grid overflow, Control Panel and Settings. Normal launches skip elevated Task Manager. The tray offers an administrator restart. Closing the last column now clamps scroll to the remaining width.
- Commit `a75e551` is tagged `v0.1.6`. All 15 workspace tests passed locally. GitHub CI and release workflow succeeded.

## Active Blockers / Open Questions
- **PATH note when building**: System `C:\MinGW\bin` contains a 32-bit `dlltool.exe`; when running `cargo` from a shell, ensure `LLVM-MinGW` bin precedes or replaces `C:\MinGW\bin` in `PATH`.

## Exact Next Steps
1. Verify the v0.1.7 GitHub release assets after the tag workflow completes.
2. Check pause and quit after scrolling a window fully out of view.

## Key Files to Read First
- `AGENTS.md`
- `Cargo.toml`
- `docs/TASKS.md`
- `docs/DECISIONS.md`
