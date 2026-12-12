//! Saving the clipboard and putting it back.

/// Whether a clipboard format is a memory block that can be copied byte for
/// byte. The others are GDI handles or belong to the program that put them
/// there; Windows recreates bitmaps from the DIB.
pub fn is_memory_format(format: u32) -> bool {
    !matches!(
        format,
        2 | 3 | 9 | 14 | 0x80 | 0x82 | 0x83 | 0x8E | 0x200..=0x3FF
    )
}

/// A clipboard larger than this is not saved, and so not touched.
pub const MAX_SAVED_BYTES: usize = 64 * 1024 * 1024;

#[cfg(windows)]
pub use sys::{Snapshot, read_text, restore, snapshot};

#[cfg(windows)]
mod sys {
    use std::thread::sleep;
    use std::time::Duration;

    use windows::Win32::Foundation::{GlobalFree, HANDLE, HGLOBAL, HWND};
    use windows::Win32::System::DataExchange::{
        CloseClipboard, EmptyClipboard, EnumClipboardFormats, GetClipboardData, OpenClipboard,
        RegisterClipboardFormatW, SetClipboardData,
    };
    use windows::Win32::System::Memory::{
        GMEM_MOVEABLE, GlobalAlloc, GlobalLock, GlobalSize, GlobalUnlock,
    };
    use windows::Win32::System::Ole::CF_UNICODETEXT;
    use windows::Win32::UI::WindowsAndMessaging::{
        CreateWindowExW, DestroyWindow, HWND_MESSAGE, WINDOW_EX_STYLE, WINDOW_STYLE,
    };
    use windows::core::{PCWSTR, w};

    use super::{MAX_SAVED_BYTES, is_memory_format};

    /// Everything that was on the clipboard.
    pub struct Snapshot(Vec<(u32, Vec<u8>)>);

    /// The clipboard, held open by a window of our own that lasts only as long
    /// as this: a lasting one would have to answer other programs.
    struct Open(HWND);

    impl Open {
        fn new() -> Option<Self> {
            // SAFETY: a plain message-only window of a system class.
            let window = unsafe {
                CreateWindowExW(
                    WINDOW_EX_STYLE(0),
                    w!("STATIC"),
                    PCWSTR::null(),
                    WINDOW_STYLE(0),
                    0,
                    0,
                    0,
                    0,
                    Some(HWND_MESSAGE),
                    None,
                    None,
                    None,
                )
            }
            .ok()?;
            for _ in 0..20 {
                // Another program may have the clipboard open for a moment.
                // SAFETY: the window is ours and alive.
                if unsafe { OpenClipboard(Some(window)) }.is_ok() {
                    return Some(Self(window));
                }
                sleep(Duration::from_millis(5));
            }
            // SAFETY: the window is ours.
            let _ = unsafe { DestroyWindow(window) };
            None
        }
    }

    impl Drop for Open {
        fn drop(&mut self) {
            // SAFETY: opened and created in `new`.
            unsafe {
                let _ = CloseClipboard();
                let _ = DestroyWindow(self.0);
            }
        }
    }

    /// The bytes of one memory-block format. The clipboard must be open.
    fn bytes_of(format: u32) -> Option<Vec<u8>> {
        // SAFETY: the clipboard owns the handle; it is only read while locked,
        // and only as far as its size.
        unsafe {
            let handle = GetClipboardData(format).ok()?;
            let memory = HGLOBAL(handle.0);
            let size = GlobalSize(memory);
            if size > MAX_SAVED_BYTES {
                return None;
            }
            let start = GlobalLock(memory);
            if start.is_null() {
                return None;
            }
            let bytes = std::slice::from_raw_parts(start.cast::<u8>(), size).to_vec();
            let _ = GlobalUnlock(memory);
            Some(bytes)
        }
    }

    /// Puts one block on the clipboard, which must be open and emptied.
    fn put(format: u32, bytes: &[u8]) {
        // SAFETY: the block is as large as what is copied into it. Once the
        // clipboard accepts it, it is no longer ours to free.
        unsafe {
            let Ok(memory) = GlobalAlloc(GMEM_MOVEABLE, bytes.len().max(1)) else {
                return;
            };
            let start = GlobalLock(memory);
            if start.is_null() {
                let _ = GlobalFree(Some(memory));
                return;
            }
            std::ptr::copy_nonoverlapping(bytes.as_ptr(), start.cast::<u8>(), bytes.len());
            let _ = GlobalUnlock(memory);
            if SetClipboardData(format, Some(HANDLE(memory.0))).is_err() {
                let _ = GlobalFree(Some(memory));
            }
        }
    }

    /// Keeps what we write out of clipboard history and cloud sync.
    fn mark_private() {
        for (name, value) in [
            (w!("ExcludeClipboardContentFromMonitorProcessing"), 0u32),
            (w!("CanIncludeInClipboardHistory"), 0),
            (w!("CanUploadToCloudClipboard"), 0),
        ] {
            // SAFETY: a constant string.
            let format = unsafe { RegisterClipboardFormatW(name) };
            if format != 0 {
                put(format, &value.to_le_bytes());
            }
        }
    }

    /// `None` if the clipboard cannot be saved completely enough to put back.
    pub fn snapshot() -> Option<Snapshot> {
        let _open = Open::new()?;
        let mut saved = Vec::new();
        let (mut format, mut seen, mut total) = (0, false, 0usize);
        loop {
            // SAFETY: the clipboard is open.
            format = unsafe { EnumClipboardFormats(format) };
            if format == 0 {
                break;
            }
            seen = true;
            if !is_memory_format(format) {
                continue;
            }
            let bytes = bytes_of(format)?;
            total += bytes.len();
            if total > MAX_SAVED_BYTES {
                return None;
            }
            saved.push((format, bytes));
        }
        if seen && saved.is_empty() {
            return None;
        }
        Some(Snapshot(saved))
    }

    /// False if the clipboard could not be opened and emptied.
    pub fn restore(snapshot: &Snapshot) -> bool {
        let Some(_open) = Open::new() else {
            return false;
        };
        // SAFETY: the clipboard is open.
        if unsafe { EmptyClipboard() }.is_err() {
            return false;
        }
        if snapshot.0.is_empty() {
            return true;
        }
        for (format, bytes) in &snapshot.0 {
            put(*format, bytes);
        }
        mark_private();
        true
    }

    pub fn read_text() -> Option<String> {
        let _open = Open::new()?;
        let bytes = bytes_of(u32::from(CF_UNICODETEXT.0))?;
        let units: Vec<u16> = bytes
            .as_chunks::<2>()
            .0
            .iter()
            .map(|&pair| u16::from_le_bytes(pair))
            .take_while(|&unit| unit != 0)
            .collect();
        Some(String::from_utf16_lossy(&units))
    }

    #[cfg(test)]
    pub fn set_text(text: &str) {
        let Some(_open) = Open::new() else { return };
        // SAFETY: the clipboard is open.
        let _ = unsafe { EmptyClipboard() };
        let bytes: Vec<u8> = crate::util::wide(text)
            .iter()
            .flat_map(|unit| unit.to_le_bytes())
            .collect();
        put(u32::from(CF_UNICODETEXT.0), &bytes);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_memory_block_formats_are_saved() {
        // Text, Unicode text, DIB, file list, and a registered format.
        for format in [1, 13, 8, 15, 0xC012] {
            assert!(is_memory_format(format), "{format:#x}");
        }
        // Bitmap, metafiles, palette, owner display, private and GDI handles.
        for format in [
            2, 3, 9, 14, 0x80, 0x82, 0x83, 0x8E, 0x200, 0x2FF, 0x300, 0x3FF,
        ] {
            assert!(!is_memory_format(format), "{format:#x}");
        }
    }

    #[cfg(windows)]
    #[test]
    fn text_survives_being_saved_overwritten_and_restored() {
        sys::set_text("قلّاب kept");
        let saved = snapshot().expect("a saved clipboard");
        sys::set_text("something else");
        assert_eq!(read_text().as_deref(), Some("something else"));
        assert!(restore(&saved));
        assert_eq!(read_text().as_deref(), Some("قلّاب kept"));
    }
}
