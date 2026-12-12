//! Deciding what to do with each key. Nothing here touches the computer: it
//! takes events and returns at most one action.

use std::collections::{BTreeSet, HashSet};
use std::fmt;

use crate::convert::{Direction, convert_strokes, convert_text, direction};
use crate::gesture::{Gesture, Gestures, Trigger};
use crate::keys::{KeyInput, Modifier, Stroke, TYPING_SCANS, scan};
use crate::memory::Word;
use crate::shortcuts::{LocalTime, Shortcut, fill};
use crate::table::{KeyOut, KeyTable};

/// A word untouched for this long is forgotten.
const IDLE_MS: u64 = 30_000;

/// The longest selection that is converted.
const MAX_SELECTION_CHARS: usize = 5000;

/// The longest shortcut text that is typed.
const MAX_EXPANSION_CHARS: usize = 1000;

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
    /// A spreadsheet, where a line break typed into a cell leaves the cell.
    Spreadsheet,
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

/// A request to look a shortcut up, to be answered with [`Engine::expand`].
#[derive(Clone, PartialEq, Eq)]
pub struct Query {
    /// The name, as the keys pressed after `=`.
    name: Vec<Stroke>,
    /// Characters on screen: `=`, the name and the space.
    erase: usize,
    /// The word as typed, to put back if asked.
    word: String,
    /// The engine's state when the question was asked.
    generation: u64,
}

impl fmt::Debug for Query {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Query")
            .field("erase", &self.erase)
            .finish_non_exhaustive()
    }
}

/// How to undo the expansion just made.
struct Restore {
    erase: usize,
    word: Word,
}

/// Shows nothing of what was typed.
impl fmt::Debug for Restore {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Restore").finish_non_exhaustive()
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Action {
    Replace(Replacement),
    Lookup(Query),
    /// Read the selected text and pass it to [`Engine::selection`].
    ReadSelection,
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
    /// Keys Qallab kept for itself and that are still down.
    taken: HashSet<(u16, bool)>,
    /// The last key given to [`Engine::key`] was one of those.
    consumed: bool,
    /// The invented Ctrl that precedes AltGr is down.
    altgr_ctrl: bool,
    altgr: bool,
    last_typed_ms: Option<u64>,
    restore: Option<Restore>,
    /// Selection gesture made; waiting for Ctrl and Shift to be released.
    selection_wanted: bool,
    /// [`Action::ReadSelection`] sent; waiting for the text.
    selection_asked: bool,
    /// Changes whenever an answer still on its way has become out of date.
    generation: u64,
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
            taken: HashSet::new(),
            consumed: false,
            altgr_ctrl: false,
            altgr: false,
            last_typed_ms: None,
            restore: None,
            selection_wanted: false,
            selection_asked: false,
            generation: 0,
        }
    }

    /// Applies changed settings and forgets the word.
    pub fn set_options(&mut self, options: Options) {
        self.gestures = Gestures::new(options.trigger, options.double_tap_ms);
        self.options = options;
        self.forget();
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
        self.taken.clear();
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

    /// Whether the last key given to [`key`](Self::key) is Qallab's own, so
    /// that the program being typed in must not receive it.
    pub fn consumed(&self) -> bool {
        self.consumed
    }

    pub fn toggle_pause(&mut self) -> bool {
        self.paused = !self.paused;
        self.forget();
        self.paused
    }

    pub fn is_paused(&self) -> bool {
        self.paused
    }

    /// Answers a [`Query`]. Does nothing if anything has happened since it
    /// was asked, or if no shortcut has that name.
    pub fn expand(&mut self, query: Query, list: &[Shortcut], now: LocalTime) -> Option<Action> {
        if query.generation != self.generation || self.paused || !self.may_type() {
            return None;
        }
        let layouts = self.layouts.as_ref()?;
        let named = |name: &String| {
            [&layouts.a.1, &layouts.b.1]
                .iter()
                .any(|table| spells(&query.name, name, table))
        };
        let shortcut = list.iter().find(|s| s.names.iter().any(named))?;
        let mut text = fill(&shortcut.text, now);
        if text.chars().count() > MAX_EXPANSION_CHARS {
            return None;
        }
        text.push(' ');

        // The word on screen is gone; a stale one would erase the wrong amount.
        let typed = std::mem::take(&mut self.word);
        // Not `assert_eq!`, which would print typed text when it fails.
        debug_assert!(typed.typed() == query.word);
        self.restore = erasable_one_by_one(&text).then(|| Restore {
            erase: text.chars().count(),
            word: typed,
        });
        Some(Action::Replace(Replacement {
            erase: query.erase,
            text,
            layout: None,
        }))
    }

    /// Converts the selected text the engine asked for, to be typed over the
    /// selection. The direction comes from which script most of it is in.
    pub fn selection(&mut self, text: &str) -> Option<Action> {
        if !std::mem::take(&mut self.selection_asked) || self.paused || !self.may_select() {
            return None;
        }
        let text = text.replace("\r\n", "\n").replace('\r', "\n");
        if text.chars().count() > MAX_SELECTION_CHARS {
            return None;
        }
        // Typing a line break into a cell leaves the cell.
        if self.field == Field::Spreadsheet && text.contains('\n') {
            return None;
        }
        let layouts = self.layouts.as_ref()?;
        let (from, to) = match direction(&text, &layouts.a.1, &layouts.b.1)? {
            Direction::AToB => (&layouts.a, &layouts.b),
            Direction::BToA => (&layouts.b, &layouts.a),
        };
        let converted = convert_text(&text, &from.1, &to.1);
        if converted == text {
            return None;
        }
        let to = to.0;
        self.forget();
        self.current = Some(to);
        Some(Action::Replace(Replacement {
            erase: 0,
            text: converted,
            layout: Some(to),
        }))
    }

    /// Takes one key event. The program being typed in receives the key too,
    /// unless [`consumed`](Self::consumed) says otherwise.
    pub fn key(&mut self, k: KeyInput) -> Option<Action> {
        // A key that was taken stays taken until it is released.
        self.consumed = if k.down {
            self.taken.contains(&k.id())
        } else {
            self.taken.remove(&k.id())
        };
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
            return gesture
                .and_then(|g| self.act(g))
                .or_else(|| self.ready_selection());
        }
        self.pressed(k, repeat, gesture)
    }

    /// A key other than a modifier went down.
    fn pressed(&mut self, k: KeyInput, repeat: bool, gesture: Option<Gesture>) -> Option<Action> {
        if self.is_pause_hotkey(k) {
            self.take(k);
            return (!repeat).then(|| Action::Paused(self.toggle_pause()));
        }
        if matches!(self.options.trigger, Trigger::Key(s) if s == k.scan) && !k.extended {
            if gesture.is_some_and(|g| self.wants(g)) {
                self.take(k);
            }
            return gesture.and_then(|g| self.act(g));
        }
        if self.paused || k.scan == scan::CAPS_LOCK {
            return None;
        }
        // Any other key ends the chance to undo and dates any question asked.
        self.restore = None;
        self.selection_wanted = false;
        self.selection_asked = false;
        self.generation += 1;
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
        self.type_key(k)
    }

    fn take(&mut self, k: KeyInput) {
        self.taken.insert(k.id());
        self.consumed = true;
    }

    /// Whether a gesture made here is meant for Qallab.
    fn wants(&self, gesture: Gesture) -> bool {
        !self.paused
            && match gesture {
                Gesture::FixWord => self.may_type(),
                Gesture::FixSelection => self.may_select(),
            }
    }

    fn type_key(&mut self, k: KeyInput) -> Option<Action> {
        if matches!(self.field, Field::Password | Field::Ignored) {
            return None;
        }
        let stroke = Stroke {
            scan: k.scan,
            shift: self.holds(Modifier::Shift),
            caps: k.caps,
            altgr: self.altgr,
        };
        let Some((_, table)) = self.pair().map(|(from, _)| from) else {
            self.forget();
            return None;
        };
        let text = match table.get(stroke) {
            KeyOut::Text(text) => text.to_owned(),
            KeyOut::Dead | KeyOut::Nothing => {
                self.word.spoil();
                return None;
            }
        };
        let query = (text == " " && self.may_type()).then(|| self.shortcut_query());
        self.word.push(stroke, &text);
        self.last_typed_ms = Some(k.time_ms);
        query.flatten().map(|mut query| {
            query.erase = self.word.char_count();
            query.word = self.word.typed();
            Action::Lookup(query)
        })
    }

    /// The question to ask if the word, now being ended by a space, is `=name`.
    fn shortcut_query(&self) -> Option<Query> {
        let strokes = self.word.strokes();
        let (first, name) = strokes.split_first()?;
        let equals = first.scan == scan::EQUALS && !first.shift && !first.altgr;
        let ended = name.last().is_none_or(|last| last.scan == scan::SPACE);
        (equals && !ended).then(|| Query {
            name: name.to_vec(),
            erase: 0,
            word: String::new(),
            generation: self.generation,
        })
    }

    fn act(&mut self, gesture: Gesture) -> Option<Action> {
        if self.paused {
            return None;
        }
        match gesture {
            Gesture::FixWord => self.fix_word(),
            Gesture::FixSelection => {
                self.selection_wanted = self.may_select();
                None
            }
        }
    }

    /// Reading the selection has to wait until Ctrl and Shift are up, or they
    /// would combine with what is sent to the program.
    fn ready_selection(&mut self) -> Option<Action> {
        if !self.selection_wanted || self.holds(Modifier::Ctrl) || self.holds(Modifier::Shift) {
            return None;
        }
        self.selection_wanted = false;
        self.selection_asked = self.may_select() && !self.paused;
        self.selection_asked.then_some(Action::ReadSelection)
    }

    /// Retypes the word as the same keys would have typed it in the other
    /// layout. The word is remembered in its new form, so doing it again
    /// puts the original back.
    fn fix_word(&mut self) -> Option<Action> {
        if !self.may_type() {
            return None;
        }
        if let Some(restore) = self.restore.take() {
            let text = restore.word.typed();
            self.word = restore.word;
            return Some(Action::Replace(Replacement {
                erase: restore.erase,
                text,
                layout: None,
            }));
        }
        if self.word.is_empty() {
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

    /// Whether this is a place where replacing text is allowed.
    fn may_type(&self) -> bool {
        matches!(
            self.field,
            Field::Normal | Field::Terminal | Field::Spreadsheet
        )
    }

    /// Whether typing here replaces a selection.
    fn may_select(&self) -> bool {
        matches!(self.field, Field::Normal | Field::Spreadsheet)
    }

    fn forget(&mut self) {
        self.word.clear();
        self.restore = None;
        self.selection_wanted = false;
        self.selection_asked = false;
        self.generation += 1;
    }
}

/// Whether these keys type `name` in this layout, ignoring Shift. Every way of
/// splitting the name is followed, so that لا matches its own key as well as ل
/// then ا.
fn spells(keys: &[Stroke], name: &str, table: &KeyTable) -> bool {
    // How far into the name the keys so far can have got.
    let mut reached = BTreeSet::from([0]);
    for key in keys {
        let mut next = BTreeSet::new();
        for (shift, altgr) in [(false, false), (true, false), (false, true), (true, true)] {
            let stroke = Stroke {
                scan: key.scan,
                shift,
                caps: false,
                altgr,
            };
            if let KeyOut::Text(text) = table.get(stroke) {
                let further = reached.iter().filter(|&&at| name[at..].starts_with(text));
                next.extend(further.map(|&at| at + text.len()));
            }
        }
        reached = next;
    }
    reached.contains(&name.len())
}

/// Whether each character is removed by its own Backspace. Emoji and other
/// sequences are removed in one, which would make us erase too much.
fn erasable_one_by_one(text: &str) -> bool {
    text.chars()
        .all(|c| c < '\u{10000}' && !matches!(c, '\u{200D}' | '\u{20E3}' | '\u{FE00}'..='\u{FE0F}'))
}
