use priority_core::{CoreError, CoreResult, PrivilegeController, PrivilegeStatus};
use std::ffi::OsStr;
use std::os::windows::ffi::OsStrExt;
use tracing::{info, warn};
use windows::Win32::Foundation::{CloseHandle, HANDLE};
use windows::Win32::Security::{GetTokenInformation, TOKEN_ELEVATION, TOKEN_QUERY, TokenElevation};
use windows::Win32::System::Threading::{GetCurrentProcess, OpenProcessToken};
use windows::Win32::UI::Shell::ShellExecuteW;
use windows::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;
use windows::core::PCWSTR;

struct OwnedHandle(HANDLE);

impl Drop for OwnedHandle {
    fn drop(&mut self) {
        if !self.0.is_invalid() {
            unsafe {
                let _ = CloseHandle(self.0);
            }
        }
    }
}

#[derive(Debug, Default)]
pub struct WindowsPrivilegeController;

impl WindowsPrivilegeController {
    pub fn new() -> Self {
        Self
    }
}

impl PrivilegeController for WindowsPrivilegeController {
    fn status(&self) -> PrivilegeStatus {
        unsafe {
            let mut token = HANDLE::default();
            if OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &mut token).is_err() {
                warn!("OpenProcessToken failed; assuming standard user");
                return PrivilegeStatus::StandardUser;
            }
            let _guard = OwnedHandle(token);

            let mut elevation = TOKEN_ELEVATION::default();
            let mut return_len = 0u32;
            let ok = GetTokenInformation(
                token,
                TokenElevation,
                Some((&mut elevation as *mut TOKEN_ELEVATION).cast()),
                std::mem::size_of::<TOKEN_ELEVATION>() as u32,
                &mut return_len,
            );

            if ok.is_ok() && elevation.TokenIsElevated != 0 {
                PrivilegeStatus::Elevated
            } else {
                PrivilegeStatus::StandardUser
            }
        }
    }

    fn relaunch_elevated(&self) -> CoreResult<()> {
        let exe_path = std::env::current_exe()
            .map_err(|e| CoreError::ElevationFailed(format!("failed to resolve current exe: {e}")))?;

        let verb = encode_wide(OsStr::new("runas"));
        let file = encode_wide(exe_path.as_os_str());
        // Pass --no-elevate to guard against any infinite relaunch loop if elevation fails silently.
        let params = encode_wide(OsStr::new("--no-elevate"));

        info!(exe = %exe_path.display(), "Requesting UAC elevation via ShellExecuteW");

        let result = unsafe {
            ShellExecuteW(
                None,
                PCWSTR(verb.as_ptr()),
                PCWSTR(file.as_ptr()),
                PCWSTR(params.as_ptr()),
                PCWSTR::null(),
                SW_SHOWNORMAL,
            )
        };

        // Per Win32 ShellExecuteW docs, return value > 32 indicates success.
        if (result.0 as isize) > 32 {
            Ok(())
        } else {
            Err(CoreError::ElevationFailed(format!(
                "ShellExecuteW returned code {}",
                result.0 as isize
            )))
        }
    }
}

fn encode_wide(s: &OsStr) -> Vec<u16> {
    s.encode_wide().chain(std::iter::once(0)).collect()
}
