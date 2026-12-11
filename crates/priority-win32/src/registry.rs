use priority_core::{
    CoreError, CoreResult, CpuPriorityClass, ExecutableName, PriorityRule, PriorityStore,
};
use tracing::{debug, info};
use windows::Win32::Foundation::{
    ERROR_ACCESS_DENIED, ERROR_FILE_NOT_FOUND, ERROR_NO_MORE_ITEMS, ERROR_SUCCESS, WIN32_ERROR,
};
use windows::Win32::System::Registry::{
    HKEY, HKEY_LOCAL_MACHINE, KEY_READ, KEY_SET_VALUE, KEY_WRITE, REG_DWORD, REG_OPTION_NON_VOLATILE,
    REG_VALUE_TYPE, RegCloseKey, RegCreateKeyExW, RegDeleteKeyW, RegDeleteValueW, RegEnumKeyExW,
    RegOpenKeyExW, RegQueryInfoKeyW, RegQueryValueExW, RegSetValueExW,
};
use windows::core::PCWSTR;

const IFEO_BASE_PATH: &str =
    r"SOFTWARE\Microsoft\Windows NT\CurrentVersion\Image File Execution Options";
const PERF_OPTIONS_SUBKEY: &str = "PerfOptions";
const CPU_PRIORITY_VALUE: &str = "CpuPriorityClass";

/// RAII wrapper ensuring Win32 `HKEY` handles are always closed.
struct OwnedRegKey(HKEY);

impl Drop for OwnedRegKey {
    fn drop(&mut self) {
        if !self.0.is_invalid() {
            unsafe {
                let _ = RegCloseKey(self.0);
            }
        }
    }
}

#[derive(Debug, Default)]
pub struct WindowsRegistryStore;

impl WindowsRegistryStore {
    pub fn new() -> Self {
        Self
    }

    fn open_key(root: HKEY, subkey: &str, access: windows::Win32::System::Registry::REG_SAM_FLAGS) -> Result<OwnedRegKey, WIN32_ERROR> {
        let wide = to_wide(subkey);
        let mut hkey = HKEY::default();
        let err = unsafe { RegOpenKeyExW(root, PCWSTR(wide.as_ptr()), Some(0), access, &mut hkey) };
        if err == ERROR_SUCCESS {
            Ok(OwnedRegKey(hkey))
        } else {
            Err(err)
        }
    }

    fn create_key(root: HKEY, subkey: &str, access: windows::Win32::System::Registry::REG_SAM_FLAGS) -> Result<OwnedRegKey, WIN32_ERROR> {
        let wide = to_wide(subkey);
        let mut hkey = HKEY::default();
        let err = unsafe {
            RegCreateKeyExW(
                root,
                PCWSTR(wide.as_ptr()),
                Some(0),
                PCWSTR::null(),
                REG_OPTION_NON_VOLATILE,
                access,
                None,
                &mut hkey,
                None,
            )
        };
        if err == ERROR_SUCCESS {
            Ok(OwnedRegKey(hkey))
        } else {
            Err(err)
        }
    }

    fn read_dword(key: HKEY, value_name: &str) -> Result<u32, WIN32_ERROR> {
        let wide = to_wide(value_name);
        let mut value_type = REG_VALUE_TYPE::default();
        let mut data = 0u32;
        let mut data_len = std::mem::size_of::<u32>() as u32;

        let err = unsafe {
            RegQueryValueExW(
                key,
                PCWSTR(wide.as_ptr()),
                None,
                Some(&mut value_type),
                Some((&mut data as *mut u32).cast()),
                Some(&mut data_len),
            )
        };

        if err == ERROR_SUCCESS && value_type == REG_DWORD {
            Ok(data)
        } else if err == ERROR_SUCCESS {
            Err(ERROR_FILE_NOT_FOUND)
        } else {
            Err(err)
        }
    }

    fn is_key_empty(key: HKEY) -> bool {
        let mut subkeys = 0u32;
        let mut values = 0u32;
        let err = unsafe {
            RegQueryInfoKeyW(
                key,
                None,
                None,
                None,
                Some(&mut subkeys),
                None,
                None,
                Some(&mut values),
                None,
                None,
                None,
                None,
            )
        };
        err == ERROR_SUCCESS && subkeys == 0 && values == 0
    }
}

impl PriorityStore for WindowsRegistryStore {
    fn list_rules(&self) -> CoreResult<Vec<PriorityRule>> {
        let base_key = Self::open_key(HKEY_LOCAL_MACHINE, IFEO_BASE_PATH, KEY_READ)
            .map_err(map_win32_err)?;

        let mut rules = Vec::new();
        let mut index = 0u32;
        let mut name_buf = vec![0u16; 260];

        loop {
            let mut name_len = name_buf.len() as u32;
            let err = unsafe {
                RegEnumKeyExW(
                    base_key.0,
                    index,
                    Some(windows::core::PWSTR(name_buf.as_mut_ptr())),
                    &mut name_len,
                    None,
                    None,
                    None,
                    None,
                )
            };

            if err == ERROR_NO_MORE_ITEMS {
                break;
            }
            if err != ERROR_SUCCESS {
                index += 1;
                continue;
            }

            let subkey_name = String::from_utf16_lossy(&name_buf[..name_len as usize]);
            let perf_path = format!(r"{subkey_name}\{PERF_OPTIONS_SUBKEY}");

            if let Ok(perf_key) = Self::open_key(base_key.0, &perf_path, KEY_READ) {
                if let Ok(dword) = Self::read_dword(perf_key.0, CPU_PRIORITY_VALUE) {
                    if let Some(priority) = CpuPriorityClass::from_dword(dword) {
                        rules.push(PriorityRule {
                            executable: ExecutableName::from_registry_key(subkey_name),
                            priority,
                        });
                    }
                }
            }

            index += 1;
        }

        rules.sort_by(|a, b| {
            a.executable
                .as_str()
                .to_ascii_lowercase()
                .cmp(&b.executable.as_str().to_ascii_lowercase())
        });

        debug!(count = rules.len(), "Enumerated IFEO priority rules");
        Ok(rules)
    }

    fn set_priority(&self, exe: &ExecutableName, priority: CpuPriorityClass) -> CoreResult<()> {
        let full_path = format!(r"{IFEO_BASE_PATH}\{}\{}", exe.as_str(), PERF_OPTIONS_SUBKEY);
        let perf_key =
            Self::create_key(HKEY_LOCAL_MACHINE, &full_path, KEY_SET_VALUE).map_err(map_win32_err)?;

        let value_name = to_wide(CPU_PRIORITY_VALUE);
        let dword = priority.to_dword();
        let bytes = dword.to_le_bytes();

        let err = unsafe {
            RegSetValueExW(
                perf_key.0,
                PCWSTR(value_name.as_ptr()),
                Some(0),
                REG_DWORD,
                Some(&bytes),
            )
        };

        if err != ERROR_SUCCESS {
            return Err(map_win32_err(err));
        }

        info!(exe = %exe, priority = %priority, dword, "Applied IFEO CPU priority");
        Ok(())
    }

    fn remove_priority(&self, exe: &ExecutableName) -> CoreResult<()> {
        let exe_path = format!(r"{IFEO_BASE_PATH}\{}", exe.as_str());
        let perf_path = format!(r"{exe_path}\{PERF_OPTIONS_SUBKEY}");

        // 1. Delete `CpuPriorityClass` value inside `PerfOptions`
        {
            let perf_key = Self::open_key(HKEY_LOCAL_MACHINE, &perf_path, KEY_READ | KEY_WRITE)
                .map_err(|e| {
                    if e == ERROR_FILE_NOT_FOUND {
                        CoreError::NotFound(exe.to_string())
                    } else {
                        map_win32_err(e)
                    }
                })?;

            let value_name = to_wide(CPU_PRIORITY_VALUE);
            let err = unsafe { RegDeleteValueW(perf_key.0, PCWSTR(value_name.as_ptr())) };
            if err == ERROR_FILE_NOT_FOUND {
                return Err(CoreError::NotFound(exe.to_string()));
            }
            if err != ERROR_SUCCESS {
                return Err(map_win32_err(err));
            }
        }

        // 2. Clean up `PerfOptions` subkey ONLY if it is now completely empty
        let perf_empty = Self::open_key(HKEY_LOCAL_MACHINE, &perf_path, KEY_READ)
            .map(|k| Self::is_key_empty(k.0))
            .unwrap_or(false);
        if perf_empty {
            let wide_perf = to_wide(&perf_path);
            let _ = unsafe { RegDeleteKeyW(HKEY_LOCAL_MACHINE, PCWSTR(wide_perf.as_ptr())) };
        }

        // 3. Clean up `<exe>` IFEO subkey ONLY if it has no other keys/values (preserves mitigations/debuggers)
        let exe_empty = Self::open_key(HKEY_LOCAL_MACHINE, &exe_path, KEY_READ)
            .map(|k| Self::is_key_empty(k.0))
            .unwrap_or(false);
        if exe_empty {
            let wide_exe = to_wide(&exe_path);
            let _ = unsafe { RegDeleteKeyW(HKEY_LOCAL_MACHINE, PCWSTR(wide_exe.as_ptr())) };
        }

        info!(exe = %exe, "Removed IFEO CPU priority safely");
        Ok(())
    }
}

fn to_wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

fn map_win32_err(err: WIN32_ERROR) -> CoreError {
    if err == ERROR_ACCESS_DENIED {
        CoreError::AccessDenied
    } else {
        CoreError::Registry(format!("Win32 error code {}", err.0))
    }
}
