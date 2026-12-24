//! Linux key codes and the PC scan codes `core` uses.

/// Keys whose Linux code is not their scan code: (code, scan, extended).
const MOVED: [(u32, u16, bool); 20] = [
    (69, 0x45, true),   // Num Lock
    (96, 0x1C, true),   // keypad Enter
    (97, 0x1D, true),   // right Ctrl
    (98, 0x35, true),   // keypad /
    (99, 0x37, true),   // Print Screen
    (100, 0x38, true),  // right Alt
    (102, 0x47, true),  // Home
    (103, 0x48, true),  // Up
    (104, 0x49, true),  // Page Up
    (105, 0x4B, true),  // Left
    (106, 0x4D, true),  // Right
    (107, 0x4F, true),  // End
    (108, 0x50, true),  // Down
    (109, 0x51, true),  // Page Down
    (110, 0x52, true),  // Insert
    (111, 0x53, true),  // Delete
    (119, 0x45, false), // Pause
    (125, 0x5B, true),  // left Super
    (126, 0x5C, true),  // right Super
    (127, 0x5D, true),  // Menu
];

/// The last code that is the same as its scan code (F12).
const LAST_SAME: u32 = 0x58;

/// Added to the codes of keys a PC keyboard does not have. `core` knows none of
/// them, so they make it forget the word.
const OTHER: u32 = 0x1000;

/// The scan code of a key, and whether it is an extended one.
pub fn to_scan(code: u32) -> (u16, bool) {
    if let Some(&(_, scan, extended)) = MOVED.iter().find(|key| key.0 == code) {
        return (scan, extended);
    }
    match u16::try_from(code) {
        Ok(scan) if code <= LAST_SAME => (scan, false),
        _ => (u16::try_from(OTHER + code).unwrap_or(u16::MAX), true),
    }
}

/// The Linux code of a key that came from [`to_scan`].
pub fn to_code(scan: u16, extended: bool) -> u32 {
    if let Some(&(code, ..)) = MOVED.iter().find(|key| (key.1, key.2) == (scan, extended)) {
        return code;
    }
    let scan = u32::from(scan);
    if extended && scan >= OTHER {
        scan - OTHER
    } else {
        scan
    }
}

#[cfg(test)]
mod tests {
    use qallap_core::keys::TYPING_SCANS;

    use super::*;

    #[test]
    fn typing_keys_are_unchanged_and_the_rest_are_mapped() {
        for &scan in TYPING_SCANS {
            assert_eq!(to_scan(u32::from(scan)), (scan, false));
        }
        assert_eq!(to_scan(97), (0x1D, true)); // right Ctrl
        assert_eq!(to_scan(100), (0x38, true)); // right Alt
        assert_eq!(to_scan(125), (0x5B, true)); // Super
        assert_eq!(to_scan(105), (0x4B, true)); // Left
        assert_eq!(to_scan(69), (0x45, true)); // Num Lock
        assert_eq!(to_scan(119), (0x45, false)); // Pause
    }

    #[test]
    fn every_code_comes_back_as_itself() {
        for code in 1..=767 {
            let (scan, extended) = to_scan(code);
            assert_eq!(to_code(scan, extended), code);
        }
    }

    #[test]
    fn no_other_key_passes_for_a_modifier_or_a_typing_key() {
        for code in 128..=767 {
            let (scan, extended) = to_scan(code);
            assert!(extended && scan >= 0x100 && scan != 0x21D, "{code}");
        }
    }
}
