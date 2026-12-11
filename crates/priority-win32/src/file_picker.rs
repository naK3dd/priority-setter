use priority_core::{CoreResult, ExecutableName, FilePicker};
use std::ffi::OsStr;
use std::os::windows::ffi::OsStrExt;
use windows::Win32::UI::Controls::Dialogs::{
    GetOpenFileNameW, OFN_EXPLORER, OFN_FILEMUSTEXIST, OFN_NOCHANGEDIR, OFN_PATHMUSTEXIST,
    OPENFILENAMEW,
};
use windows::core::{PCWSTR, PWSTR};

#[derive(Debug, Default)]
pub struct WindowsFilePicker;

impl WindowsFilePicker {
    pub fn new() -> Self {
        Self
    }
}

impl FilePicker for WindowsFilePicker {
    fn pick_executable(&self) -> CoreResult<Option<ExecutableName>> {
        // Double-null-terminated Win32 filter string: "Label\0Pattern\0...\0\0"
        let filter: Vec<u16> = "Executable Files (*.exe)\0*.exe\0All Files (*.*)\0*.*\0\0"
            .encode_utf16()
            .collect();
        let title: Vec<u16> = OsStr::new("Select Executable")
            .encode_wide()
            .chain(std::iter::once(0))
            .collect();

        let mut file_buf = vec![0u16; 4096];

        let mut ofn = OPENFILENAMEW {
            lStructSize: std::mem::size_of::<OPENFILENAMEW>() as u32,
            lpstrFilter: PCWSTR(filter.as_ptr()),
            nFilterIndex: 1,
            lpstrFile: PWSTR(file_buf.as_mut_ptr()),
            nMaxFile: file_buf.len() as u32,
            lpstrTitle: PCWSTR(title.as_ptr()),
            Flags: OFN_EXPLORER | OFN_FILEMUSTEXIST | OFN_PATHMUSTEXIST | OFN_NOCHANGEDIR,
            ..Default::default()
        };

        let selected = unsafe { GetOpenFileNameW(&mut ofn).as_bool() };
        if !selected {
            return Ok(None);
        }

        let len = file_buf
            .iter()
            .position(|&c| c == 0)
            .unwrap_or(file_buf.len());
        let raw_path = String::from_utf16_lossy(&file_buf[..len]);
        let exe = ExecutableName::parse(&raw_path)?;
        Ok(Some(exe))
    }
}
