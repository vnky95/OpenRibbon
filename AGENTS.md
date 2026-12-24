# Agent Instructions

## Project Rules
- Language & stack: Rust workspace (`windows-rs`, `tray-icon`, `egui`, `serde`, `toml`, `clap`).
- License: MIT License.
- Follow standard Rust idioms (`cargo fmt`, `cargo clippy`) and keep platform-independent strip/layout/spring logic in `openribbon-core` isolated from Win32 APIs in `openribbon-win32`.
- Verify changes with `cargo test --workspace` and `cargo build --release --workspace` before claiming completion.

## Project Memory & Handoff

This repository uses structured project memory in `docs/`:

- **`docs/HANDOFF.md`**: Read this first when starting a session to see current status, blockers, and exact next steps.
- **`docs/TASKS.md`**: Cross-session task checklist (`In Progress`, `Pending`, `Completed`).
- **`docs/DECISIONS.md`**: Architecture Decision Records (`ADR-NNN`) explaining why choices were made, their tradeoffs, and when to revisit them.
- **`docs/PLANS.md`**: Active, queued, and completed execution plans.
- **`docs/UPDATES.md`**: Reverse-chronological log of files edited and brief descriptions of changes.
- **`docs/PROJECT.md`**: End-to-end technical architecture, stack, setup, and commands.
- **`docs/PRD.md`**: Product requirements, scope, and acceptance criteria.

### Mandatory Session Discipline
1. **On entry**: Read `docs/HANDOFF.md`, `docs/TASKS.md`, `docs/PLANS.md`, and the top of `docs/UPDATES.md` before making changes. Check `docs/DECISIONS.md` before altering existing architectural or design choices.
2. **After meaningful edits or before ending a session**:
   - Prepend an entry to `docs/UPDATES.md` listing edited files and a brief description of what changed.
   - Update `docs/TASKS.md` to reflect completed, in-progress, and pending tasks.
   - Record any non-obvious engineering trade-off or choice in `docs/DECISIONS.md`.
   - Refresh `docs/HANDOFF.md` so the next agent can resume immediately from where you left off.
   - Update `docs/PLANS.md` and `docs/PROJECT.md` if plans or architecture changed.
