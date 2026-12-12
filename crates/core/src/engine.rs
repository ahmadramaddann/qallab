//! Deciding what to do with each key. Nothing here touches the computer: it
//! takes events and returns at most one action.

use std::collections::HashSet;
use std::fmt;

use crate::convert::convert_strokes;
use crate::gesture::{Gesture, Gestures, Trigger};
use crate::keys::{KeyInput, Modifier, Stroke, TYPING_SCANS, scan};
use crate::memory::Word;
use crate::table::{KeyOut, KeyTable};

/// A word untouched for this long is forgotten.
const IDLE_MS: u64 = 30_000;

/// The operating system's name for a keyboard layout.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct LayoutId(pub u64);

/// The two layouts to convert between.
#[derive(Debug, Clone)]
pub struct Layouts {
    pub a: (LayoutId, KeyTable),
    pub b: (LayoutId, KeyTable),
}

/// What kind of place is receiving the keys.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Field {
    #[default]
    Normal,
    /// Not yet known whether this is a password field.
    Pending,
    Password,
    /// A program the user asked Qallab to leave alone.
    Ignored,
    Terminal,
}

/// Erase this many characters, then type the text.
#[derive(Clone, PartialEq, Eq)]
pub struct Replacement {
    pub erase: usize,
    pub text: String,
    /// The layout to switch to afterwards.
    pub layout: Option<LayoutId>,
}

/// Typed text must never reach a log.
impl fmt::Debug for Replacement {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Replacement")
            .field("erase", &self.erase)
            .field("layout", &self.layout)
            .finish_non_exhaustive()
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Action {
    Replace(Replacement),
    Paused(bool),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Hotkey {
    pub ctrl: bool,
    pub shift: bool,
    pub alt: bool,
    pub scan: u16,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Options {
    pub trigger: Trigger,
    pub double_tap_ms: u64,
    pub pause: Hotkey,
}

impl Default for Options {
    fn default() -> Self {
        Self {
            trigger: Trigger::DoubleShift,
            double_tap_ms: 400,
            pause: Hotkey {
                ctrl: true,
                shift: true,
                alt: false,
                scan: 0x58, // F12
            },
        }
    }
}

#[derive(Debug)]
pub struct Engine {
    options: Options,
    layouts: Option<Layouts>,
    current: Option<LayoutId>,
    field: Field,
    paused: bool,
    gestures: Gestures,
    word: Word,
    /// Keys that are down.
    held: HashSet<(u16, bool)>,
    /// The invented Ctrl that precedes AltGr is down.
    altgr_ctrl: bool,
    altgr: bool,
    last_typed_ms: Option<u64>,
}

impl Engine {
    pub fn new(options: Options, layouts: Option<Layouts>) -> Self {
        let gestures = Gestures::new(options.trigger, options.double_tap_ms);
        Self {
            options,
            layouts,
            current: None,
            field: Field::Normal,
            paused: false,
            gestures,
            word: Word::default(),
            held: HashSet::new(),
            altgr_ctrl: false,
            altgr: false,
            last_typed_ms: None,
        }
    }

    pub fn set_layouts(&mut self, layouts: Option<Layouts>) {
        self.layouts = layouts;
        self.forget();
    }

    /// Tells the engine which layout is active. A change forgets the word.
    pub fn set_layout(&mut self, id: LayoutId) {
        if self.current != Some(id) {
            self.current = Some(id);
            self.forget();
        }
    }

    /// Forgets everything about what was typed: a click, a change of window,
    /// keys sent by another program.
    pub fn reset(&mut self) {
        self.forget();
        self.gestures.cancel();
    }

    /// As [`reset`](Self::reset), and also forgets which keys are down, for
    /// when releases may have been missed (lock screen, sleep).
    pub fn release_all(&mut self) {
        self.held.clear();
        self.altgr_ctrl = false;
        self.altgr = false;
        self.gestures.release_all();
        self.reset();
    }

    pub fn focus(&mut self, field: Field) {
        self.field = field;
        if matches!(field, Field::Password | Field::Ignored) {
            self.forget();
        }
    }

    pub fn toggle_pause(&mut self) -> bool {
        self.paused = !self.paused;
        self.forget();
        self.paused
    }

    pub fn is_paused(&self) -> bool {
        self.paused
    }

    /// Takes one key event. The program being typed in receives the key too.
    pub fn key(&mut self, k: KeyInput) -> Option<Action> {
        if self
            .last_typed_ms
            .is_some_and(|at| k.time_ms.saturating_sub(at) > IDLE_MS)
        {
            self.last_typed_ms = None;
            self.forget();
        }
        let gesture = self.gestures.key(&k);

        if k.scan == scan::ALTGR_CTRL {
            self.altgr_ctrl = k.down;
            return None;
        }
        if k.scan == scan::ALT && k.extended {
            if k.down && self.altgr_ctrl {
                self.altgr = true;
                return None;
            }
            if !k.down && self.altgr {
                self.altgr = false;
                return None;
            }
        }

        let repeat = if k.down {
            !self.held.insert(k.id())
        } else {
            self.held.remove(&k.id());
            false
        };
        if k.down && matches!(k.modifier(), Some(Modifier::Alt | Modifier::Win)) {
            self.forget();
        }
        if k.modifier().is_some() || !k.down {
            return gesture.and_then(|g| self.act(g));
        }
        self.pressed(k, repeat, gesture)
    }

    /// A key other than a modifier went down.
    fn pressed(&mut self, k: KeyInput, repeat: bool, gesture: Option<Gesture>) -> Option<Action> {
        if self.is_pause_hotkey(k) {
            return (!repeat).then(|| Action::Paused(self.toggle_pause()));
        }
        if matches!(self.options.trigger, Trigger::Key(s) if s == k.scan) && !k.extended {
            return gesture.and_then(|g| self.act(g));
        }
        if self.paused || k.scan == scan::CAPS_LOCK {
            return None;
        }
        if self.holds(Modifier::Ctrl) || self.holds(Modifier::Alt) || self.holds(Modifier::Win) {
            self.forget();
            return None;
        }
        if k.scan == scan::BACKSPACE && !k.extended {
            self.word.backspace();
            self.last_typed_ms = Some(k.time_ms);
            return None;
        }
        if k.extended || !TYPING_SCANS.contains(&k.scan) {
            self.forget();
            return None;
        }
        self.type_key(k);
        None
    }

    fn type_key(&mut self, k: KeyInput) {
        if matches!(self.field, Field::Password | Field::Ignored) {
            return;
        }
        let stroke = Stroke {
            scan: k.scan,
            shift: self.holds(Modifier::Shift),
            caps: k.caps,
            altgr: self.altgr,
        };
        let Some((_, table)) = self.pair().map(|(from, _)| from) else {
            self.forget();
            return;
        };
        match table.get(stroke) {
            KeyOut::Text(text) => {
                let text = text.to_owned();
                self.word.push(stroke, &text);
                self.last_typed_ms = Some(k.time_ms);
            }
            KeyOut::Dead | KeyOut::Nothing => self.word.spoil(),
        }
    }

    fn act(&mut self, gesture: Gesture) -> Option<Action> {
        if self.paused {
            return None;
        }
        match gesture {
            Gesture::FixWord => self.fix_word(),
            Gesture::FixSelection => None,
        }
    }

    /// Retypes the word as the same keys would have typed it in the other
    /// layout. The word is remembered in its new form, so doing it again
    /// puts the original back.
    fn fix_word(&mut self) -> Option<Action> {
        if !matches!(self.field, Field::Normal | Field::Terminal) || self.word.is_empty() {
            return None;
        }
        let (_, (to_id, to)) = self.pair()?;
        let to_id = *to_id;
        let strokes = self.word.strokes();
        let text = convert_strokes(&strokes, to)?;
        if text == self.word.typed() {
            return None;
        }
        let mut converted = Word::default();
        for stroke in strokes {
            if let KeyOut::Text(typed) = to.get(stroke) {
                converted.push(stroke, typed);
            }
        }
        let erase = self.word.char_count();
        self.word = converted;
        // Adopted now, so that the switch we asked for does not look like the
        // user changing layout.
        self.current = Some(to_id);
        Some(Action::Replace(Replacement {
            erase,
            text,
            layout: Some(to_id),
        }))
    }

    /// The pair as (current layout, other layout), if the current one is in it.
    #[allow(clippy::type_complexity)]
    fn pair(&self) -> Option<(&(LayoutId, KeyTable), &(LayoutId, KeyTable))> {
        let layouts = self.layouts.as_ref()?;
        let current = self.current?;
        if current == layouts.a.0 {
            Some((&layouts.a, &layouts.b))
        } else if current == layouts.b.0 {
            Some((&layouts.b, &layouts.a))
        } else {
            None
        }
    }

    fn is_pause_hotkey(&self, k: KeyInput) -> bool {
        let pause = self.options.pause;
        k.scan == pause.scan
            && !k.extended
            && self.holds(Modifier::Ctrl) == pause.ctrl
            && self.holds(Modifier::Shift) == pause.shift
            && self.holds(Modifier::Alt) == pause.alt
            && !self.holds(Modifier::Win)
    }

    fn holds(&self, modifier: Modifier) -> bool {
        self.held.iter().any(|&(scan, extended)| {
            let key = KeyInput {
                scan,
                extended,
                ..KeyInput::default()
            };
            key.modifier() == Some(modifier)
        })
    }

    fn forget(&mut self) {
        self.word.clear();
    }
}
