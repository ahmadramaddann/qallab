//! The keyboard layouts Windows has, what their keys type, and switching.

use qallap_core::engine::LayoutId;

/// The two layouts to convert between: the preferred two if both are
/// installed, else the first two. A single layout is paired with itself.
pub fn choose_pair(
    installed: &[LayoutId],
    preferred: Option<(LayoutId, LayoutId)>,
) -> Option<(LayoutId, LayoutId)> {
    if let Some((a, b)) = preferred
        && a != b
        && installed.contains(&a)
        && installed.contains(&b)
    {
        return Some((a, b));
    }
    let first = *installed.first()?;
    Some((first, installed.get(1).copied().unwrap_or(first)))
}

#[cfg(all(test, windows))]
pub use sys::build_table;
#[cfg(windows)]
pub use sys::{current, installed, pick_pair, switch_to};

#[cfg(windows)]
mod sys {
    use qallap_core::engine::{LayoutId, Layouts};
    use qallap_core::keys::{Stroke, TYPING_SCANS};
    use qallap_core::table::KeyTable;
    use windows::Win32::Foundation::{LPARAM, WPARAM};
    use windows::Win32::UI::Input::Ime::ImmGetDefaultIMEWnd;
    use windows::Win32::UI::Input::KeyboardAndMouse::{
        ACTIVATE_KEYBOARD_LAYOUT_FLAGS, ActivateKeyboardLayout, GetKeyboardLayout,
        GetKeyboardLayoutList, GetKeyboardLayoutNameW, HKL, MAPVK_VSC_TO_VK_EX, MapVirtualKeyExW,
        ToUnicodeEx, VK_CAPITAL, VK_CONTROL, VK_LCONTROL, VK_MENU, VK_RMENU, VK_SHIFT,
    };
    use windows::Win32::UI::WindowsAndMessaging::{PostMessageW, WM_INPUTLANGCHANGEREQUEST};

    use super::choose_pair;
    use crate::util;

    fn hkl(id: LayoutId) -> HKL {
        HKL(id.0 as usize as *mut core::ffi::c_void)
    }

    fn id(layout: HKL) -> LayoutId {
        LayoutId(layout.0 as usize as u64)
    }

    /// The layouts of this Windows session.
    pub fn installed() -> Vec<LayoutId> {
        // SAFETY: first call asks for the count, the second fills that many.
        unsafe {
            let count = GetKeyboardLayoutList(None).max(0) as usize;
            let mut list = vec![HKL::default(); count];
            let filled = GetKeyboardLayoutList(Some(&mut list)).max(0) as usize;
            list.truncate(filled);
            list.into_iter().map(id).collect()
        }
    }

    /// What every typing key produces in this layout, asked of Windows.
    pub fn build_table(layout: LayoutId) -> KeyTable {
        let mut table = KeyTable::new();
        for &scan in TYPING_SCANS {
            // SAFETY: no pointers are involved.
            let vk =
                unsafe { MapVirtualKeyExW(u32::from(scan), MAPVK_VSC_TO_VK_EX, Some(hkl(layout))) };
            if vk == 0 {
                continue;
            }
            for bits in 0..8u8 {
                let stroke = Stroke {
                    scan,
                    shift: bits & 1 != 0,
                    caps: bits & 2 != 0,
                    altgr: bits & 4 != 0,
                };
                let mut state = [0u8; 256];
                if stroke.shift {
                    state[usize::from(VK_SHIFT.0)] = 0x80;
                }
                if stroke.caps {
                    state[usize::from(VK_CAPITAL.0)] = 0x01;
                }
                if stroke.altgr {
                    for key in [VK_CONTROL, VK_LCONTROL, VK_MENU, VK_RMENU] {
                        state[usize::from(key.0)] = 0x80;
                    }
                }
                let mut out = [0u16; 16];
                // Flag 4 leaves the keyboard state of Windows alone, so dead
                // keys asked about here do not affect what is being typed.
                // SAFETY: both arrays are valid for their lengths.
                let written = unsafe {
                    ToUnicodeEx(vk, u32::from(scan), &state, &mut out, 4, Some(hkl(layout)))
                };
                if written < 0 {
                    table.set_dead(stroke);
                } else if written > 0 {
                    let text = String::from_utf16_lossy(&out[..written as usize]);
                    if !text.chars().any(char::is_control) {
                        table.set(stroke, &text);
                    }
                }
            }
        }
        table
    }

    /// The layout of whatever is being typed into.
    pub fn current() -> Option<LayoutId> {
        let foreground = util::foreground();
        if foreground == 0 {
            return None;
        }
        // A console window's own thread reports the wrong layout; its input
        // method window reports the right one.
        let target = if util::class_of(foreground) == "ConsoleWindowClass" {
            // SAFETY: an invalid handle just gives a null window.
            unsafe { ImmGetDefaultIMEWnd(util::handle(foreground)).0 as isize }
        } else {
            util::focused_window()
        };
        let thread = util::thread_of(target);
        if thread == 0 {
            return None;
        }
        // SAFETY: no pointers are involved.
        let layout = unsafe { GetKeyboardLayout(thread) };
        (!layout.is_invalid()).then(|| id(layout))
    }

    /// Asks the focused window to change its layout.
    pub fn switch_to(layout: LayoutId) {
        let window = util::focused_window();
        // SAFETY: the message carries only the layout handle.
        let _ = unsafe {
            PostMessageW(
                Some(util::handle(window)),
                WM_INPUTLANGCHANGEREQUEST,
                WPARAM(0),
                LPARAM(layout.0 as usize as isize),
            )
        };
    }

    /// The layout's registry name, such as `00000401`.
    fn klid(layout: LayoutId) -> Option<String> {
        let flags = ACTIVATE_KEYBOARD_LAYOUT_FLAGS(0);
        // Activating affects only this thread, and is undone at once.
        // SAFETY: the buffer is the size the call requires.
        unsafe {
            let previous = ActivateKeyboardLayout(hkl(layout), flags).ok()?;
            let mut name = [0u16; 9];
            let read = GetKeyboardLayoutNameW(&mut name);
            let _ = ActivateKeyboardLayout(previous, flags);
            read.ok()?;
            Some(String::from_utf16_lossy(&name[..8]))
        }
    }

    /// The two layouts to convert between, with their key tables.
    pub fn pick_pair(
        installed: &[LayoutId],
        preferred: Option<&(String, String)>,
    ) -> Option<Layouts> {
        let find = |name: &str| {
            installed
                .iter()
                .copied()
                .find(|&layout| klid(layout).is_some_and(|k| k.eq_ignore_ascii_case(name)))
        };
        let preferred = preferred.and_then(|(a, b)| Some((find(a)?, find(b)?)));
        let (a, b) = choose_pair(installed, preferred)?;
        Some(Layouts {
            a: (a, build_table(a)),
            b: (b, build_table(b)),
        })
    }
}

/// The letter on the tray icon for the layout being typed in; `last` when
/// Windows will not say.
pub fn glyph(layout: Option<LayoutId>, last: char) -> char {
    match layout {
        // The low ten bits of a layout id are its language; 1 is Arabic.
        Some(layout) if layout.0 & 0x3FF == 0x01 => 'ق',
        Some(_) => 'Q',
        None => last,
    }
}

/// How solid the pixel at `x`, `y` of a filled circle of width `size` is.
pub fn circle_alpha(x: i32, y: i32, size: i32) -> u32 {
    // In half pixels, so that the centre is a whole number.
    let (dx, dy) = (2 * x + 1 - size, 2 * y + 1 - size);
    let outside = f64::from(dx * dx + dy * dy).sqrt() - f64::from(size);
    ((0.5 - outside / 2.0).clamp(0.0, 1.0) * 255.0) as u32
}

/// The colour, as 0x00RRGGBB, at `x`, `y` of the badge of width `size`: the
/// program icon's blue to teal from corner to corner, or grey when paused.
pub fn badge_colour(x: i32, y: i32, size: i32, paused: bool) -> u32 {
    const BLUE: [f64; 3] = [40.0, 97.0, 236.0];
    const TEAL: [f64; 3] = [10.0, 165.0, 149.0];
    if paused {
        return 0x0080_8080;
    }
    // From the top left corner to the bottom right one; both ends stay plain.
    let along = f64::from(x + y + 1) / f64::from(2 * size);
    let mix = ((along - 0.08) / 0.84).clamp(0.0, 1.0);
    BLUE.iter().zip(TEAL).fold(0, |colour, (&from, to)| {
        (colour << 8) | (from + (to - from) * mix).round() as u32
    })
}

#[cfg(test)]
mod tests {
    use qallap_core::engine::LayoutId;

    use super::*;

    const A: LayoutId = LayoutId(1);
    const B: LayoutId = LayoutId(2);
    const C: LayoutId = LayoutId(3);

    #[test]
    fn the_icon_is_a_circle() {
        assert_eq!(circle_alpha(16, 16, 32), 255);
        assert_eq!(circle_alpha(0, 0, 32), 0);
        assert_eq!(circle_alpha(31, 31, 32), 0);
        assert!(circle_alpha(16, 0, 32) > 200);
    }

    #[test]
    fn the_badge_runs_from_blue_to_teal() {
        assert_eq!(badge_colour(0, 0, 32, false), 0x0028_61EC);
        assert_eq!(badge_colour(31, 31, 32, false), 0x000A_A595);
        assert_eq!(badge_colour(31, 31, 32, true), 0x0080_8080);
    }

    #[test]
    fn the_program_icon_is_the_brand_icon() {
        assert_eq!(
            include_str!("../assets/qallap.svg").trim(),
            include_str!("../../../docs/brand/icon.svg").trim()
        );
    }

    #[test]
    fn the_badge_colours_are_the_brand_colours() {
        let tokens = include_str!("../../../docs/brand/tokens.json");
        for corner in [0, 31] {
            let colour = format!("\"#{:06X}\"", badge_colour(corner, corner, 32, false));
            assert!(tokens.contains(&colour), "{colour}");
        }
    }

    #[test]
    fn the_icon_letter_follows_the_layout() {
        assert_eq!(glyph(Some(LayoutId(0x0401_0401)), 'Q'), 'ق');
        assert_eq!(glyph(Some(LayoutId(0x3801_3801)), 'Q'), 'ق');
        assert_eq!(glyph(Some(LayoutId(0x0409_0409)), 'ق'), 'Q');
        assert_eq!(glyph(None, 'ق'), 'ق');
    }

    #[test]
    fn the_first_two_are_the_pair() {
        assert_eq!(choose_pair(&[A, B, C], None), Some((A, B)));
    }

    #[test]
    fn named_layouts_win_when_both_are_installed() {
        assert_eq!(choose_pair(&[A, B, C], Some((C, A))), Some((C, A)));
        assert_eq!(choose_pair(&[A, B], Some((C, A))), Some((A, B)));
        assert_eq!(choose_pair(&[A, B], Some((B, B))), Some((A, B)));
    }

    /// Conversion then changes nothing, while shortcuts still work.
    #[test]
    fn one_layout_is_paired_with_itself() {
        assert_eq!(choose_pair(&[A], None), Some((A, A)));
        assert_eq!(choose_pair(&[], None), None);
    }

    /// The hand-written test tables must match what Windows really does.
    #[cfg(windows)]
    mod real {
        use qallap_core::engine::LayoutId;
        use qallap_core::table::KeyOut;
        use windows::Win32::UI::Input::KeyboardAndMouse::{KLF_NOTELLSHELL, LoadKeyboardLayoutW};
        use windows::core::HSTRING;

        use super::super::build_table;
        use crate::fixtures;

        fn load(klid: &str) -> LayoutId {
            // SAFETY: the string outlives the call.
            let layout = unsafe { LoadKeyboardLayoutW(&HSTRING::from(klid), KLF_NOTELLSHELL) }
                .expect("the layout loads");
            LayoutId(layout.0 as usize as u64)
        }

        #[test]
        fn tables_match_the_fixtures() {
            for (klid, expected) in [
                ("00000409", fixtures::us()),
                ("00000401", fixtures::arabic101()),
            ] {
                let actual = build_table(load(klid));
                for scan in [0x02..=0x0D, 0x10..=0x1B, 0x1E..=0x29, 0x2B..=0x35]
                    .into_iter()
                    .flatten()
                {
                    let stroke = fixtures::stroke(scan);
                    assert_eq!(actual.get(stroke), expected.get(stroke), "{klid} {scan:#x}");
                }
            }
        }

        #[test]
        fn the_other_arabic_layouts_have_lam_alef() {
            for klid in ["00010401", "00020401"] {
                let table = build_table(load(klid));
                let (stroke, length) = table.stroke_for("لا").expect("a lam-alef key");
                assert_eq!(length, "لا".len(), "{klid}");
                assert_eq!(table.get(stroke), KeyOut::Text("لا"), "{klid}");
            }
        }
    }
}
