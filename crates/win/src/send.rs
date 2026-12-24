//! Working out which keystrokes to send, and sending them.

use qallap_core::engine::Replacement;
use qallap_core::keys::{KeyInput, scan};

pub const VK_BACK: u16 = 0x08;
pub const VK_RETURN: u16 = 0x0D;
pub const VK_PAUSE: u16 = 0x13;
pub const VK_CONTROL: u16 = 0x11;
pub const VK_INSERT: u16 = 0x2D;
pub const VK_NUMLOCK: u16 = 0x90;
pub const VK_LSHIFT: u16 = 0xA0;
/// A key no program uses.
pub const VK_MASK: u16 = 0xE8;

/// The most characters sent before it looks again whether to go on.
const PIECE: usize = 100;

/// One event to send.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Out {
    /// A key: by virtual key code, or by scan code when `vk` is 0.
    Key {
        vk: u16,
        scan: u16,
        extended: bool,
        down: bool,
    },
    /// One UTF-16 unit, typed whatever the layout.
    Unit { unit: u16, down: bool },
}

fn tap(out: &mut Vec<Out>, vk: u16) {
    out.extend([true, false].map(|down| Out::Key {
        vk,
        scan: 0,
        extended: false,
        down,
    }));
}

/// Backspaces over the old text, then types the new, all in one.
#[cfg(test)]
fn plan_replace(replacement: &Replacement) -> Vec<Out> {
    let mut out = Vec::new();
    for _ in 0..replacement.erase {
        tap(&mut out, VK_BACK);
    }
    for c in replacement.text.chars() {
        type_char(&mut out, c);
    }
    out
}

fn type_char(out: &mut Vec<Out>, c: char) {
    if c == '\n' {
        // Shift+Enter: a new line that does not send a chat message.
        let shift = |down| Out::Key {
            vk: VK_LSHIFT,
            scan: 0,
            extended: false,
            down,
        };
        out.push(shift(true));
        tap(out, VK_RETURN);
        out.push(shift(false));
        return;
    }
    let mut units = [0u16; 2];
    for &mut unit in c.encode_utf16(&mut units) {
        out.extend([true, false].map(|down| Out::Unit { unit, down }));
    }
}

/// Tapped while Alt is held as far as Windows can tell, so that letting go of
/// it opens no menu, and of Alt+Shift switches no layout.
pub fn plan_mask() -> [Out; 2] {
    [true, false].map(|down| Out::Key {
        vk: VK_MASK,
        scan: 0,
        extended: false,
        down,
    })
}

/// Backspaces over the old text, then types the new, after letting go of
/// `lift`, in pieces: the typist can stop between two of them. Nothing lifted
/// is pressed again here.
pub fn plan_paste(lift: &[KeyInput], replacement: &Replacement) -> Vec<Vec<Out>> {
    let mut pieces = Vec::new();
    if !lift.is_empty() {
        pieces.push(plan_lift(lift));
    }
    // Each step is one Backspace or one character, so none is split.
    let steps: Vec<Option<char>> = std::iter::repeat_n(None, replacement.erase)
        .chain(replacement.text.chars().map(Some))
        .collect();
    pieces.extend(steps.chunks(PIECE).map(|chunk| {
        let mut out = Vec::new();
        for step in chunk {
            match step {
                Some(c) => type_char(&mut out, *c),
                None => tap(&mut out, VK_BACK),
            }
        }
        out
    }));
    pieces
}

/// Lets go of held keys, with a key in front so that no menu opens.
pub fn plan_lift(lift: &[KeyInput]) -> Vec<Out> {
    if lift.is_empty() {
        return Vec::new();
    }
    let mut out = plan_mask().to_vec();
    out.extend(plan_replay(lift));
    out
}

/// The held keys, to be sent as they were pressed.
pub fn plan_replay(keys: &[KeyInput]) -> Vec<Out> {
    keys.iter()
        .filter(|k| k.scan != scan::ALTGR_CTRL)
        .map(|k| {
            let shift = k.scan == scan::LSHIFT || k.scan == scan::RSHIFT;
            // Pause and Num Lock share a scan code, so they go by key code.
            let vk = match (k.scan, k.extended) {
                (0x45, false) => VK_PAUSE,
                (0x45, true) => VK_NUMLOCK,
                _ => 0,
            };
            Out::Key {
                vk,
                scan: k.scan & 0xFF,
                extended: k.extended && !shift,
                down: k.down,
            }
        })
        .collect()
}

/// Marks keys we type ourselves; the hook ignores them.
pub const TAG_OWN: usize = 0x5141_4C31;
/// Marks held keys sent on; the engine sees them and they are not held again.
pub const TAG_REPLAY: usize = 0x5141_4C32;

/// Ctrl+Insert: copy.
pub fn plan_copy() -> [Out; 4] {
    let key = |vk, extended, down| Out::Key {
        vk,
        scan: 0,
        extended,
        down,
    };
    [
        key(VK_CONTROL, false, true),
        key(VK_INSERT, true, true),
        key(VK_INSERT, true, false),
        key(VK_CONTROL, false, false),
    ]
}

#[cfg(windows)]
pub fn replay(keys: &[KeyInput]) {
    send(&plan_replay(keys), TAG_REPLAY);
}

/// Sends the events as one batch. A long text is sent as several, so that it
/// can be stopped part-way.
#[cfg(windows)]
pub fn send(out: &[Out], tag: usize) {
    use windows::Win32::UI::Input::KeyboardAndMouse::{
        INPUT, INPUT_0, INPUT_KEYBOARD, KEYBD_EVENT_FLAGS, KEYBDINPUT, KEYEVENTF_EXTENDEDKEY,
        KEYEVENTF_KEYUP, KEYEVENTF_SCANCODE, KEYEVENTF_UNICODE, MAPVK_VK_TO_VSC, MapVirtualKeyW,
        SendInput, VIRTUAL_KEY,
    };

    let inputs: Vec<INPUT> = out
        .iter()
        .map(|&event| {
            let (vk, scan, mut flags, down) = match event {
                Out::Unit { unit, down } => (0, unit, KEYEVENTF_UNICODE, down),
                Out::Key {
                    vk: 0,
                    scan,
                    extended,
                    down,
                } => {
                    let ext = if extended {
                        KEYEVENTF_EXTENDEDKEY
                    } else {
                        KEYBD_EVENT_FLAGS(0)
                    };
                    (0, scan, KEYEVENTF_SCANCODE | ext, down)
                }
                Out::Key {
                    vk, extended, down, ..
                } => {
                    // Some programs read the scan code even for named keys.
                    // SAFETY: no pointers are involved.
                    let scan = unsafe { MapVirtualKeyW(u32::from(vk), MAPVK_VK_TO_VSC) } as u16;
                    let ext = if extended {
                        KEYEVENTF_EXTENDEDKEY
                    } else {
                        KEYBD_EVENT_FLAGS(0)
                    };
                    (vk, scan, ext, down)
                }
            };
            if !down {
                flags |= KEYEVENTF_KEYUP;
            }
            INPUT {
                r#type: INPUT_KEYBOARD,
                Anonymous: INPUT_0 {
                    ki: KEYBDINPUT {
                        wVk: VIRTUAL_KEY(vk),
                        wScan: scan,
                        dwFlags: flags,
                        time: 0,
                        dwExtraInfo: tag,
                    },
                },
            }
        })
        .collect();
    if !inputs.is_empty() {
        // SAFETY: `inputs` is a valid array and the size is that of its items.
        // Failure means an administrator window has the keyboard; there is
        // nothing to do about it.
        unsafe { SendInput(&inputs, size_of::<INPUT>() as i32) };
    }
}

#[cfg(test)]
mod tests {
    use qallap_core::engine::Replacement;
    use qallap_core::keys::KeyInput;

    use super::*;

    fn replacement(erase: usize, text: &str) -> Replacement {
        Replacement {
            erase,
            text: text.to_owned(),
            was: String::new(),
            layout: None,
        }
    }

    fn vk(vk: u16, down: bool) -> Out {
        let scan = 0;
        Out::Key {
            vk,
            scan,
            extended: false,
            down,
        }
    }

    fn units(out: &[Out]) -> Vec<(u16, bool)> {
        out.iter()
            .filter_map(|o| match *o {
                Out::Unit { unit, down } => Some((unit, down)),
                Out::Key { .. } => None,
            })
            .collect()
    }

    #[test]
    fn erases_then_types_each_character() {
        let out = plan_replace(&replacement(2, "لا"));
        let mut expected = Vec::new();
        for _ in 0..2 {
            expected.extend([vk(VK_BACK, true), vk(VK_BACK, false)]);
        }
        for unit in [0x0644, 0x0627] {
            expected.extend([true, false].map(|down| Out::Unit { unit, down }));
        }
        assert_eq!(out, expected);
    }

    fn lifted() -> [KeyInput; 2] {
        [key(0x38, false, false), key(0x1D, false, false)]
    }

    #[test]
    fn a_paste_lets_go_first_and_presses_nothing_back() {
        let pieces = plan_paste(&lifted(), &replacement(1, "a"));
        let mask = plan_mask();
        assert_eq!(&pieces[0][..2], mask);
        assert_eq!(pieces[0][2..], plan_replay(&lifted()));
        let after: Vec<Out> = pieces[1..].concat();
        assert_eq!(after, plan_replace(&replacement(1, "a")));
    }

    #[test]
    fn a_paste_with_nothing_held_has_no_first_piece() {
        let pieces = plan_paste(&[], &replacement(0, "a"));
        assert_eq!(pieces, [plan_replace(&replacement(0, "a"))]);
    }

    /// So that a click can stop a long item part-way.
    #[test]
    fn a_long_paste_is_sent_in_pieces_of_100_characters() {
        let text = format!("{}\n\u{1F642}", "x".repeat(228));
        let whole = replacement(150, &text);
        let pieces = plan_paste(&[], &whole);
        assert_eq!(pieces.len(), 4, "150 erased and 230 typed");
        assert_eq!(pieces.concat(), plan_replace(&whole));
        for piece in &pieces {
            // A character is never split between two pieces.
            let downs = piece
                .iter()
                .filter(|o| matches!(o, Out::Unit { down: true, .. }));
            assert!(downs.count() <= 101);
            assert!(piece.len() <= 4 * 100);
        }
        assert_eq!(
            pieces[1].len(),
            200,
            "50 Backspaces and 50 characters, down and up"
        );
    }

    /// A bare Enter would send a half-written chat message.
    #[test]
    fn a_line_break_is_shift_enter() {
        let out = plan_replace(&replacement(0, "a\nb"));
        let expected = [
            vk(VK_LSHIFT, true),
            vk(VK_RETURN, true),
            vk(VK_RETURN, false),
            vk(VK_LSHIFT, false),
        ];
        assert_eq!(&out[2..6], expected);
        assert_eq!(out.len(), 8);
    }

    #[test]
    fn characters_beyond_the_basic_plane_use_two_units() {
        let out = plan_replace(&replacement(0, "\u{1F642}"));
        assert_eq!(
            units(&out),
            [
                (0xD83D, true),
                (0xD83D, false),
                (0xDE42, true),
                (0xDE42, false)
            ]
        );
    }

    fn key(scan: u16, extended: bool, down: bool) -> KeyInput {
        KeyInput {
            scan,
            extended,
            down,
            ..KeyInput::default()
        }
    }

    #[test]
    fn held_keys_are_replayed_by_scan_code() {
        let out = plan_replay(&[key(0x1E, false, true), key(0x1D, true, false)]);
        let by_scan = |scan, extended, down| Out::Key {
            vk: 0,
            scan,
            extended,
            down,
        };
        assert_eq!(
            out,
            [by_scan(0x1E, false, true), by_scan(0x1D, true, false)]
        );
    }

    #[test]
    fn pause_num_lock_and_right_shift_are_replayed_correctly() {
        let out = plan_replay(&[
            key(0x45, false, true),
            key(0x45, true, true),
            key(0x36, true, true),
            key(0x21D, false, true), // Windows adds AltGr's Ctrl itself
        ]);
        let expected = [
            Out::Key {
                vk: VK_PAUSE,
                scan: 0x45,
                extended: false,
                down: true,
            },
            Out::Key {
                vk: VK_NUMLOCK,
                scan: 0x45,
                extended: true,
                down: true,
            },
            Out::Key {
                vk: 0,
                scan: 0x36,
                extended: false,
                down: true,
            },
        ];
        assert_eq!(out, expected);
    }
}
