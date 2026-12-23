//! What has the keyboard, and whether our hooks still hear it.

/// Whether Windows has had input much newer than anything our hooks saw, which
/// means Windows has removed them. Times are Windows tick counts, which wrap.
pub fn hook_is_dead(last_input_ms: u32, last_seen_ms: u32) -> bool {
    last_input_ms.wrapping_sub(last_seen_ms).cast_signed() > 2_000
}

#[cfg(windows)]
pub use sys::classify;

#[cfg(windows)]
mod sys {
    use std::cell::OnceCell;

    use qallap_core::engine::Field;
    use qallap_core::field::field_for;
    use windows::Win32::System::Com::{CLSCTX_INPROC_SERVER, CoCreateInstance};
    use windows::Win32::UI::Accessibility::{CUIAutomation8, IUIAutomation, IUIAutomation2};
    use windows::core::Interface;

    use crate::util;

    thread_local! {
        static AUTOMATION: OnceCell<Option<IUIAutomation>> = const { OnceCell::new() };
    }

    /// Windows accessibility, for this thread. COM must be initialised.
    pub fn automation() -> Option<IUIAutomation> {
        AUTOMATION.with(|cell| {
            cell.get_or_init(|| {
                // SAFETY: a standard COM object with no aggregation.
                let automation: IUIAutomation =
                    unsafe { CoCreateInstance(&CUIAutomation8, None, CLSCTX_INPROC_SERVER).ok()? };
                // A hung program must not stall us for the default 20 seconds.
                if let Ok(timeouts) = automation.cast::<IUIAutomation2>() {
                    // SAFETY: plain values.
                    unsafe {
                        let _ = timeouts.SetConnectionTimeout(1000);
                        let _ = timeouts.SetTransactionTimeout(1000);
                    }
                }
                Some(automation)
            })
            .clone()
        })
    }

    /// What kind of place has the keyboard in `window`.
    pub fn classify(window: isize, ignore: &[String]) -> Field {
        // SAFETY: a COM call on a valid object.
        let element =
            automation().and_then(|automation| unsafe { automation.GetFocusedElement() }.ok());
        let is_password = element.as_ref().and_then(|element| {
            // SAFETY: as above.
            let answer = unsafe { element.CurrentIsPassword() };
            Some(answer.ok()?.as_bool())
        });
        let element_class = element
            // SAFETY: as above.
            .and_then(|element| unsafe { element.CurrentClassName() }.ok())
            .map(|class| class.display().to_string())
            .unwrap_or_default();
        field_for(
            &util::class_of(window),
            &element_class,
            &util::exe_of(window),
            is_password,
            ignore,
        )
    }
}

#[cfg(windows)]
pub use sys::automation;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_hook_is_dead_when_input_is_much_newer_than_anything_seen() {
        assert!(!hook_is_dead(10_000, 10_000));
        assert!(!hook_is_dead(12_000, 10_000));
        assert!(hook_is_dead(12_001, 10_000));
        assert!(!hook_is_dead(10_000, 10_500), "seen after the last input");
    }

    #[test]
    fn tick_counts_wrap_around() {
        assert!(!hook_is_dead(500, u32::MAX - 500));
        assert!(hook_is_dead(3_000, u32::MAX - 500));
        assert!(!hook_is_dead(u32::MAX - 500, 500));
    }
}
