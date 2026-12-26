//! What has the keyboard, and whether our hooks still hear it.

/// Whether Windows has had input much newer than anything our hooks saw, which
/// means Windows has removed them. Times are Windows tick counts, which wrap.
pub fn hook_is_dead(last_input_ms: u32, last_seen_ms: u32) -> bool {
    last_input_ms.wrapping_sub(last_seen_ms).cast_signed() > 2_000
}

/// What the focused element said about being a password field.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Password {
    Is(bool),
    /// The program is busy: it may yet answer.
    TimedOut,
    /// It does not say, or cannot be asked.
    NotSaid,
}

/// How long to wait before asking again, after `attempts` earlier repeats.
/// Only a late answer is asked for again: programs that always fail would
/// switch Qallap off at every click.
pub fn retry_after(answer: Password, attempts: u32) -> Option<u64> {
    match (answer, attempts) {
        (Password::TimedOut, 0) => Some(300),
        (Password::TimedOut, 1) => Some(600),
        _ => None,
    }
}

/// Whether an ordinary Windows edit box hides what is typed. This needs no
/// answer from the program.
pub fn has_password_style(class: &str, style: u32) -> bool {
    const ES_PASSWORD: u32 = 0x20;
    let class = class.to_ascii_lowercase();
    let edit = class == "edit" || class.starts_with("richedit") || class.contains(".edit.");
    edit && style & ES_PASSWORD != 0
}

#[cfg(windows)]
pub use sys::classify;

#[cfg(windows)]
mod sys {
    use std::cell::RefCell;

    use qallap_core::engine::Field;
    use qallap_core::field::{field_for, names_a_password};
    use windows::Win32::System::Com::{CLSCTX_INPROC_SERVER, CoCreateInstance};
    use windows::Win32::UI::Accessibility::{
        CUIAutomation8, IUIAutomation, IUIAutomation2, IUIAutomationElement,
        UIA_ComboBoxControlTypeId, UIA_E_TIMEOUT, UIA_EditControlTypeId,
    };
    use windows::Win32::UI::WindowsAndMessaging::{GWL_STYLE, GetWindowLongW};
    use windows::core::{HRESULT, Interface};

    use super::{Password, has_password_style};
    use crate::util;

    thread_local! {
        static AUTOMATION: RefCell<Option<IUIAutomation>> = const { RefCell::new(None) };
        static PASSWORDS: RefCell<Vec<IUIAutomationElement>> = const { RefCell::new(Vec::new()) };
    }

    /// Password boxes met lately that are remembered.
    const REMEMBERED: usize = 16;

    /// Whether `element` holds a password although it may not say so now: the
    /// eye button that shows the letters turns it into an ordinary box. Asks
    /// for its label and identifier, never for what is in it.
    ///
    /// # Safety
    /// COM must be initialised on this thread.
    unsafe fn holds_password(
        automation: &IUIAutomation,
        element: &IUIAutomationElement,
        says_so: bool,
    ) -> bool {
        PASSWORDS.with_borrow_mut(|seen| {
            // SAFETY: COM calls on valid objects.
            let known = seen.iter().any(|old| unsafe {
                automation
                    .CompareElements(old, element)
                    .is_ok_and(|same| same.as_bool())
            });
            if says_so && !known {
                if seen.len() == REMEMBERED {
                    seen.remove(0);
                }
                seen.push(element.clone());
            }
            if says_so || known {
                return true;
            }
            // Only one-line boxes: a document is named after its title.
            // SAFETY: COM calls on a valid element.
            unsafe {
                element.CurrentControlType().is_ok_and(|kind| {
                    kind == UIA_EditControlTypeId || kind == UIA_ComboBoxControlTypeId
                }) && names_a_password(
                    &element
                        .CurrentName()
                        .map(|text| text.display().to_string())
                        .unwrap_or_default(),
                    &element
                        .CurrentAutomationId()
                        .map(|text| text.display().to_string())
                        .unwrap_or_default(),
                )
            }
        })
    }

    /// Windows accessibility, for this thread. COM must be initialised. A
    /// failure to start is not remembered, so it is tried again next time.
    pub fn automation() -> Option<IUIAutomation> {
        AUTOMATION.with(|cell| {
            if cell.borrow().is_none() {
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
                *cell.borrow_mut() = Some(automation);
            }
            cell.borrow().clone()
        })
    }

    fn timed_out(error: &windows::core::Error) -> Password {
        if error.code() == HRESULT(UIA_E_TIMEOUT.cast_signed()) {
            Password::TimedOut
        } else {
            Password::NotSaid
        }
    }

    /// What kind of place has the keyboard in `window`, and what was said about
    /// it being a password field.
    pub fn classify(window: isize, ignore: &[String]) -> (Field, Password) {
        let mut element_class = String::new();
        let mut password = Password::NotSaid;
        if let Some(automation) = automation() {
            // SAFETY: COM calls on valid objects.
            unsafe {
                match automation.GetFocusedElement() {
                    Ok(element) => {
                        password = match element.CurrentIsPassword() {
                            Ok(answer) => Password::Is(answer.as_bool()),
                            Err(error) => timed_out(&error),
                        };
                        let says_so = password == Password::Is(true);
                        if holds_password(&automation, &element, says_so) {
                            password = Password::Is(true);
                        }
                        if let Ok(class) = element.CurrentClassName() {
                            element_class = class.display().to_string();
                        }
                    }
                    Err(error) => password = timed_out(&error),
                }
            }
        }
        let focused = util::focused_window();
        // SAFETY: an invalid handle just gives 0.
        let style = unsafe { GetWindowLongW(util::handle(focused), GWL_STYLE) };
        if has_password_style(&util::class_of(focused), style.cast_unsigned()) {
            password = Password::Is(true);
        }
        let is_password = match password {
            Password::Is(answer) => Some(answer),
            Password::TimedOut | Password::NotSaid => None,
        };
        let field = field_for(
            &util::class_of(window),
            &element_class,
            &util::exe_of(window),
            is_password,
            ignore,
        );
        (field, password)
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
    fn only_a_late_answer_is_asked_for_again_and_only_twice() {
        assert!(retry_after(Password::TimedOut, 0).is_some());
        assert!(retry_after(Password::TimedOut, 1).is_some());
        assert_eq!(retry_after(Password::TimedOut, 2), None);
        for answer in [Password::Is(true), Password::Is(false), Password::NotSaid] {
            assert_eq!(retry_after(answer, 0), None);
        }
    }

    #[test]
    fn an_edit_box_with_the_password_style_is_one() {
        for class in ["Edit", "EDIT", "RichEdit50W", "WindowsForms10.EDIT.app.0.1"] {
            assert!(has_password_style(class, 0x5001_00A0), "{class}");
            assert!(!has_password_style(class, 0x5001_0080), "{class}");
        }
        // The same bit means something else in other controls.
        assert!(!has_password_style("Button", 0x20));
    }

    #[test]
    fn tick_counts_wrap_around() {
        assert!(!hook_is_dead(500, u32::MAX - 500));
        assert!(hook_is_dead(3_000, u32::MAX - 500));
        assert!(!hook_is_dead(u32::MAX - 500, 500));
    }
}
