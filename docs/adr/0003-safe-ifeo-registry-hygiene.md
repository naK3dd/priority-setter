# ADR-0003: Surgical IFEO Registry Hygiene

- **Status**: Accepted
- **Date**: 2026-12-10

## Context

The original reference script (`High Priority.bat`) removes CPU priority settings via:
```bat
reg delete "HKLM\SOFTWARE\Microsoft\Windows NT\CurrentVersion\Image File Execution Options\%exeName%" /f
```
This recursively deletes the entire `<exeName>` IFEO subkey.

## Decision

Implement **3-step surgical deletion** in `WindowsRegistryStore::remove_priority`:
1. Delete only the `CpuPriorityClass` value inside `PerfOptions`.
2. Delete `PerfOptions` **only if** `RegQueryInfoKeyW` confirms `subkeys == 0 && values == 0`.
3. Delete `<exeName>` **only if** `RegQueryInfoKeyW` confirms `subkeys == 0 && values == 0`.

## Rationale

Windows Defender Exploit Guard (`MitigationOptions`), debuggers (`Debugger`), and performance tools (`IoPriority`, `PagePriority`) share the same IFEO `<exeName>` key. Recursive deletion silently breaks OS security mitigations and third-party diagnostics.

## Consequences

- **Positive**: Zero collateral damage to Windows security mitigations or sibling `PerfOptions` values; leaves no orphaned empty keys when Priority Setter was the sole writer.
- **Tradeoff**: Slightly more Win32 registry calls on deletion (3 key opens + 2 `RegQueryInfoKeyW` checks), negligible at <1 ms.
