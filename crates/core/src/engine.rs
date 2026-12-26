//! Deciding what to do with each key. Nothing here touches the computer: it
//! takes events and returns at most one action.

use std::collections::{BTreeSet, HashSet};
use std::fmt;

use crate::clips::Clips;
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
pub const MAX_EXPANSION_CHARS: usize = 1000;

/// The most one paste sequence puts on screen, so that Esc, which erases it all,
/// never holds the keyboard for long.
const MAX_SEQUENCE_CHARS: usize = 10_000;

/// How many copies are kept unless the settings say otherwise.
const DEFAULT_CLIPS: usize = 20;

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
    /// A program the user asked Qallap to leave alone.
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
    /// What should be on screen just before the cursor, for programs that can
    /// be asked. Empty when that is not known.
    pub was: String,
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
    /// The keys of the word, without the space that ended it.
    keys: Vec<Stroke>,
    /// Characters on screen: the word and the space.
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
    /// The expansion on screen.
    text: String,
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
    /// A replacement asked for by a paste key or Esc, while Ctrl and Alt are
    /// still held. It can be long.
    Paste(Replacement),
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

/// The keys that paste recent copies. Each needs Ctrl and Alt: a paste
/// sequence lasts while they are held.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PasteKeys {
    /// Replace what was just pasted with the next older copy.
    pub cycle: Hotkey,
    /// Put the next older copy after it.
    pub add: Hotkey,
    /// Put the next older copy on a new line.
    pub add_line: Hotkey,
}

impl Default for PasteKeys {
    fn default() -> Self {
        let with = |shift, scan| Hotkey {
            ctrl: true,
            shift,
            alt: true,
            scan,
        };
        Self {
            cycle: with(false, 0x2F), // V
            add: with(true, 0x2F),    // V
            add_line: with(true, scan::ENTER),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Paste {
    Cycle,
    Add,
    AddLine,
}

/// A copy made before the field was known.
struct Waiting(String);

/// Copied text must never reach a log.
impl fmt::Debug for Waiting {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Waiting").finish_non_exhaustive()
    }
}

/// How far a paste sequence has got. It holds lengths, never text.
#[derive(Debug, Clone, Copy)]
struct Sequence {
    /// The copy to use next; 0 is the newest.
    next: usize,
    /// Characters in the piece typed last. `None` when Backspace cannot be
    /// trusted to take it back.
    last: Option<usize>,
    /// Characters that can be taken back.
    total: usize,
    /// Characters on screen from this sequence, whether or not they can be.
    length: usize,
}

impl Default for Sequence {
    fn default() -> Self {
        Self {
            next: 0,
            last: Some(0),
            total: 0,
            length: 0,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Options {
    /// Fixes the last word.
    pub trigger: Trigger,
    /// Converts a selection; `None` goes with the trigger (see
    /// [`Gestures::choosing`]).
    pub selection: Option<Trigger>,
    pub double_tap_ms: u64,
    pub pause: Hotkey,
    pub paste: PasteKeys,
    /// How many copies are kept; 0 turns paste history off.
    pub clips_max: usize,
}

impl Options {
    /// Whether a combination chosen for a gesture already pauses or pastes,
    /// which would win.
    pub fn clashes(&self) -> bool {
        let used = [
            self.pause,
            self.paste.cycle,
            self.paste.add,
            self.paste.add_line,
        ];
        [Some(self.trigger), self.selection]
            .into_iter()
            .any(|trigger| matches!(trigger, Some(Trigger::Combo(key)) if used.contains(&key)))
    }
}

impl Default for Options {
    fn default() -> Self {
        Self {
            trigger: Trigger::DoubleShift,
            selection: None,
            double_tap_ms: 400,
            pause: Hotkey {
                ctrl: true,
                shift: true,
                alt: false,
                scan: 0x58, // F12
            },
            paste: PasteKeys::default(),
            clips_max: DEFAULT_CLIPS,
        }
    }
}

fn gestures(options: &Options) -> Gestures {
    Gestures::choosing(options.trigger, options.selection, options.double_tap_ms)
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
    /// Keys Qallap kept for itself and that are still down.
    taken: HashSet<(u16, bool)>,
    /// The last key given to [`Engine::key`] was one of those.
    consumed: bool,
    /// That key was a paste key or Esc, and there was nothing to type.
    silent_paste: bool,
    /// The invented Ctrl that precedes AltGr is down.
    altgr_ctrl: bool,
    altgr: bool,
    last_typed_ms: Option<u64>,
    restore: Option<Restore>,
    clips: Clips,
    waiting: Option<Waiting>,
    /// The paste sequence in progress.
    paste: Option<Sequence>,
    /// Selection gesture made; not yet asked for.
    selection_wanted: bool,
    /// [`Action::ReadSelection`] sent; waiting for the text.
    selection_asked: bool,
    /// Changes whenever an answer still on its way has become out of date.
    generation: u64,
}

impl Engine {
    pub fn new(options: Options, layouts: Option<Layouts>) -> Self {
        let gestures = gestures(&options);
        let clips = Clips::new(options.clips_max);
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
            silent_paste: false,
            altgr_ctrl: false,
            altgr: false,
            last_typed_ms: None,
            restore: None,
            clips,
            waiting: None,
            paste: None,
            selection_wanted: false,
            selection_asked: false,
            generation: 0,
        }
    }

    /// Applies changed settings and forgets the word.
    pub fn set_options(&mut self, options: Options) {
        self.gestures = gestures(&options);
        self.clips.set_max(options.clips_max);
        self.options = options;
        self.paste = None;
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
        self.paste = None;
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
        self.paste = None;
        if matches!(field, Field::Password | Field::Ignored) {
            self.waiting = None;
            self.forget();
        } else if self.may_type()
            && let Some(Waiting(text)) = self.waiting.take()
        {
            self.clips.add(&text);
        }
    }

    /// Whether the last key given to [`key`](Self::key) is Qallap's own, so
    /// that the program being typed in must not receive it.
    pub fn consumed(&self) -> bool {
        self.consumed
    }

    /// Whether the last key given to [`key`](Self::key) was taken for pasting
    /// and nothing is typed for it.
    pub fn silent_paste(&self) -> bool {
        self.silent_paste
    }

    pub fn toggle_pause(&mut self) -> bool {
        self.paused = !self.paused;
        self.paste = None;
        self.waiting = None;
        self.forget();
        self.paused
    }

    pub fn is_paused(&self) -> bool {
        self.paused
    }

    /// Something was copied to the clipboard. It is kept only when the place in
    /// use is one Qallap may type in; while that is not yet known, it waits.
    pub fn copied(&mut self, text: &str) {
        // What was pasted is no longer the newest copy's neighbour.
        self.paste = None;
        self.waiting = None;
        if self.paused {
            return;
        }
        if self.may_type() {
            self.clips.add(text);
        } else if self.field == Field::Pending {
            self.waiting = Some(Waiting(text.to_owned()));
        }
    }

    /// Discards a copy still waiting for its field: the user has moved on.
    pub fn drop_waiting_copy(&mut self) {
        self.waiting = None;
    }

    /// Empties the paste history.
    pub fn clear_clips(&mut self) {
        self.paste = None;
        self.waiting = None;
        self.clips.clear();
    }

    /// Whether this press would be kept for Qallap, so that the program never
    /// receives it. Changes nothing.
    pub fn would_take(&self, k: KeyInput) -> bool {
        let trigger = self.gestures.is_key(k.scan)
            && !k.extended
            && !self.paused
            && self.may_type()
            && !self.holds(Modifier::Alt);
        self.taken.contains(&k.id())
            || self.matches(self.options.pause, k)
            || (self.paste_key(k).is_some() && self.may_paste())
            || self.is_paste_undo(k)
            || trigger
            || self.combo(k).is_some_and(|g| self.wants(g))
    }

    /// Answers a [`Query`]. Does nothing if anything has happened since it
    /// was asked, or if no shortcut has that name.
    pub fn expand(&mut self, query: Query, list: &[Shortcut], now: LocalTime) -> Option<Action> {
        if query.generation != self.generation || self.paused || !self.may_type() {
            return None;
        }
        let layouts = self.layouts.as_ref()?;
        let tables = [&layouts.a.1, &layouts.b.1];
        let find = |keys: &[Stroke], attached: bool| {
            list.iter().find(|s| {
                s.names.iter().any(|name| {
                    (!attached || name.starts_with('@'))
                        && tables.iter().any(|table| spells(keys, name, table))
                })
            })
        };
        // `=name` as a word of its own, or an `@` ending stuck to what is
        // before it, as in an address: `someone=@g`.
        let (start, shortcut) = (0..query.keys.len()).rev().find_map(|at| {
            let name = &query.keys[at + 1..];
            (is_equals(query.keys[at]) && !name.is_empty())
                .then(|| find(name, at > 0))
                .flatten()
                .map(|shortcut| (at, shortcut))
        })?;
        let mut text = fill(&shortcut.text, now);
        if text.chars().count() > MAX_EXPANSION_CHARS {
            return None;
        }
        text.push(' ');

        // The word on screen is gone; a stale one would erase the wrong amount.
        let mut typed = std::mem::take(&mut self.word);
        // Not `assert_eq!`, which would print typed text when it fails.
        debug_assert!(typed.typed() == query.word);
        // What is before the `=` stays on screen.
        let before = typed.split_to(start);
        let typed_chars = query.erase - before;
        let was = typed.typed();
        self.restore = self.erasable(&text).then(|| Restore {
            erase: text.chars().count(),
            text: text.clone(),
            word: typed,
        });
        Some(Action::Replace(Replacement {
            erase: typed_chars,
            text,
            was,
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
            was: String::new(),
            layout: Some(to),
        }))
    }

    /// Takes one key event. The program being typed in receives the key too,
    /// unless [`consumed`](Self::consumed) says otherwise.
    pub fn key(&mut self, k: KeyInput) -> Option<Action> {
        self.silent_paste = false;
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
        // The program never saw this key go down, so its repeats are nothing.
        if repeat && self.taken.contains(&k.id()) {
            return None;
        }
        let ends_paste = match k.modifier() {
            Some(Modifier::Ctrl | Modifier::Alt) => !k.down,
            Some(Modifier::Win) => k.down,
            Some(Modifier::Shift) | None => false,
        };
        if ends_paste {
            self.paste = None;
        }
        // Where a gesture uses Alt, it is Alt let go on its own that forgets.
        let alt_is_ours = self.options.trigger.uses_alt()
            || self.options.selection.is_some_and(Trigger::uses_alt);
        let forgets = match k.modifier() {
            Some(Modifier::Win) => k.down,
            Some(Modifier::Alt) if alt_is_ours => {
                !k.down && gesture.is_none() && !self.gestures.pending()
            }
            Some(Modifier::Alt) => k.down,
            _ => false,
        };
        if forgets {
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
        if self.matches(self.options.pause, k) {
            self.take(k);
            return (!repeat).then(|| Action::Paused(self.toggle_pause()));
        }
        if let Some(paste) = self.paste_key(k)
            && self.may_paste()
        {
            if repeat {
                // Its first press went to the program, and so must its release.
                self.consumed = true;
                return None;
            }
            self.take(k);
            let action = self.paste(paste);
            self.silent_paste = action.is_none();
            return action;
        }
        if self.is_paste_undo(k) {
            self.take(k);
            let action = self.undo_paste();
            self.silent_paste = action.is_none();
            return action;
        }
        // Any other key ends a paste sequence.
        self.paste = None;
        if let Some(wanted) = self.combo(k)
            && self.wants(wanted)
        {
            self.take(k);
            if !repeat {
                self.gestures.arm(wanted);
                // Alt let go alone would open the program's menu.
                self.silent_paste = self.holds(Modifier::Alt);
            }
            return None;
        }
        if self.gestures.is_key(k.scan) && !k.extended {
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

    /// The gesture whose combination this press is, if any.
    fn combo(&self, k: KeyInput) -> Option<Gesture> {
        let is = |trigger| matches!(trigger, Trigger::Combo(key) if self.matches(key, k));
        if is(self.options.trigger) {
            Some(Gesture::FixWord)
        } else if self.options.selection.is_some_and(is) {
            Some(Gesture::FixSelection)
        } else {
            None
        }
    }

    fn take(&mut self, k: KeyInput) {
        self.taken.insert(k.id());
        self.consumed = true;
    }

    fn paste_key(&self, k: KeyInput) -> Option<Paste> {
        let keys = self.options.paste;
        [
            (keys.cycle, Paste::Cycle),
            (keys.add, Paste::Add),
            (keys.add_line, Paste::AddLine),
        ]
        .into_iter()
        .find_map(|(hotkey, paste)| self.matches(hotkey, k).then_some(paste))
    }

    /// Whether the paste keys are Qallap's here. When not, the program gets them.
    fn may_paste(&self) -> bool {
        self.options.clips_max > 0 && !self.paused && self.may_type()
    }

    /// One press of a paste key.
    fn paste(&mut self, paste: Paste) -> Option<Action> {
        self.forget();
        let mut sequence = self.paste.unwrap_or_default();
        let action = self.paste_next(&mut sequence, paste);
        self.paste = Some(sequence);
        action
    }

    /// Types the next older copy, if there is one that can be typed here.
    fn paste_next(&self, sequence: &mut Sequence, paste: Paste) -> Option<Action> {
        // A line break runs a command in a terminal and leaves a spreadsheet
        // cell, as a tab does.
        let one_line = matches!(self.field, Field::Terminal | Field::Spreadsheet);
        if paste == Paste::AddLine && one_line {
            return None;
        }
        let erase = match paste {
            Paste::Cycle => sequence.last?,
            Paste::Add | Paste::AddLine => 0,
        };
        let mut at = sequence.next;
        let item = loop {
            let item = self.clips.get(at)?;
            at += 1;
            if !(one_line && item.contains(['\n', '\t'])) {
                break item;
            }
        };
        let text = match paste {
            Paste::AddLine => format!("\n{item}"),
            Paste::Cycle | Paste::Add => item.to_owned(),
        };
        let length = text.chars().count();
        if sequence.length - erase + length > MAX_SEQUENCE_CHARS {
            return None;
        }
        sequence.length = sequence.length - erase + length;
        sequence.next = at;
        // A tab may move to another box, where Backspace erases something else.
        if self.erasable(&text) && !text.contains('\t') {
            sequence.total = sequence.total - erase + length;
            // A line break that was asked for stays when the item is swapped.
            let line_break = usize::from(paste == Paste::AddLine);
            sequence.last = Some(length - line_break);
        } else {
            sequence.total = 0;
            sequence.last = None;
        }
        Some(Action::Paste(Replacement {
            erase,
            text,
            was: String::new(),
            layout: None,
        }))
    }

    /// Esc during a sequence, with its Ctrl and Alt still held.
    fn is_paste_undo(&self, k: KeyInput) -> bool {
        self.paste.is_some()
            && k.scan == scan::ESC
            && !k.extended
            && self.holds(Modifier::Ctrl)
            && self.holds(Modifier::Alt)
            && !self.holds(Modifier::Win)
    }

    /// Erases what the sequence typed, as far as it can be counted.
    fn undo_paste(&mut self) -> Option<Action> {
        let total = self.paste.take()?.total;
        self.forget();
        (total > 0).then(|| {
            Action::Paste(Replacement {
                erase: total,
                text: String::new(),
                was: String::new(),
                layout: None,
            })
        })
    }

    /// Whether a gesture made here is meant for Qallap.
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

    /// The question to ask if the word, now being ended by a space, has `=name`
    /// in it.
    fn shortcut_query(&self) -> Option<Query> {
        let strokes = self.word.strokes();
        let ended = strokes.last().is_none_or(|last| last.scan == scan::SPACE);
        // In the middle of a word only `=@` can be a shortcut.
        let layouts = self.layouts.as_ref()?;
        let is_at = |key: Stroke| {
            [&layouts.a.1, &layouts.b.1]
                .iter()
                .any(|table| matches!(table.get(key), KeyOut::Text(text) if text == "@"))
        };
        let named = strokes
            .windows(2)
            .enumerate()
            .any(|(at, pair)| is_equals(pair[0]) && (at == 0 || is_at(pair[1])));
        (named && !ended).then(|| Query {
            keys: strokes,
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

    /// Asked at once, with the keys of the gesture still held: whoever reads
    /// the selection lets go of them for the program first.
    fn ready_selection(&mut self) -> Option<Action> {
        if !self.selection_wanted {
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
                was: restore.text,
                layout: None,
            }));
        }
        if self.word.is_empty() || !self.erasable(&self.word.typed()) {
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
        let was = self.word.typed();
        self.word = converted;
        // Adopted now, so that the switch we asked for does not look like the
        // user changing layout.
        self.current = Some(to_id);
        Some(Action::Replace(Replacement {
            erase,
            text,
            was,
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

    /// Whether this key, with exactly these modifiers, is the hotkey.
    fn matches(&self, hotkey: Hotkey, k: KeyInput) -> bool {
        k.scan == hotkey.scan
            && !k.extended
            && self.holds(Modifier::Ctrl) == hotkey.ctrl
            && self.holds(Modifier::Shift) == hotkey.shift
            && self.holds(Modifier::Alt) == hotkey.alt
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

    /// Whether each character here is removed by its own Backspace. Shells
    /// remove an Arabic letter together with its vowel marks.
    fn erasable(&self, text: &str) -> bool {
        erasable_one_by_one(text)
            && !(self.field == Field::Terminal
                && text.contains(|c| matches!(c, '\u{64B}'..='\u{65F}' | '\u{670}')))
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

fn is_equals(key: Stroke) -> bool {
    key.scan == scan::EQUALS && !key.shift && !key.altgr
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

/// Whether typing one of these names would also find the other: the same keys,
/// in either layout and whatever the Shift.
pub fn names_collide(a: &str, b: &str, layouts: &Layouts) -> bool {
    let tables = [&layouts.a.1, &layouts.b.1];
    tables.iter().any(|typed| {
        let mut rest = a;
        let mut keys = Vec::new();
        while !rest.is_empty() {
            let Some((stroke, used)) = typed.stroke_for(rest) else {
                return false;
            };
            keys.push(stroke);
            rest = &rest[used..];
        }
        tables.iter().any(|table| spells(&keys, b, table))
    })
}

/// Whether each character is removed by its own Backspace. Emoji and other
/// sequences are removed in one, which would make us erase too much.
fn erasable_one_by_one(text: &str) -> bool {
    text.chars()
        .all(|c| c < '\u{10000}' && !matches!(c, '\u{200D}' | '\u{20E3}' | '\u{FE00}'..='\u{FE0F}'))
}
