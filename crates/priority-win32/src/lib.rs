//! Native Windows implementation of `priority-core` ports:
//! - IFEO Registry management (`HKLM\...\Image File Execution Options`)
//! - Live process enumeration (`Toolhelp32`)
//! - Token elevation detection & UAC relaunch (`ShellExecuteW("runas")`)

#[cfg(windows)]
mod file_picker;
#[cfg(windows)]
mod privilege;
#[cfg(windows)]
mod process;
#[cfg(windows)]
mod registry;

#[cfg(windows)]
pub use file_picker::WindowsFilePicker;
#[cfg(windows)]
pub use privilege::WindowsPrivilegeController;
#[cfg(windows)]
pub use process::WindowsProcessInspector;
#[cfg(windows)]
pub use registry::WindowsRegistryStore;
