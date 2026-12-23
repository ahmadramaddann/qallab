//! The window: a box to try Qallap in. It runs on the tray's thread.

/// A size given for a 96 dpi screen, on a screen of `dpi`.
pub fn scale(size: i32, dpi: u32) -> i32 {
    (size * dpi as i32 + 48) / 96
}

#[cfg(windows)]
pub use sys::{handle_message, show};

#[cfg(windows)]
mod sys {
    use std::cell::Cell;

    use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, RECT, WPARAM};
    use windows::Win32::Graphics::Gdi::{
        CLEARTYPE_QUALITY, CLIP_DEFAULT_PRECIS, COLOR_BTNFACE, CreateFontW, DEFAULT_CHARSET,
        DeleteObject, FW_NORMAL, GetSysColorBrush, HFONT, OUT_DEFAULT_PRECIS,
    };
    use windows::Win32::UI::HiDpi::{AdjustWindowRectExForDpi, GetDpiForWindow};
    use windows::Win32::UI::Input::KeyboardAndMouse::SetFocus;
    use windows::Win32::UI::WindowsAndMessaging::{
        CreateWindowExW, DefWindowProcW, DestroyWindow, ES_AUTOVSCROLL, ES_MULTILINE,
        ES_WANTRETURN, GetClientRect, GetDlgItem, HMENU, IDC_ARROW, IDCANCEL, IsDialogMessageW,
        LoadCursorW, MSG, RegisterClassW, SW_SHOWNORMAL, SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOZORDER,
        SendMessageW, SetForegroundWindow, SetWindowPos, SetWindowTextW, ShowWindow,
        WINDOW_EX_STYLE, WINDOW_STYLE, WM_CLOSE, WM_COMMAND, WM_DESTROY, WM_DPICHANGED, WM_SETFONT,
        WM_SIZE, WNDCLASSW, WS_CHILD, WS_EX_CLIENTEDGE, WS_EX_LAYOUTRTL, WS_OVERLAPPEDWINDOW,
        WS_TABSTOP, WS_VISIBLE, WS_VSCROLL,
    };
    use windows::core::{HSTRING, PCWSTR, w};

    use super::scale;
    use crate::strings::{self, Lang};

    const CLASS: PCWSTR = w!("QallapWindow");
    const ID_TRY_LABEL: i32 = 100;
    const ID_TRY_BOX: i32 = 101;

    // Sizes at 96 dpi.
    const WIDTH: i32 = 520;
    const HEIGHT: i32 = 240;
    const MARGIN: i32 = 16;
    const LINE: i32 = 24;

    thread_local! {
        /// The one window, or 0, and its font.
        static WINDOW: Cell<isize> = const { Cell::new(0) };
        static FONT: Cell<isize> = const { Cell::new(0) };
    }

    fn current() -> Option<HWND> {
        let window = WINDOW.get();
        (window != 0).then(|| crate::util::handle(window))
    }

    /// Opens the window, or brings the open one forward.
    pub fn show(lang: Lang) {
        if current().is_none() && create(lang).is_err() {
            return;
        }
        let Some(window) = current() else { return };
        // SAFETY: the window is ours and exists.
        unsafe {
            let _ = ShowWindow(window, SW_SHOWNORMAL);
            let _ = SetForegroundWindow(window);
            if let Ok(edit) = GetDlgItem(Some(window), ID_TRY_BOX) {
                let _ = SetFocus(Some(edit));
            }
        }
    }

    /// Whether the message was for the window's keyboard use, and is done with.
    pub fn handle_message(message: &MSG) -> bool {
        // SAFETY: the window is ours; the message is valid.
        current().is_some_and(|window| unsafe { IsDialogMessageW(window, message) }.as_bool())
    }

    fn create(lang: Lang) -> windows::core::Result<()> {
        let mirrored = if lang == Lang::Arabic {
            WS_EX_LAYOUTRTL
        } else {
            WINDOW_EX_STYLE(0)
        };
        // SAFETY: constant class and styles; every string outlives its call.
        unsafe {
            let class = WNDCLASSW {
                lpfnWndProc: Some(window_proc),
                lpszClassName: CLASS,
                hCursor: LoadCursorW(None, IDC_ARROW)?,
                hbrBackground: GetSysColorBrush(COLOR_BTNFACE),
                ..Default::default()
            };
            // Fails harmlessly the second time.
            RegisterClassW(&class);
            let window = CreateWindowExW(
                mirrored,
                CLASS,
                &HSTRING::from(strings::window_title(lang)),
                WS_OVERLAPPEDWINDOW,
                100,
                100,
                WIDTH,
                HEIGHT,
                None,
                None,
                None,
                None,
            )?;
            WINDOW.set(window.0 as isize);
            child(
                window,
                w!("STATIC"),
                ID_TRY_LABEL,
                WINDOW_STYLE(0),
                WINDOW_EX_STYLE(0),
            )?;
            child(
                window,
                w!("EDIT"),
                ID_TRY_BOX,
                WS_TABSTOP
                    | WS_VSCROLL
                    | WINDOW_STYLE((ES_MULTILINE | ES_AUTOVSCROLL | ES_WANTRETURN) as u32),
                WS_EX_CLIENTEDGE,
            )?;
            if let Ok(label) = GetDlgItem(Some(window), ID_TRY_LABEL) {
                let _ = SetWindowTextW(label, &HSTRING::from(strings::try_label(lang)));
            }
            let dpi = GetDpiForWindow(window);
            let mut area = RECT {
                left: 0,
                top: 0,
                right: scale(WIDTH, dpi),
                bottom: scale(HEIGHT, dpi),
            };
            let _ = AdjustWindowRectExForDpi(&mut area, WS_OVERLAPPEDWINDOW, false, mirrored, dpi);
            let _ = SetWindowPos(
                window,
                None,
                0,
                0,
                area.right - area.left,
                area.bottom - area.top,
                SWP_NOMOVE | SWP_NOZORDER | SWP_NOACTIVATE,
            );
            set_font(window, dpi);
            arrange(window);
        }
        Ok(())
    }

    fn child(
        parent: HWND,
        class: PCWSTR,
        id: i32,
        style: WINDOW_STYLE,
        extended: WINDOW_EX_STYLE,
    ) -> windows::core::Result<HWND> {
        // SAFETY: a system control class; for a child the menu is its id.
        unsafe {
            CreateWindowExW(
                extended,
                class,
                PCWSTR::null(),
                WS_CHILD | WS_VISIBLE | style,
                0,
                0,
                0,
                0,
                Some(parent),
                Some(HMENU(id as usize as *mut core::ffi::c_void)),
                None,
                None,
            )
        }
    }

    fn set_font(window: HWND, dpi: u32) {
        // SAFETY: the old font is deleted only after the controls have the new one.
        unsafe {
            let font: HFONT = CreateFontW(
                -scale(15, dpi),
                0,
                0,
                0,
                FW_NORMAL.0 as i32,
                0,
                0,
                0,
                DEFAULT_CHARSET,
                OUT_DEFAULT_PRECIS,
                CLIP_DEFAULT_PRECIS,
                CLEARTYPE_QUALITY,
                0,
                w!("Segoe UI"),
            );
            for id in [ID_TRY_LABEL, ID_TRY_BOX] {
                if let Ok(control) = GetDlgItem(Some(window), id) {
                    SendMessageW(
                        control,
                        WM_SETFONT,
                        Some(WPARAM(font.0 as usize)),
                        Some(LPARAM(1)),
                    );
                }
            }
            let old = FONT.replace(font.0 as isize);
            if old != 0 {
                let _ = DeleteObject(HFONT(old as *mut core::ffi::c_void).into());
            }
        }
    }

    /// Puts the controls where the window's size says.
    fn arrange(window: HWND) {
        // SAFETY: the window and its controls are ours.
        unsafe {
            let dpi = GetDpiForWindow(window);
            let mut area = RECT::default();
            if GetClientRect(window, &mut area).is_err() {
                return;
            }
            let margin = scale(MARGIN, dpi);
            let line = scale(LINE, dpi);
            let width = (area.right - 2 * margin).max(0);
            let top = margin + line + scale(8, dpi);
            let height = (area.bottom - top - margin).max(0);
            for (id, y, h) in [(ID_TRY_LABEL, margin, line), (ID_TRY_BOX, top, height)] {
                if let Ok(control) = GetDlgItem(Some(window), id) {
                    let _ = SetWindowPos(
                        control,
                        None,
                        margin,
                        y,
                        width,
                        h,
                        SWP_NOZORDER | SWP_NOACTIVATE,
                    );
                }
            }
        }
    }

    unsafe extern "system" fn window_proc(
        window: HWND,
        message: u32,
        wparam: WPARAM,
        lparam: LPARAM,
    ) -> LRESULT {
        match message {
            WM_SIZE => arrange(window),
            // Moved to a screen with another scale: Windows says where to go.
            WM_DPICHANGED => {
                // SAFETY: for this message lparam points to a RECT.
                let to = unsafe { *(lparam.0 as *const RECT) };
                set_font(window, (wparam.0 as u32) & 0xFFFF);
                // SAFETY: the window is ours.
                let _ = unsafe {
                    SetWindowPos(
                        window,
                        None,
                        to.left,
                        to.top,
                        to.right - to.left,
                        to.bottom - to.top,
                        SWP_NOZORDER | SWP_NOACTIVATE,
                    )
                };
            }
            // Esc arrives as the dialog's Cancel. Closing drops what was typed
            // in the box; the program keeps running.
            WM_COMMAND if wparam.0 & 0xFFFF == IDCANCEL.0 as usize => {
                // SAFETY: the window is ours.
                let _ = unsafe { DestroyWindow(window) };
            }
            WM_CLOSE => {
                // SAFETY: as above.
                let _ = unsafe { DestroyWindow(window) };
            }
            WM_DESTROY => WINDOW.set(0),
            // SAFETY: passing on what we were given.
            _ => return unsafe { DefWindowProcW(window, message, wparam, lparam) },
        }
        LRESULT(0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sizes_follow_the_screen_scale() {
        assert_eq!(scale(100, 96), 100);
        assert_eq!(scale(100, 144), 150);
        assert_eq!(scale(10, 120), 13);
    }
}
