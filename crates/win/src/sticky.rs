//! Windows asks about Sticky Keys when Shift is pressed five times. Qallap can
//! turn that shortcut off, only when asked, and never Sticky Keys itself.

use std::fs;
use std::path::Path;

use qallap_core::gesture::Trigger;

/// Left in the data folder while the shortcut is off because of Qallap, so that
/// the way back is still offered after a restart.
const MARK: &str = "sticky-shortcut-off";

pub fn remembered(dir: &Path) -> bool {
    dir.join(MARK).exists()
}

/// A folder that cannot be written only means the offer lasts for this run.
pub fn remember(dir: &Path, turned_off: bool) {
    let _ = if turned_off {
        fs::write(dir.join(MARK), "")
    } else {
        fs::remove_file(dir.join(MARK))
    };
}

/// What the page offers to do.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Offer {
    Nothing,
    TurnOff,
    TurnBackOn,
}

/// `turned_off_here` says it was Qallap that turned the shortcut off.
pub fn offer(sticky_on: bool, shortcut_on: bool, trigger: Trigger, turned_off_here: bool) -> Offer {
    match (sticky_on, shortcut_on) {
        (false, false) if turned_off_here => Offer::TurnBackOn,
        (false, true) if trigger == Trigger::DoubleShift => Offer::TurnOff,
        _ => Offer::Nothing,
    }
}

#[cfg(windows)]
mod sys {
    use windows::Win32::UI::Accessibility::{SKF_HOTKEYACTIVE, SKF_STICKYKEYSON, STICKYKEYS};
    use windows::Win32::UI::WindowsAndMessaging::{
        SPI_GETSTICKYKEYS, SPI_SETSTICKYKEYS, SPIF_SENDCHANGE, SPIF_UPDATEINIFILE,
        SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS, SystemParametersInfoW,
    };

    fn get() -> Option<STICKYKEYS> {
        let mut keys = STICKYKEYS {
            cbSize: size_of::<STICKYKEYS>() as u32,
            ..Default::default()
        };
        // SAFETY: the structure and its size match the question.
        unsafe {
            SystemParametersInfoW(
                SPI_GETSTICKYKEYS,
                keys.cbSize,
                Some((&raw mut keys).cast()),
                SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS(0),
            )
        }
        .ok()
        .map(|()| keys)
    }

    /// Whether Sticky Keys is on, and whether five Shifts ask to turn it on.
    pub fn read() -> Option<(bool, bool)> {
        let flags = get()?.dwFlags;
        Some((
            flags.contains(SKF_STICKYKEYSON),
            flags.contains(SKF_HOTKEYACTIVE),
        ))
    }

    /// Turns the five-Shift shortcut on or off for this user, keeping every
    /// other choice.
    pub fn set_shortcut(on: bool) -> bool {
        let Some(mut keys) = get() else {
            return false;
        };
        if on {
            keys.dwFlags |= SKF_HOTKEYACTIVE;
        } else {
            keys.dwFlags &= !SKF_HOTKEYACTIVE;
        }
        // SAFETY: as above; Windows copies what it is given.
        unsafe {
            SystemParametersInfoW(
                SPI_SETSTICKYKEYS,
                keys.cbSize,
                Some((&raw mut keys).cast()),
                SPIF_UPDATEINIFILE | SPIF_SENDCHANGE,
            )
        }
        .is_ok()
    }
}
#[cfg(windows)]
pub use sys::{read, set_shortcut};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_was_turned_off_is_remembered_after_a_restart() {
        let dir = std::env::temp_dir().join(format!("qallap-sticky-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        assert!(!remembered(&dir));
        remember(&dir, true);
        assert!(remembered(&dir));
        remember(&dir, false);
        assert!(!remembered(&dir));
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn warns_only_for_double_shift_with_the_shortcut_on() {
        use Offer::{Nothing, TurnOff};
        assert_eq!(offer(false, true, Trigger::DoubleShift, false), TurnOff);
        assert_eq!(offer(false, true, Trigger::DoubleCtrl, false), Nothing);
        assert_eq!(offer(false, true, Trigger::Key(0x3F), false), Nothing);
        assert_eq!(offer(false, false, Trigger::DoubleShift, false), Nothing);
    }

    #[test]
    fn says_nothing_to_someone_who_uses_sticky_keys() {
        assert_eq!(
            offer(true, true, Trigger::DoubleShift, false),
            Offer::Nothing
        );
        assert_eq!(
            offer(true, false, Trigger::DoubleShift, true),
            Offer::Nothing
        );
    }

    #[test]
    fn offers_to_turn_back_on_only_what_was_turned_off_here() {
        assert_eq!(
            offer(false, false, Trigger::DoubleShift, true),
            Offer::TurnBackOn
        );
        // Turned on again from Windows: there is something to turn off again.
        assert_eq!(
            offer(false, true, Trigger::DoubleShift, true),
            Offer::TurnOff
        );
    }
}
