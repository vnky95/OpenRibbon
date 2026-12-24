# Product Requirements Document (PRD)

## Overview
**OpenRibbon** is a free, open-source (MIT) scrolling window manager for Windows 10/11, inspired by and feature-equivalent to Ribbon (`meetribbon.app`). Instead of shrinking windows into a cramped grid as more apps open, OpenRibbon places windows in columns along an endless horizontal strip per monitor.

## Problem & Goals
- **Problem**: Traditional tiling window managers shrink windows until they become unreadable when many apps are open, while existing scrolling window managers like Ribbon are macOS-only and paid ($17).
- **Goals**:
  - Deliver full Ribbon v1 feature parity natively on Windows 10/11.
  - Keep everything open-source (MIT), local, privacy-respecting (no telemetry/licensing), and lightweight in Rust.
  - Handle Windows-specific quirks cleanly (invisible DWM borders, multi-monitor off-screen bleeding, elevated windows, virtual desktops).

## Target Users
- Windows developers, power users, and ultrawide/laptop users who want PaperWM/Niri/Ribbon-style scrolling strips with optional grid presets.

## Core Requirements
- [ ] **Horizontal Scrolling Strip**: Auto-insert new windows beside the focused column; closing a window closes the gap.
- [ ] **Persistent Widths**: `1/4`, `1/3`, `1/2`, `2/3`, `3/4`, `Full` column widths that survive new window opens, plus `Cycle width` and `Full width`.
- [ ] **Spring Physics**: Smooth damped harmonic oscillator (`SpringAxis`) for panning and resizing.
- [ ] **Stacks & Floating**: Stack/unstack windows within a column (vertical split or tabs), and toggle floating for any window.
- [ ] **8 Preset Grid Layouts**: `Chain` (strip), `2`, `3`, `2+1`, `1+2`, `4`, `5`, `6` selectable from tray menu or `Win+Alt` hotkeys.
- [ ] **Multi-Monitor**: Independent strip per display, `DWMWA_CLOAK` anti-bleed for off-screen windows, and shortcut to move windows between displays.
- [ ] **Input**: Rebindable `Ctrl+Alt` strip chords, `Win+Alt` layout chords, and `Alt + Mouse/Trackpad Scroll` panning.
- [ ] **Config, UI, CLI & URL Scheme**: `%APPDATA%\OpenRibbon\config.toml` with `[[rules]]`, system tray menu, `egui` settings UI, `openribbon` CLI, and `openribbon://` / `ribbon://` URL scheme.

## Non-Goals (Out of Scope)
- macOS or Linux support (Windows 10/11 only).
- Paid licensing, telemetry, or account systems.
- Kernel drivers or undocumented DWM injection.

## Success Metrics / Acceptance Criteria
- All `openribbon-core` unit tests pass (`cargo test --workspace`).
- Release binaries (`openribbon-app.exe`, `openribbon-cli.exe`) build cleanly.
- Opening, focusing, resizing, stacking, floating, switching all 8 grid layouts, `Alt + Scroll` panning, and multi-monitor cloaking work smoothly on Windows 10/11 without off-screen window bleeding.
