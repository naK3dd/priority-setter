# ADR-0001: GPUI `0.2.2` and 4-Crate Hexagonal Workspace

- **Status**: Accepted
- **Date**: 2026-12-10

## Context

Priority Setter replaces a legacy Windows `.bat` script (`High Priority.bat`) with a modern, compact, GPU-accelerated Windows desktop client in Rust. The architecture must support:
- Fast, crisp custom UI without WebView2 elevated-mode friction.
- Safe isolation of `unsafe` Win32 FFI from domain validation and UI rendering.
- Clean extensibility for future modules (I/O priority, affinity, profiles, IPC broker).

## Decision

1. Use **Zed's GPUI (`gpui = "0.2.2"`)** as the UI framework, avoiding WebView2's elevated `WEBVIEW2_USER_DATA_FOLDER` complexities and WinUI 3's Windows App SDK runtime deployment overhead.
2. Partition the repository into four crates under `crates/`:
   - `priority-core`: Zero-FFI, zero-UI domain model, validation, presets, and trait ports.
   - `priority-win32`: All Win32 registry, Toolhelp32, UAC, and file-dialog adapters.
   - `priority-ui`: Reusable GPUI `Global` theme, `TextInput` entity, and stateless widgets.
   - `priority-app`: Composition root binary (`priority-setter.exe`), GPUI actions, and Win32 PE resource `build.rs`.

## Consequences

- **Positive**: `priority-core` compiles and unit-tests in milliseconds with `InMemoryPriorityStore`; `unsafe` is strictly quarantined to `priority-win32`; swapping storage/elevation backends requires zero UI changes.
- **Tradeoff**: GPUI is custom-rendered rather than native Win32 HWNDs, requiring explicit implementation of widgets like `TextInput` and adherence to GPUI's Windows non-client hit-testing rules.
