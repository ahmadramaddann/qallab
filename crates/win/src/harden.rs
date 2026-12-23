//! Making it harder for anything typed to leave this process.

use windows::Win32::System::ErrorReporting::{
    WER_FAULT_REPORTING_FLAG_NOHEAP, WerAddExcludedApplication, WerSetFlags,
};
use windows::Win32::System::LibraryLoader::{
    LOAD_LIBRARY_SEARCH_SYSTEM32, SetDefaultDllDirectories,
};
use windows::core::HSTRING;

pub fn apply() {
    // SAFETY: plain flags and a string that outlives the call.
    unsafe {
        // Libraries come from Windows only, never from beside the program.
        let _ = SetDefaultDllDirectories(LOAD_LIBRARY_SEARCH_SYSTEM32);
        // A crash report must not carry our memory, or be made at all.
        let _ = WerSetFlags(WER_FAULT_REPORTING_FLAG_NOHEAP);
        if let Ok(exe) = std::env::current_exe()
            && let Some(name) = exe.file_name()
        {
            let _ = WerAddExcludedApplication(&HSTRING::from(name), false);
        }
    }
}
