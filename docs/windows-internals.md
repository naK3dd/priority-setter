# Windows Internals & Win32 Implementation

This document details every Windows OS interface implemented in `crates/priority-win32` and `crates/priority-app/build.rs`.

## 1. IFEO `CpuPriorityClass` Registry Mechanics

Windows' kernel process creation path inspects the following machine-wide registry path whenever a process image is launched:

```text
HKEY_LOCAL_MACHINE\SOFTWARE\Microsoft\Windows NT\CurrentVersion\Image File Execution Options\<ImageName.exe>\PerfOptions
    CpuPriorityClass : REG_DWORD
```

### DWORD-to-Scheduler Mapping

| Priority Setter Label | `CpuPriorityClass` Variant | `REG_DWORD` | Win32 Priority Class | User-Selectable |
| :--- | :--- | :---: | :--- | :---: |
| **High** | `High` | `3` | `HIGH_PRIORITY_CLASS` | Yes |
| **Above Normal** | `AboveNormal` | `6` | `ABOVE_NORMAL_PRIORITY_CLASS` | Yes |
| **Normal** | `Normal` | `2` | `NORMAL_PRIORITY_CLASS` | Yes |
| **Below Normal** | `BelowNormal` | `5` | `BELOW_NORMAL_PRIORITY_CLASS` | Yes |
| **Low** | `Low` | `1` | `IDLE_PRIORITY_CLASS` | Yes |
| **Realtime** | `Realtime` | `4` | `REALTIME_PRIORITY_CLASS` | Read-only (safety) |

> **Why Realtime (`4`) is excluded from write controls**: A process running at `REALTIME_PRIORITY_CLASS` preempts Windows input drivers, mouse/keyboard threads, and disk cache flushes, which can hard-lock the desktop under heavy game/CPU load. If an external tool has set `DWORD 4`, Priority Setter detects and displays it accurately with a danger badge without encouraging users to select it.

### Safe Registry Deletion State Machine

Legacy batch scripts (`reg delete "<IFEO>\<exe>" /f`) recursively destroy the entire `<exe>` subkey, which can accidentally wipe Windows Defender Exploit Guard mitigations (`MitigationOptions`), `UseFilter`, `Debugger`, or Global Flags (`GlobalFlag`).

`WindowsRegistryStore::remove_priority` executes a 3-step surgical cleanup:

1. Open `<IFEO>\<exe>\PerfOptions` (`KEY_READ | KEY_WRITE`) and call `RegDeleteValueW("CpuPriorityClass")`.
2. Re-open `<IFEO>\<exe>\PerfOptions` (`KEY_READ`) and query `RegQueryInfoKeyW`. **Only if `subkeys == 0 && values == 0`**, call `RegDeleteKeyW` on `PerfOptions`.
3. Re-open `<IFEO>\<exe>` (`KEY_READ`) and query `RegQueryInfoKeyW`. **Only if `subkeys == 0 && values == 0`**, call `RegDeleteKeyW` on `<exe>`.

### Handle Safety (RAII)

All Win32 handles use stack-scoped `Drop` wrappers:
- `OwnedRegKey(HKEY)` → `RegCloseKey`
- `OwnedHandle(HANDLE)` → `CloseHandle`
- `SnapshotGuard(HANDLE)` → `CloseHandle`

## 2. Live Process Enumeration (`Toolhelp32`)

`WindowsProcessInspector::list_running_processes` uses `CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0)` with `Process32FirstW` / `Process32NextW`:

- Filters out non-`.exe` kernel pseudo-entries (`[System Process]`, `System`, `Registry`, `Memory Compression`).
- Deduplicates multi-process apps (e.g., browsers, Electron apps, game launchers) case-insensitively into a `BTreeMap<String, (String, usize, u32)>`, tracking `instance_count` and lowest `primary_pid`.
- Returns entries sorted alphabetically for predictable scanning and instant substring filtering.

## 3. UAC Token Elevation & Relaunch Flow

1. **Detection (`WindowsPrivilegeController::status`)**:
   - Calls `OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY)` and `GetTokenInformation(token, TokenElevation, ...)`.
   - Returns `PrivilegeStatus::Elevated` iff `TOKEN_ELEVATION.TokenIsElevated != 0`.
2. **Launch-Time Auto-Elevation (`main.rs`)**:
   - If `StandardUser` and `--no-elevate` is not in `std::env::args()`, calls `ShellExecuteW(None, "runas", current_exe, "--no-elevate", None, SW_SHOWNORMAL)`.
   - On success (`HINSTANCE > 32`), the unprivileged process exits immediately so only the elevated window appears.
   - Passing `--no-elevate` guarantees termination (no infinite relaunch loop) if elevation succeeds without elevating in constrained environments.
   - If the user declines UAC (`ERROR_CANCELLED`) or the host blocks elevation (e.g., sandbox), the app opens cleanly in **Read-Only** mode with an inline elevation banner and manual **Elevate** button.

## 4. Native File Picker (`GetOpenFileNameW`)

`WindowsFilePicker::pick_executable` invokes `GetOpenFileNameW` on GPUI's background executor with:
- Double-null-terminated UTF-16 filter: `"Executable Files (*.exe)\0*.exe\0All Files (*.*)\0*.*\0\0"`.
- Flags: `OFN_EXPLORER | OFN_FILEMUSTEXIST | OFN_PATHMUSTEXIST | OFN_NOCHANGEDIR`.
- `OFN_NOCHANGEDIR` is mandatory so browsing directories never mutates the process current working directory.
- Returned paths are passed through `ExecutableName::parse`, which extracts the basename and validates against Windows forbidden filename characters (`< > : " / \ | ? *` and control chars).

## 5. PE Resource Embedding (`build.rs`)

At compile time on Windows, `crates/priority-app/build.rs`:
1. Reads `assets/icons/app.webp` (tracked via `cargo:rerun-if-changed`).
2. Decodes WebP to RGBA8, letterboxes to a square canvas if non-square, and Lanczos3-resizes into **7 PNG-encoded ICO layers** (`16`, `24`, `32`, `48`, `64`, `128`, `256` px).
3. Embeds the `.ico` as **Win32 resource ID `1`** (`1 ICON "priority-setter.ico"`) alongside a `VERSIONINFO` block (`ProductName = "Priority Setter"`, `FileDescription = "Windows CPU Priority Manager"`, `OriginalFilename = "priority-setter.exe"`).
4. GPUI's Windows backend (`gpui-0.2.2/src/platform/windows/platform.rs`) automatically calls `LoadImageW(module, PCWSTR(1 as _), IMAGE_ICON, 0, 0, LR_DEFAULTSIZE | LR_SHARED)` and binds it to `WNDCLASSW::hIcon`, ensuring consistent icons across Explorer, Taskbar, Alt-Tab, Task Manager, and UAC prompts.
