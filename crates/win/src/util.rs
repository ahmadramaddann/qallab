//! Small helpers over Windows calls.

use windows::Win32::Foundation::{CloseHandle, HANDLE, HWND};
use windows::Win32::Security::{GetTokenInformation, TOKEN_ELEVATION, TOKEN_QUERY, TokenElevation};
use windows::Win32::System::SystemInformation::GetTickCount64;
use windows::Win32::System::Threading::{
    OpenProcess, OpenProcessToken, PROCESS_NAME_WIN32, PROCESS_QUERY_LIMITED_INFORMATION,
    QueryFullProcessImageNameW,
};
use windows::Win32::UI::Input::KeyboardAndMouse::{
    GetAsyncKeyState, VK_CONTROL, VK_LWIN, VK_MENU, VK_RWIN, VK_SHIFT,
};
use windows::Win32::UI::WindowsAndMessaging::{
    GUITHREADINFO, GetClassNameW, GetForegroundWindow, GetGUIThreadInfo, GetWindowThreadProcessId,
};
use windows::core::PWSTR;

/// A string as Windows wants it, ending in a zero.
pub fn wide(text: &str) -> Vec<u16> {
    text.encode_utf16().chain(Some(0)).collect()
}

pub fn now_ms() -> u64 {
    // SAFETY: no arguments.
    unsafe { GetTickCount64() }
}

pub fn handle(window: isize) -> HWND {
    HWND(window as *mut core::ffi::c_void)
}

pub fn foreground() -> isize {
    // SAFETY: no arguments.
    unsafe { GetForegroundWindow().0 as isize }
}

/// Whether no Ctrl, Alt, Shift or Win key is down.
pub fn no_modifier_down() -> bool {
    [VK_SHIFT, VK_CONTROL, VK_MENU, VK_LWIN, VK_RWIN]
        .iter()
        // SAFETY: no pointers.
        .all(|key| unsafe { GetAsyncKeyState(i32::from(key.0)) } >= 0)
}

/// The window with the keyboard: the focused control, or else the foreground
/// window.
pub fn focused_window() -> isize {
    let mut info = GUITHREADINFO {
        cbSize: size_of::<GUITHREADINFO>() as u32,
        ..Default::default()
    };
    // SAFETY: `info` is valid and its size is set.
    let found = unsafe { GetGUIThreadInfo(0, &mut info) }.is_ok();
    if found && !info.hwndFocus.is_invalid() {
        info.hwndFocus.0 as isize
    } else {
        foreground()
    }
}

pub fn thread_of(window: isize) -> u32 {
    // SAFETY: an invalid handle just gives 0.
    unsafe { GetWindowThreadProcessId(handle(window), None) }
}

pub fn class_of(window: isize) -> String {
    let mut name = [0u16; 256];
    // SAFETY: the buffer length is passed with the buffer.
    let length = unsafe { GetClassNameW(handle(window), &mut name) };
    String::from_utf16_lossy(&name[..length.max(0) as usize])
}

/// The file name of the program that owns the window, or empty if unknown.
pub fn exe_of(window: isize) -> String {
    let mut process = 0;
    // SAFETY: `process` outlives the call.
    unsafe { GetWindowThreadProcessId(handle(window), Some(&mut process)) };
    if process == 0 {
        return String::new();
    }
    // SAFETY: the handle is closed below; the buffer length goes with it.
    unsafe {
        let Ok(opened) = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, process) else {
            return String::new();
        };
        let mut path = [0u16; 1024];
        let mut length = path.len() as u32;
        let read = QueryFullProcessImageNameW(
            opened,
            PROCESS_NAME_WIN32,
            PWSTR(path.as_mut_ptr()),
            &mut length,
        );
        let _ = CloseHandle(opened);
        if read.is_err() {
            return String::new();
        }
        let path = String::from_utf16_lossy(&path[..length as usize]);
        path.rsplit('\\').next().unwrap_or_default().to_owned()
    }
}

/// Whether the window belongs to an administrator program, whose keys the hook
/// does not see. When Windows will not say, it is taken to be one.
pub fn is_elevated(window: isize) -> bool {
    let mut process = 0;
    // SAFETY: `process` outlives the call.
    unsafe { GetWindowThreadProcessId(handle(window), Some(&mut process)) };
    // SAFETY: both handles are closed here; the size is that of the structure.
    unsafe {
        let Ok(opened) = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, process) else {
            return true;
        };
        let mut token = HANDLE::default();
        let mut elevation = TOKEN_ELEVATION::default();
        let mut length = 0;
        let known = OpenProcessToken(opened, TOKEN_QUERY, &mut token).is_ok() && {
            let read = GetTokenInformation(
                token,
                TokenElevation,
                Some((&raw mut elevation).cast()),
                size_of::<TOKEN_ELEVATION>() as u32,
                &mut length,
            );
            let _ = CloseHandle(token);
            read.is_ok()
        };
        let _ = CloseHandle(opened);
        !known || elevation.TokenIsElevated != 0
    }
}
