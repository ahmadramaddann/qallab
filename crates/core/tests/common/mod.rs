//! US and Arabic 101 fixtures shared by the tests.
#![allow(dead_code)]

use qallab_core::keys::Stroke;
use qallab_core::table::KeyTable;

/// Scan codes of the printable keys, in the same order as the strings below.
const ROWS: [&[u16]; 4] = [
    &[
        0x29, 0x02, 0x03, 0x04, 0x05, 0x06, 0x07, 0x08, 0x09, 0x0A, 0x0B, 0x0C, 0x0D,
    ],
    &[
        0x10, 0x11, 0x12, 0x13, 0x14, 0x15, 0x16, 0x17, 0x18, 0x19, 0x1A, 0x1B, 0x2B,
    ],
    &[
        0x1E, 0x1F, 0x20, 0x21, 0x22, 0x23, 0x24, 0x25, 0x26, 0x27, 0x28,
    ],
    &[0x2C, 0x2D, 0x2E, 0x2F, 0x30, 0x31, 0x32, 0x33, 0x34, 0x35],
];

const US_PLAIN: [&str; 4] = [
    "`1234567890-=",
    "qwertyuiop[]\\",
    "asdfghjkl;'",
    "zxcvbnm,./",
];
const US_SHIFT: [&str; 4] = [
    "~!@#$%^&*()_+",
    "QWERTYUIOP{}|",
    "ASDFGHJKL:\"",
    "ZXCVBNM<>?",
];

const AR_PLAIN: [&[&str]; 4] = [
    &[
        "ذ", "1", "2", "3", "4", "5", "6", "7", "8", "9", "0", "-", "=",
    ],
    &[
        "ض", "ص", "ث", "ق", "ف", "غ", "ع", "ه", "خ", "ح", "ج", "د", "\\",
    ],
    &["ش", "س", "ي", "ب", "ل", "ا", "ت", "ن", "م", "ك", "ط"],
    &["ئ", "ء", "ؤ", "ر", "لا", "ى", "ة", "و", "ز", "ظ"],
];
const AR_SHIFT: [&[&str]; 4] = [
    &[
        "\u{651}", "!", "@", "#", "$", "%", "^", "&", "*", ")", "(", "_", "+",
    ],
    &[
        "\u{64E}", "\u{64B}", "\u{64F}", "\u{64C}", "لإ", "إ", "‘", "÷", "×", "؛", "<", ">", "|",
    ],
    &[
        "\u{650}", "\u{64D}", "]", "[", "لأ", "أ", "ـ", "،", "/", ":", "\"",
    ],
    &["~", "\u{652}", "}", "{", "لآ", "آ", "’", ",", ".", "؟"],
];

pub fn stroke(scan: u16) -> Stroke {
    Stroke {
        scan,
        ..Stroke::default()
    }
}

pub fn shifted(scan: u16) -> Stroke {
    Stroke {
        scan,
        shift: true,
        ..Stroke::default()
    }
}

fn common(table: &mut KeyTable) {
    table.set(stroke(0x39), " ");
    table.set(shifted(0x39), " ");
    table.set(stroke(0x56), "\\");
    table.set(
        Stroke {
            scan: 0x12,
            altgr: true,
            ..Stroke::default()
        },
        "€",
    );
}

pub fn us() -> KeyTable {
    let mut table = KeyTable::new();
    for (row, chars) in ROWS.iter().zip(US_PLAIN) {
        for (&scan, c) in row.iter().zip(chars.chars()) {
            table.set(stroke(scan), &c.to_string());
        }
    }
    for (row, chars) in ROWS.iter().zip(US_SHIFT) {
        for (&scan, c) in row.iter().zip(chars.chars()) {
            table.set(shifted(scan), &c.to_string());
        }
    }
    common(&mut table);
    table
}

pub fn arabic101() -> KeyTable {
    let mut table = KeyTable::new();
    for (row, texts) in ROWS.iter().zip(AR_PLAIN) {
        for (&scan, text) in row.iter().zip(texts) {
            table.set(stroke(scan), text);
        }
    }
    for (row, texts) in ROWS.iter().zip(AR_SHIFT) {
        for (&scan, text) in row.iter().zip(texts) {
            table.set(shifted(scan), text);
        }
    }
    common(&mut table);
    table
}

// ---------------------------------------------------------------------------
// A simulated editor in front of the engine.

use qallab_core::engine::{Action, Engine, Field, LayoutId, Layouts, Options};
use qallab_core::keys::{KeyInput, scan};
use qallab_core::shortcuts::{LocalTime, Shortcut};
use qallab_core::table::KeyOut;

pub const CTRL: u16 = scan::CTRL;
pub const ALT: u16 = scan::ALT;
pub const SHIFT: u16 = scan::LSHIFT;
pub const ENTER: u16 = scan::ENTER;
pub const ESC: u16 = scan::ESC;
pub const V: u16 = 0x2F;

pub const US: LayoutId = LayoutId(0x0409);
pub const AR: LayoutId = LayoutId(0x0401);

/// 5 March 2026, 07:09.
pub fn now() -> LocalTime {
    LocalTime {
        year: 2026,
        month: 3,
        day: 5,
        hour: 7,
        minute: 9,
    }
}

pub fn layouts() -> Layouts {
    Layouts {
        a: (US, us()),
        b: (AR, arabic101()),
    }
}

/// What an editor does when the key `code` goes down with `held` keys down.
pub fn type_into(text: &mut String, held: &[u16], table: &KeyTable, code: u16) {
    let has = |m: u16| held.contains(&m);
    let altgr = has(scan::ALTGR_CTRL) && has(0x100 + scan::ALT);
    let shortcut = !altgr
        && (has(scan::CTRL)
            || has(0x100 + scan::CTRL)
            || has(scan::ALT)
            || has(0x100 + scan::LWIN));
    if shortcut {
        return;
    }
    if code == scan::BACKSPACE {
        text.pop();
        return;
    }
    if code == scan::ENTER {
        text.push('\n');
        return;
    }
    let shift = has(scan::LSHIFT) || has(scan::RSHIFT);
    let stroke = qallab_core::keys::Stroke {
        scan: code,
        shift,
        caps: false,
        altgr,
    };
    if let KeyOut::Text(typed) = table.get(stroke) {
        text.push_str(typed);
    }
}

/// An editor that receives the keys the engine watches. Keys are given as
/// codes: 0x100 to 0x1FF are extended keys, anything else is a plain scan code.
pub struct Desk {
    pub text: String,
    pub layout: LayoutId,
    pub engine: Engine,
    pub tables: Layouts,
    pub actions: Vec<Action>,
    pub shortcuts: Vec<Shortcut>,
    /// Selected text, at the end of `text`, that typing would replace.
    pub selected: Option<String>,
    /// Codes of the events the engine kept from the editor.
    pub swallowed: Vec<u16>,
    held: Vec<u16>,
    time: u64,
}

impl Desk {
    pub fn new() -> Self {
        Self::with(Options::default())
    }

    pub fn with(options: Options) -> Self {
        let mut engine = Engine::new(options, Some(layouts()));
        engine.set_layout(US);
        Self {
            text: String::new(),
            layout: US,
            engine,
            tables: layouts(),
            actions: Vec::new(),
            shortcuts: Vec::new(),
            selected: None,
            swallowed: Vec::new(),
            held: Vec::new(),
            time: 1000,
        }
    }

    /// Types the keys that carry these characters on a US keyboard.
    pub fn type_keys(&mut self, us_chars: &str) {
        let us = us();
        for c in us_chars.chars() {
            let (stroke, _) = us.stroke_for(&c.to_string()).expect("a US key");
            if stroke.shift {
                self.down(scan::LSHIFT);
            }
            self.press(stroke.scan);
            if stroke.shift {
                self.up(scan::LSHIFT);
            }
        }
    }

    /// Something is copied to the clipboard.
    pub fn copy(&mut self, text: &str) {
        self.engine.copied(text);
    }

    pub fn hold(&mut self, codes: &[u16]) {
        for &code in codes {
            self.down(code);
        }
    }

    pub fn release(&mut self, codes: &[u16]) {
        for &code in codes.iter().rev() {
            self.up(code);
        }
    }

    pub fn tap(&mut self, code: u16) {
        self.press(code);
    }

    pub fn press(&mut self, code: u16) {
        self.down(code);
        self.up(code);
    }

    pub fn chord(&mut self, modifiers: &[u16], code: u16) {
        for &m in modifiers {
            self.down(m);
        }
        self.press(code);
        for &m in modifiers.iter().rev() {
            self.up(m);
        }
    }

    pub fn double_shift(&mut self) {
        self.press(scan::LSHIFT);
        self.press(scan::LSHIFT);
    }

    pub fn ctrl_double_shift(&mut self) {
        self.down(scan::CTRL);
        self.double_shift();
        self.up(scan::CTRL);
    }

    pub fn click(&mut self) {
        self.engine.reset();
    }

    pub fn wait(&mut self, ms: u64) {
        self.time += ms;
    }

    pub fn focus(&mut self, field: Field) {
        self.engine.focus(field);
    }

    pub fn set_layout(&mut self, id: LayoutId) {
        self.layout = id;
        self.engine.set_layout(id);
    }

    pub fn down(&mut self, code: u16) {
        // The real program reads the layout on every key press.
        self.engine.set_layout(self.layout);
        self.held.push(code);
        self.event(code, true);
    }

    pub fn up(&mut self, code: u16) {
        if let Some(at) = self.held.iter().rposition(|&held| held == code) {
            self.held.remove(at);
        }
        self.event(code, false);
    }

    fn event(&mut self, code: u16, down: bool) {
        self.time += 10;
        let extended = (0x100..0x200).contains(&code);
        let key = KeyInput {
            scan: if extended { code - 0x100 } else { code },
            extended,
            down,
            caps: false,
            time_ms: self.time,
        };
        let action = self.engine.key(key);
        let consumed = self.engine.consumed();
        if consumed {
            self.swallowed.push(code);
        }
        // The editor gets the key before any replacement the engine asks for.
        if down && !consumed {
            self.editor_key(code);
        }
        if let Some(action) = action {
            self.apply(action);
        }
    }

    fn editor_key(&mut self, code: u16) {
        let table = if self.layout == self.tables.a.0 {
            &self.tables.a.1
        } else {
            &self.tables.b.1
        };
        type_into(&mut self.text, &self.held, table, code);
    }

    pub fn apply(&mut self, action: Action) {
        self.actions.push(action.clone());
        match action {
            Action::Replace(r) | Action::Paste(r) => {
                // Typing over a selection removes it first.
                if let Some(selected) = self.selected.take() {
                    self.text.truncate(self.text.len() - selected.len());
                }
                for _ in 0..r.erase {
                    assert!(self.text.pop().is_some(), "erased more than there was");
                }
                self.text.push_str(&r.text);
                if let Some(layout) = r.layout {
                    self.layout = layout;
                }
            }
            Action::Paused(_) => {}
            // With nothing selected, the test answers for itself.
            Action::ReadSelection => {
                if let Some(selected) = self.selected.clone()
                    && let Some(answer) = self.engine.selection(&selected)
                {
                    self.apply(answer);
                }
            }
            Action::Lookup(query) => {
                if let Some(answer) = self.engine.expand(query, &self.shortcuts, now()) {
                    self.apply(answer);
                }
            }
        }
    }

    /// Asserts that the gesture does nothing at all here.
    pub fn assert_no_fix(&mut self) {
        let (text, layout) = (self.text.clone(), self.layout);
        self.double_shift();
        assert_eq!((&self.text, self.layout), (&text, layout));
    }
}
