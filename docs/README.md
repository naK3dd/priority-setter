# Priority Setter — Engineering Documentation

Welcome to the engineering documentation for **Priority Setter**, a production-grade Windows CPU Priority Manager built in Rust with **Zed's GPUI** (`gpui 0.2.2`) and native Win32 APIs.

## Document Map

| Document | Audience | Contents |
| :--- | :--- | :--- |
| [architecture.md](architecture.md) | All Engineers | Workspace topology, Hexagonal (Ports & Adapters) boundaries, dependency DAG, state & async execution model, and extension points. |
| [windows-internals.md](windows-internals.md) | Systems / Win32 Engineers | IFEO `PerfOptions\CpuPriorityClass` DWORD semantics, safe registry cleanup state machine, RAII handle guards, Toolhelp32 enumeration, UAC elevation, `GetOpenFileNameW`, and PE `.ico`/`VERSIONINFO` embedding. |
| [gpui-patterns.md](gpui-patterns.md) | UI / GPUI Engineers | GPUI `0.2.2` design patterns, `Global` theming, `Entity<T>` + `EventEmitter` lifecycle, custom `TextInput`, `track_focus` vs `WM_NCLBUTTONDOWN` dragging invariant, and async background tasks. |
| [roadmap.md](roadmap.md) | Tech Leads / Maintainers | Deferred capabilities, enterprise security/distribution hardening (Authenticode, MSIX/winget, privilege broker), PerfOptions expansion, and testing strategy. |

## Architecture Decision Records (ADRs)

| ADR | Decision | Status |
| :--- | :--- | :--- |
| [ADR-0001](adr/0001-gpui-and-hexagonal-workspace.md) | Adopt GPUI `0.2.2` with a 4-crate Hexagonal workspace (`priority-*`) | Accepted |
| [ADR-0002](adr/0002-runtime-uac-vs-manifest-elevation.md) | Automatic runtime UAC elevation (`ShellExecuteW("runas")`) with read-only fallback over `requireAdministrator` manifest | Accepted |
| [ADR-0003](adr/0003-safe-ifeo-registry-hygiene.md) | Surgical `CpuPriorityClass` value removal and empty-subkey pruning instead of recursive IFEO key deletion | Accepted |

## Engineering Standards

- **Zero-Warning Policy**: All workspace crates inherit `[workspace.lints]` (`unsafe_op_in_unsafe_fn = "warn"`, `clippy::all = "warn"`).
- **Strict Boundary Isolation**: `priority-core` must never depend on `gpui` or `windows`; `priority-ui` must never depend on `windows` or `priority-win32`.
- **RAII for OS Resources**: Every Win32 `HKEY` and `HANDLE` is wrapped in a `Drop` guard (`OwnedRegKey`, `OwnedHandle`, `SnapshotGuard`)—no raw handle leaks on early error returns.
- **No Blocking UI Thread**: Any modal OS call (such as `GetOpenFileNameW`) or timer runs on GPUI's `background_executor()`.
