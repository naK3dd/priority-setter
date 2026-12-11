# System Architecture

Priority Setter is structured as a **4-crate Rust workspace** following **Hexagonal Architecture (Ports & Adapters)** so that domain logic, Windows OS integration, GPUI design primitives, and application orchestration evolve independently and remain cleanly testable.

## Dependency Graph

```mermaid
flowchart TD
    app["priority-app (bin: priority-setter.exe)"]
    ui["priority-ui (GPUI Design System)"]
    win32["priority-win32 (Win32 Adapters)"]
    core["priority-core (Domain Model & Ports)"]

    app --> ui
    app --> win32
    app --> core
    ui --> core
    win32 --> core
```

### Architectural Invariants

1. **`priority-core` is 100% platform-agnostic and UI-agnostic.**
   - Zero dependency on `gpui` or `windows`.
   - Defines value objects (`CpuPriorityClass`, `ExecutableName`), domain records (`PriorityRule`, `RunningProcess`, `PresetEntry`, `PrivilegeStatus`), structured errors (`CoreError`), and trait ports (`PriorityStore`, `ProcessInspector`, `PrivilegeController`, `FilePicker`).
   - Ships `InMemoryPriorityStore` so business logic and future UI headless tests can execute deterministically without touching `HKLM`.

2. **`priority-win32` encapsulates all `unsafe` Win32 FFI.**
   - Implements the four `priority-core` ports against Windows APIs (`windows` 0.61).
   - Enforces `unsafe_op_in_unsafe_fn = "warn"` and wraps every OS handle in an RAII `Drop` guard.
   - Translates Win32 error codes (`ERROR_ACCESS_DENIED`, `ERROR_FILE_NOT_FOUND`, etc.) into strongly typed `CoreError` variants.

3. **`priority-ui` is a pure GPUI component & token library.**
   - Holds `Theme` (implementing `gpui::Global`), `CatppuccinFlavor` (`Latte`, `Frappe`, `Macchiato`, `Mocha`), `TextInput` (stateful GPUI entity), `color_palette_wheel_icon`, and stateless UI builders (`button`, `badge`, `priority_badge`, `card`, `toast_banner`).
   - Depends only on `gpui` and `priority-core` (for `CpuPriorityClass` semantic color mapping).

4. **`priority-app` is the thin composition root.**
   - Constructs concrete `priority-win32` adapters, injects them via `AppServices` (`Arc<dyn Trait>`), handles launch-time UAC elevation, registers GPUI `Theme` global + `KeyBinding`s, opens the compact `590 × 500` GPUI window, and renders `PrioritySetterWorkspace`.

## Data Flow & Concurrency Model

```mermaid
sequenceDiagram
    participant User
    participant GPUI as GPUI Main Thread (PrioritySetterWorkspace)
    participant BG as GPUI Background Executor
    participant Win32 as priority-win32 (Win32 APIs)

    User->>GPUI: Click "Browse..." or press Ctrl+O
    GPUI->>BG: spawn(picker.pick_executable())
    BG->>Win32: GetOpenFileNameW (OFN_NOCHANGEDIR)
    Win32-->>BG: Ok(Some(ExecutableName))
    BG-->>GPUI: this.update_in(cx, ...)
    GPUI->>GPUI: exe_input.set_text() + focus() + show_toast()
```

- **Main Thread (UI)**: Owns GPUI `Entity<PrioritySetterWorkspace>`, child `Entity<TextInput>` instances, and `Global` `Theme`. Synchronous registry/process calls are fast (<5 ms on local `HKLM` IFEO) and refresh `rules`, `rule_lookup` (`HashMap<String, CpuPriorityClass>` for $O(1)$ badge lookups in the Processes tab), and `processes`.
- **Background Executor**: Runs modal Win32 dialogs (`GetOpenFileNameW`) and toast auto-dismiss timers (`cx.background_executor().timer(Duration::from_secs(4))`), marshaling results back to the UI entity via `WeakEntity::update` / `update_in`.

## Extensibility Guide

The workspace is designed to absorb future Windows performance features without restructuring:

- **Additional `PerfOptions` keys** (`IoPriority`, `PagePriority`, `CpuAffinity`): Extend `PriorityRule` in `priority-core/src/model.rs` and `WindowsRegistryStore` in `priority-win32/src/registry.rs` while preserving the same safe empty-subkey pruning invariant.
- **Persistent User Profiles (JSON/TOML)**: Add a `ProfileRepository` port in `priority-core` backed by `%APPDATA%\PrioritySetter\profiles.json` (`serde` is already wired into `priority-core`).
- **Privilege-Separated Broker Service**: Swap `WindowsRegistryStore` in `AppServices` for an IPC client (`NamedPipePriorityStore`) talking to a signed Windows Service—zero changes required in `priority-ui` or `priority-app` views.
