//! Reading the selected text.

/// Whether text copied by Ctrl+Insert can be trusted to be a real selection.
/// Editors that copy the whole line (or cell) when nothing is selected end it
/// with a line break.
pub fn usable_copy(text: &str) -> bool {
    !text.is_empty() && !text.ends_with(['\n', '\r'])
}

/// The most UTF-16 units read: enough to know a selection is over the limit.
pub const MAX_READ: i32 = 10_001;

#[cfg(windows)]
pub use sys::read_selection;

#[cfg(windows)]
mod sys {
    use std::thread::sleep;
    use std::time::Duration;

    use windows::Win32::System::DataExchange::GetClipboardSequenceNumber;
    use windows::Win32::System::Variant::{VARIANT, VT_BOOL};
    use windows::Win32::UI::Accessibility::{
        IUIAutomationTextPattern, UIA_IsReadOnlyAttributeId, UIA_TextPatternId,
    };

    use super::{MAX_READ, usable_copy};
    use crate::{clipboard, focus, send};

    /// The selected text, or `None` if there is none that can safely be typed
    /// over.
    pub fn read_selection() -> Option<String> {
        match by_accessibility() {
            Ok(selection) => selection,
            Err(()) => by_copying(),
        }
    }

    /// `Err` when the program does not offer its text this way.
    fn by_accessibility() -> Result<Option<String>, ()> {
        let automation = focus::automation().ok_or(())?;
        // SAFETY: COM calls on valid objects.
        unsafe {
            let element = automation.GetFocusedElement().map_err(drop)?;
            let pattern: IUIAutomationTextPattern = element
                .GetCurrentPatternAs(UIA_TextPatternId)
                .map_err(drop)?;
            let ranges = pattern.GetSelection().map_err(drop)?;
            // Several ranges, such as a column selection, cannot be typed over.
            if ranges.Length().map_err(drop)? != 1 {
                return Ok(None);
            }
            let range = ranges.GetElement(0).map_err(drop)?;
            // Typing into read-only text would be taken as shortcut keys.
            if range
                .GetAttributeValue(UIA_IsReadOnlyAttributeId)
                .is_ok_and(|value| is_true(&value))
            {
                return Ok(None);
            }
            let text = range.GetText(MAX_READ).map_err(drop)?.to_string();
            Ok((!text.is_empty()).then_some(text))
        }
    }

    fn is_true(value: &VARIANT) -> bool {
        // SAFETY: the type tag says which member of the union is set.
        unsafe {
            let inner = &value.Anonymous.Anonymous;
            inner.vt == VT_BOOL && inner.Anonymous.boolVal.as_bool()
        }
    }

    /// Copies with Ctrl+Insert, then puts the clipboard back as it was.
    fn by_copying() -> Option<String> {
        // If the clipboard cannot be saved completely, leave it alone.
        let saved = clipboard::snapshot()?;
        // SAFETY: no arguments.
        let before = unsafe { GetClipboardSequenceNumber() };
        send::send(&send::plan_copy(), send::TAG_OWN);
        let changed = (0..30).any(|_| {
            sleep(Duration::from_millis(10));
            // SAFETY: no arguments.
            unsafe { GetClipboardSequenceNumber() != before }
        });
        if !changed {
            return None;
        }
        let text = clipboard::read_text();
        clipboard::restore(&saved);
        text.filter(|text| usable_copy(text))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Editors such as VS Code copy the whole line when nothing is selected,
    /// and Excel copies the cell. Typing that back would change unasked text.
    #[test]
    fn a_copied_whole_line_or_cell_is_not_a_selection() {
        assert!(usable_copy("hello"));
        assert!(usable_copy("two\r\nlines"));
        assert!(!usable_copy("a whole line\r\n"));
        assert!(!usable_copy("cell\n"));
        assert!(!usable_copy(""));
    }
}
