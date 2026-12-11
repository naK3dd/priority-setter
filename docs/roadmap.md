# Deferred Capabilities & Enterprise Hardening Roadmap

This document tracks intentionally deferred features and production-readiness milestones so the codebase can scale cleanly from a focused desktop utility to an enterprise-distributed Windows application.

## 1. Windows Performance Expansion (`PerfOptions` & Runtime Controls)

| Capability | Technical Approach | Status |
| :--- | :--- | :--- |
| **I/O Priority (`IoPriority`)** | Write `REG_DWORD` `IoPriority` (`0`=Very Low, `1`=Low, `2`=Normal, `3`=High) under `IFEO\<exe>\PerfOptions`. | Deferred |
| **Page Priority (`PagePriority`)** | Write `REG_DWORD` `PagePriority` (`1`–`5`) under `IFEO\<exe>\PerfOptions`. | Deferred |
| **Live Process Priority Override** | Call `OpenProcess(PROCESS_SET_INFORMATION)` + `SetPriorityClass` so running processes update immediately without requiring a restart (in addition to persisting IFEO). | Deferred |
| **CPU Affinity & Hybrid P-Core / E-Core Pinning** | Inspect `GetSystemCpuSetInformation` for Intel/AMD hybrid topologies and apply `SetProcessAffinityMask` / `SetProcessDefaultCpuSets`. | Deferred |
| **Live Process Polling** | Optional background timer or ETW/WMI process-start subscription to refresh the **Processes** tab automatically without manual `Ctrl+R`. | Deferred |

## 2. User Configuration & Profiles

| Capability | Technical Approach | Status |
| :--- | :--- | :--- |
| **Custom User Presets & Profiles** | Persist user-defined game/launcher pairs and workspace preferences (theme, window bounds) to `%APPDATA%\PrioritySetter\config.json` via `serde`. | Deferred |
| **Import / Export (JSON & `.reg`)** | Export active IFEO rules to a portable `.json` profile or standard Windows `.reg` backup file before bulk changes. | Deferred |
| **Undo / Backup Snapshot** | Snapshot prior `CpuPriorityClass` values before applying presets or removals to support one-click revert. | Deferred |
| **System Theme Sync** | Read `HKCU\Software\Microsoft\Windows\CurrentVersion\Themes\Personalize\AppsUseLightTheme` (and respond to `WM_SETTINGCHANGE`) to default to the user's Windows theme. | Deferred |

## 3. UI & Accessibility Polish

| Capability | Technical Approach | Status |
| :--- | :--- | :--- |
| **Full IME & Text Selection in `TextInput`** | Upgrade `priority-ui::TextInput` to implement `gpui::EntityInputHandler` with mouse drag-selection, `Shift+Left/Right`, `Ctrl+A` highlight, and CJK IME composition. | Deferred |
| **Confirmation Dialog for Destructive Bulk Actions** | Add a reusable GPUI modal overlay component for "Clear All Rules" or bulk profile imports. | Deferred |
| **Window Maximize/Restore Button** | Add a native-feel `□` toggle button between Minimize (`─`) and Close (`✕`) alongside existing double-click-titlebar maximize. | Deferred |
| **Windows High-Contrast & UI Automation** | Expose semantic accessibility metadata and respect Windows High Contrast themes. | Deferred |

## 4. Enterprise Security, Testing & Distribution

| Capability | Technical Approach | Status |
| :--- | :--- | :--- |
| **Authenticode Code Signing** | Sign `priority-setter.exe` with an EV / Trusted Signing certificate (Azure Trusted Signing) so Windows SmartScreen and UAC display a verified publisher instead of "Unknown Publisher". | Deferred |
| **Privilege-Separated Broker Service** | Optional signed Windows Service communicating over an ACL-restricted Named Pipe so standard-user UI sessions can apply approved policies without UAC prompts on every launch. | Deferred |
| **Packaging & Auto-Updates** | Ship via MSIX / WiX MSI installer and publish a `winget` manifest (`PrioritySetter.PrioritySetter`) with SHA-256 verification. | Deferred |
| **CI/CD & Headless GPUI Tests** | Add GitHub Actions (`windows-latest`) running `cargo fmt --check`, `cargo clippy --workspace -- -D warnings`, `cargo test --workspace`, and `#[gpui::test]` UI regression tests against `InMemoryPriorityStore`. | Deferred |
| **Structured File Logging & Crash Dumps** | Wire `tracing-appender` rotating log files under `%LOCALAPPDATA%\PrioritySetter\logs\` and minidump capture for field diagnostics in release (`windows_subsystem = "windows"`) builds. | Deferred |
