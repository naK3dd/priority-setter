use priority_core::{CoreError, CoreResult, ExecutableName, ProcessInspector, RunningProcess};
use std::collections::BTreeMap;
use windows::Win32::Foundation::{CloseHandle, HANDLE};
use windows::Win32::System::Diagnostics::ToolHelp::{
    CreateToolhelp32Snapshot, PROCESSENTRY32W, Process32FirstW, Process32NextW, TH32CS_SNAPPROCESS,
};

struct SnapshotGuard(HANDLE);

impl Drop for SnapshotGuard {
    fn drop(&mut self) {
        if !self.0.is_invalid() {
            unsafe {
                let _ = CloseHandle(self.0);
            }
        }
    }
}

#[derive(Debug, Default)]
pub struct WindowsProcessInspector;

impl WindowsProcessInspector {
    pub fn new() -> Self {
        Self
    }
}

impl ProcessInspector for WindowsProcessInspector {
    fn list_running_processes(&self) -> CoreResult<Vec<RunningProcess>> {
        let snapshot = unsafe { CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0) }
            .map_err(|e| CoreError::ProcessInspection(e.to_string()))?;
        let _guard = SnapshotGuard(snapshot);

        let mut entry = PROCESSENTRY32W {
            dwSize: std::mem::size_of::<PROCESSENTRY32W>() as u32,
            ..Default::default()
        };

        // Group case-insensitively by lowercase exe name -> (display_name, count, min_pid)
        let mut grouped: BTreeMap<String, (String, usize, u32)> = BTreeMap::new();

        let mut has_entry = unsafe { Process32FirstW(snapshot, &mut entry).is_ok() };
        while has_entry {
            let len = entry
                .szExeFile
                .iter()
                .position(|&c| c == 0)
                .unwrap_or(entry.szExeFile.len());
            let name = String::from_utf16_lossy(&entry.szExeFile[..len]);

            if name.to_ascii_lowercase().ends_with(".exe") {
                let key = name.to_ascii_lowercase();
                let pid = entry.th32ProcessID;
                grouped
                    .entry(key)
                    .and_modify(|(_, count, min_pid)| {
                        *count += 1;
                        if pid < *min_pid {
                            *min_pid = pid;
                        }
                    })
                    .or_insert((name, 1, pid));
            }

            has_entry = unsafe { Process32NextW(snapshot, &mut entry).is_ok() };
        }

        let processes = grouped
            .into_values()
            .map(|(name, instance_count, primary_pid)| RunningProcess {
                executable: ExecutableName::from_registry_key(name),
                instance_count,
                primary_pid,
            })
            .collect();

        Ok(processes)
    }
}
