//! Saving the clipboard, putting it back, and reading what was copied.

use std::sync::atomic::{AtomicU64, Ordering};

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

/// Whether a copy may go into the paste history, given the marks on it.
/// Password managers set them.
pub fn may_record(excluded: bool, viewer_ignore: bool, history_flag: Option<u32>) -> bool {
    !excluded && !viewer_ignore && history_flag != Some(0)
}

/// Odd while Qallap has the selection on the clipboard.
pub static OWN_USES: AtomicU64 = AtomicU64::new(0);

/// Marks the clipboard as in use by us for as long as this lives.
pub struct OwnUse<'a>(&'a AtomicU64);

impl<'a> OwnUse<'a> {
    pub fn of(uses: &'a AtomicU64) -> Self {
        uses.fetch_add(1, Ordering::SeqCst);
        Self(uses)
    }
}

impl Drop for OwnUse<'_> {
    fn drop(&mut self) {
        self.0.fetch_add(1, Ordering::SeqCst);
    }
}

/// What `read` gives, unless we used the clipboard before it was done.
pub fn read_between_uses(
    uses: &AtomicU64,
    read: impl FnOnce() -> Option<String>,
) -> Option<String> {
    let before = uses.load(Ordering::SeqCst);
    if before % 2 == 1 {
        return None;
    }
    let text = read();
    text.filter(|_| uses.load(Ordering::SeqCst) == before)
}

/// The text in a `CF_UNICODETEXT` block, reading no more than `max` bytes.
pub fn text_in(block: &[u8], max: usize) -> Option<String> {
    let head = &block[..block.len().min(max)];
    let mut units: Vec<u16> = head
        .as_chunks::<2>()
        .0
        .iter()
        .map(|&pair| u16::from_le_bytes(pair))
        .collect();
    match units.iter().position(|&unit| unit == 0) {
        Some(end) => units.truncate(end),
        // The text goes on past what was read.
        None if head.len() < block.len() => return None,
        None => {}
    }
    Some(String::from_utf16_lossy(&units))
}

/// How long after giving up on a selection copy it may still arrive.
pub const LATE_COPY_MS: u64 = 3_000;

/// A selection copy we stopped waiting for. What arrives soon after is taken to
/// be it, at the price of a copy the user makes in that time.
pub struct LateCopy(AtomicU64);

/// The one for the real clipboard.
pub static LATE_COPY: LateCopy = LateCopy::new();

impl LateCopy {
    pub const fn new() -> Self {
        Self(AtomicU64::new(0))
    }

    /// We gave up at `now_ms`.
    pub fn expect(&self, now_ms: u64) {
        self.0.store(now_ms + LATE_COPY_MS, Ordering::SeqCst);
    }

    /// Whether a change seen at `now_ms` may be that copy.
    pub fn may_be(&self, now_ms: u64) -> bool {
        now_ms < self.0.load(Ordering::SeqCst)
    }
}

#[cfg(windows)]
pub use sys::{Snapshot, listen, read_copied, read_text, restore, snapshot};

#[cfg(windows)]
mod sys {
    use std::thread::sleep;
    use std::time::Duration;

    use qallap_core::clips::Clips;
    use windows::Win32::Foundation::{GlobalFree, HANDLE, HGLOBAL, HWND};
    use windows::Win32::System::DataExchange::{
        AddClipboardFormatListener, CloseClipboard, EmptyClipboard, EnumClipboardFormats,
        GetClipboardData, IsClipboardFormatAvailable, OpenClipboard, RegisterClipboardFormatW,
        SetClipboardData,
    };
    use windows::Win32::System::Memory::{
        GMEM_MOVEABLE, GlobalAlloc, GlobalLock, GlobalSize, GlobalUnlock,
    };
    use windows::Win32::System::Ole::CF_UNICODETEXT;
    use windows::Win32::UI::WindowsAndMessaging::{
        CreateWindowExW, DestroyWindow, HWND_MESSAGE, WINDOW_EX_STYLE, WINDOW_STYLE,
    };
    use windows::core::{PCWSTR, w};

    use super::{
        LATE_COPY, MAX_SAVED_BYTES, OWN_USES, is_memory_format, may_record, read_between_uses,
        text_in,
    };
    use crate::util;

    /// A larger copy cannot be within the history's limit: a character is at
    /// most two UTF-16 units, and Windows may round the block up a little.
    const MAX_COPY_BYTES: usize = (2 * Clips::MAX_CHARS + 1) * 2 + 64;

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

    /// What `read` makes of one memory-block format. The clipboard must be open.
    fn with_block<T>(format: u32, read: impl FnOnce(&[u8]) -> T) -> Option<T> {
        // SAFETY: the clipboard owns the handle; it is only read while locked,
        // and only as far as its size.
        unsafe {
            let handle = GetClipboardData(format).ok()?;
            let memory = HGLOBAL(handle.0);
            let size = GlobalSize(memory);
            let start = GlobalLock(memory);
            if start.is_null() {
                return None;
            }
            let answer = read(std::slice::from_raw_parts(start.cast::<u8>(), size));
            let _ = GlobalUnlock(memory);
            Some(answer)
        }
    }

    /// A copy of one memory-block format, if no more than `max` bytes.
    fn bytes_of(format: u32, max: usize) -> Option<Vec<u8>> {
        with_block(format, |block| (block.len() <= max).then(|| block.to_vec())).flatten()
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
            let bytes = bytes_of(format, MAX_SAVED_BYTES)?;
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
        text_within(MAX_SAVED_BYTES)
    }

    /// The text on the clipboard, which must be open.
    fn text_within(max: usize) -> Option<String> {
        with_block(u32::from(CF_UNICODETEXT.0), |block| text_in(block, max)).flatten()
    }

    /// Asks Windows to tell `window` when the clipboard changes.
    pub fn listen(window: isize) {
        // SAFETY: the window is ours and lives as long as the program.
        let _ = unsafe { AddClipboardFormatListener(util::handle(window)) };
    }

    /// The text just copied, if it may be kept: `None` for a marked, too long
    /// or non-text copy, and while we are using the clipboard ourselves.
    pub fn read_copied() -> Option<String> {
        if LATE_COPY.may_be(util::now_ms()) {
            return None;
        }
        read_between_uses(&OWN_USES, || {
            // SAFETY: constant strings.
            let [excluded, ignore, history] = [
                w!("ExcludeClipboardContentFromMonitorProcessing"),
                w!("Clipboard Viewer Ignore"),
                w!("CanIncludeInClipboardHistory"),
            ]
            .map(|name| unsafe { RegisterClipboardFormatW(name) });
            let _open = Open::new()?;
            // SAFETY: no pointers.
            let has = |format| format != 0 && unsafe { IsClipboardFormatAvailable(format) }.is_ok();
            // A mark we cannot read counts as "no".
            let history_flag = has(history).then(|| {
                bytes_of(history, MAX_SAVED_BYTES)
                    .and_then(|bytes| bytes.first_chunk().copied())
                    .map_or(0, u32::from_le_bytes)
            });
            if !may_record(has(excluded), has(ignore), history_flag) {
                return None;
            }
            text_within(MAX_COPY_BYTES)
        })
    }

    /// Text with one of the marks password managers use, holding 0.
    #[cfg(test)]
    pub fn set_marked_text(text: &str, mark: &str) {
        set_text(text);
        let Some(_open) = Open::new() else { return };
        let name = crate::util::wide(mark);
        // SAFETY: a string ending in zero that outlives the call.
        let format = unsafe { RegisterClipboardFormatW(PCWSTR(name.as_ptr())) };
        put(format, &0u32.to_le_bytes());
    }

    #[cfg(test)]
    pub fn set_text(text: &str) {
        set_text_in_block(text, 0);
    }

    /// Text in a block of at least `size` bytes.
    #[cfg(test)]
    pub fn set_text_in_block(text: &str, size: usize) {
        let Some(_open) = Open::new() else { return };
        // SAFETY: the clipboard is open.
        let _ = unsafe { EmptyClipboard() };
        let mut bytes: Vec<u8> = crate::util::wide(text)
            .iter()
            .flat_map(|unit| unit.to_le_bytes())
            .collect();
        bytes.resize(bytes.len().max(size), 0);
        put(u32::from(CF_UNICODETEXT.0), &bytes);
    }
}

#[cfg(test)]
mod tests {
    use std::sync::atomic::AtomicU64;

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

    /// Password managers mark what they copy.
    #[test]
    fn marked_copies_are_not_recorded() {
        assert!(may_record(false, false, None));
        assert!(may_record(false, false, Some(1)));
        assert!(!may_record(true, false, None));
        assert!(!may_record(false, true, None));
        assert!(!may_record(false, false, Some(0)));
    }

    #[test]
    fn nothing_is_read_while_qallap_uses_the_clipboard() {
        let uses = AtomicU64::new(0);
        let text = || Some("x".to_owned());
        assert_eq!(read_between_uses(&uses, text), text());
        let using = OwnUse::of(&uses);
        assert_eq!(read_between_uses(&uses, text), None);
        drop(using);
        assert_eq!(read_between_uses(&uses, text), text());
    }

    /// The selection could be copied while the history is being read.
    #[test]
    fn a_read_that_overlaps_our_own_use_is_thrown_away() {
        let uses = AtomicU64::new(0);
        let read = read_between_uses(&uses, || {
            drop(OwnUse::of(&uses));
            Some("selection".to_owned())
        });
        assert_eq!(read, None);
    }

    /// A program may reserve far more than its text needs.
    #[test]
    fn text_is_read_up_to_its_end_however_large_the_block() {
        let block = |text: &str, size: usize| {
            let mut bytes: Vec<u8> = text.encode_utf16().flat_map(u16::to_le_bytes).collect();
            bytes.resize(size, 0);
            bytes
        };
        assert_eq!(text_in(&block("سلام", 64), 32).as_deref(), Some("سلام"));
        assert_eq!(text_in(&block("abc", 6), 32).as_deref(), Some("abc"));
        // The end is past what is read, so this is only part of the text.
        assert_eq!(text_in(&block(&"x".repeat(20), 64), 32), None);
    }

    #[test]
    fn a_late_copy_is_ignored_only_for_a_while() {
        let late = LateCopy::new();
        assert!(!late.may_be(0));
        late.expect(10_000);
        assert!(late.may_be(10_000));
        // Some programs write the clipboard more than once for one copy.
        assert!(late.may_be(10_000 + LATE_COPY_MS - 1));
        assert!(!late.may_be(10_000 + LATE_COPY_MS));
    }

    /// The tests below share the one real clipboard.
    #[cfg(windows)]
    static CLIPBOARD: std::sync::Mutex<()> = std::sync::Mutex::new(());

    #[cfg(windows)]
    #[test]
    fn a_copy_is_read_unless_it_is_marked_private() {
        let _lock = CLIPBOARD.lock().unwrap_or_else(|e| e.into_inner());
        sys::set_text("قلّاب copied");
        assert_eq!(read_copied().as_deref(), Some("قلّاب copied"));
        for name in [
            "ExcludeClipboardContentFromMonitorProcessing",
            "Clipboard Viewer Ignore",
            "CanIncludeInClipboardHistory",
        ] {
            sys::set_marked_text("secret", name);
            assert_eq!(read_copied(), None, "{name}");
        }
        sys::set_text_in_block("short", 64 * 1024);
        assert_eq!(read_copied().as_deref(), Some("short"), "a roomy block");
        sys::set_text(&"x".repeat(20_000));
        assert_eq!(read_copied(), None, "too long to keep");
    }

    #[cfg(windows)]
    #[test]
    fn text_survives_being_saved_overwritten_and_restored() {
        let _lock = CLIPBOARD.lock().unwrap_or_else(|e| e.into_inner());
        sys::set_text("قلّاب kept");
        let saved = snapshot().expect("a saved clipboard");
        sys::set_text("something else");
        assert_eq!(read_text().as_deref(), Some("something else"));
        assert!(restore(&saved));
        assert_eq!(read_text().as_deref(), Some("قلّاب kept"));
    }
}
