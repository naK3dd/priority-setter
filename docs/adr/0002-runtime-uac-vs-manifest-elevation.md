# ADR-0002: Runtime UAC Elevation with Read-Only Fallback

- **Status**: Accepted
- **Date**: 2026-12-10

## Context

Writing to `HKLM\SOFTWARE\Microsoft\Windows NT\CurrentVersion\Image File Execution Options` requires an elevated Administrator token. Windows offers two elevation mechanisms:
1. Embedding `<requestedExecutionLevel level="requireAdministrator" />` in the PE application manifest.
2. Checking `TokenElevation` at runtime and relaunching via `ShellExecuteW("runas")`.

## Decision

Use **runtime automatic elevation at launch** via `ShellExecuteW(None, "runas", current_exe, "--no-elevate", ...)` in `priority-app/src/main.rs`, with graceful fallback to a **Read-Only** UI mode if UAC is cancelled or unavailable.

## Rationale

- **Developer Workflow**: `requireAdministrator` in the PE manifest causes `cargo run` from a standard-user terminal to fail immediately with `os error 740 (ERROR_ELEVATION_REQUIRED)`. Runtime elevation works seamlessly from both Explorer and `cargo run`.
- **Graceful Degradation**: If a user clicks "No" on UAC—or simply wants to inspect existing IFEO rules and running processes without granting admin rights—the app still opens in Read-Only mode with a one-click **Elevate** button.
- **Loop Safety**: Passing `--no-elevate` to the relaunched process guarantees the app can never enter an infinite UAC prompt loop.

## Consequences

- **Positive**: Smooth UX for both power users and developers; safe fallback in restricted environments.
- **Tradeoff**: Explorer does not automatically display the UAC shield overlay badge on the `.exe` icon (unlike a `requireAdministrator` manifest). If enterprise policy ever mandates hard-blocking standard-user launch, a manifest can be added to `build.rs` in one line.
