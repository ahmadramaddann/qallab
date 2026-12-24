//! The session, and the buffer its jobs are written to for JavaScript to read.
//!
//! A job is little-endian `u32` words followed by UTF-8 text:
//!
//! ```text
//! 1, ticket, erase, layout or 0, length of was, length of text; was; text
//! 2, ticket, count; then for each held key: code | down << 16
//! 3, ticket, 1 if now paused
//! 4, ticket, length of text; text
//! 5, ticket; then answer with the selected text
//! 6, ticket; then answer with the shortcuts file
//! ```

use std::collections::HashSet;

use qallap_core::engine::{Engine, Field, LayoutId, Layouts, Options};
use qallap_core::gate::Verdict;
use qallap_core::keys::{KeyInput, Modifier, Stroke};
use qallap_core::session::{Job, Origin, Session, Work};
use qallap_core::shortcuts::{EXAMPLE, LocalTime, parse_shortcuts};
use qallap_core::table::{KeyOut, KeyTable};

use crate::{keymap, tables};

/// Answers to [`Door::key`]: let the key through, keep it, or type the text in
/// the buffer in its place.
pub const PASS: u32 = 0;
pub const HOLD: u32 = 1;
pub const COMMIT: u32 = 2;

pub struct Door {
    session: Session,
    tables: [(u32, KeyTable); 2],
    field: Field,
    /// Modifiers the program has been told are down.
    down: HashSet<(u16, bool)>,
    out: Vec<u8>,
}

impl Door {
    /// `None` unless both are layouts we have and they differ.
    pub fn new(a: u32, b: u32) -> Option<Self> {
        if a == b {
            return None;
        }
        let tables = [(a, tables::table(a)?), (b, tables::table(b)?)];
        let side = |i: usize| (LayoutId(u64::from(tables[i].0)), tables[i].1.clone());
        let layouts = Layouts {
            a: side(0),
            b: side(1),
        };
        // Paste history is not offered here yet.
        let options = Options {
            clips_max: 0,
            ..Options::default()
        };
        Some(Self {
            session: Session::new(Engine::new(options, Some(layouts))),
            tables,
            field: Field::Normal,
            down: HashSet::new(),
            out: Vec::new(),
        })
    }

    /// The job left by the last call, or nothing.
    pub fn out(&self) -> &[u8] {
        &self.out
    }

    pub fn live(&self) -> u32 {
        ticket(self.session.live())
    }

    pub fn busy(&self) -> bool {
        self.session.busy()
    }

    /// One key event. `origin` is 1 for a held key being sent on.
    pub fn key(
        &mut self,
        code: u32,
        down: bool,
        caps: bool,
        ms: f64,
        origin: u32,
        layout: u32,
    ) -> u32 {
        self.out.clear();
        let (scan, extended) = keymap::to_scan(code);
        let key = KeyInput {
            scan,
            extended,
            down,
            caps,
            time_ms: ms as u64,
        };
        let replay = origin == 1;
        let origin = if replay {
            Origin::Replay
        } else {
            Origin::Keyboard
        };
        let (verdict, job) = self
            .session
            .key(key, origin, Some(LayoutId(u64::from(layout))));
        self.answer(job);
        if verdict == Verdict::Hold {
            return HOLD;
        }
        if key.modifier().is_some() {
            if down {
                self.down.insert(key.id());
            } else {
                self.down.remove(&key.id());
            }
        } else if replay
            && down
            && self.out.is_empty()
            && let Some(text) = self.several(key, layout)
        {
            self.words(&[4, self.live(), length(&text)]);
            self.out.extend_from_slice(text.as_bytes());
            return COMMIT;
        }
        PASS
    }

    /// What this key types, if that is more than one character. A key sent on
    /// after the layout changed skips the step that takes \u{fefb} apart.
    fn several(&self, key: KeyInput, layout: u32) -> Option<String> {
        if key.extended || self.field == Field::Password {
            return None;
        }
        let mut shift = false;
        for &(scan, extended) in &self.down {
            let held = KeyInput {
                scan,
                extended,
                ..KeyInput::default()
            };
            if held.modifier() != Some(Modifier::Shift) {
                return None;
            }
            shift = true;
        }
        let (_, table) = self.tables.iter().find(|table| table.0 == layout)?;
        let stroke = Stroke {
            scan: key.scan,
            shift,
            caps: key.caps,
            altgr: false,
        };
        match table.get(stroke) {
            KeyOut::Text(text) if text.chars().count() > 1 => Some(text.to_owned()),
            _ => None,
        }
    }

    /// The kind of place typed in: 1 a password, 2 a terminal, else ordinary.
    pub fn field(&mut self, kind: u32) {
        self.out.clear();
        self.field = match kind {
            1 => Field::Password,
            2 => Field::Terminal,
            _ => Field::Normal,
        };
        self.session.engine_mut().focus(self.field);
    }

    pub fn interrupt(&mut self, ms: f64) {
        self.out.clear();
        let job = self.session.interrupt(ms as u64);
        self.answer(job);
    }

    pub fn tick(&mut self, ms: f64) {
        self.out.clear();
        let job = self.session.tick(ms as u64);
        self.answer(job);
    }

    pub fn done(&mut self, id: u32, ms: f64) {
        self.out.clear();
        // Held keys that were sent on count as sent even after an interruption,
        // so the session decides, by the job's own ticket.
        let job = self.session.done(u64::from(id), ms as u64);
        self.answer(job);
    }

    pub fn abandon(&mut self, id: u32, ms: f64) {
        self.out.clear();
        if id == self.live() {
            let job = self.session.abandon(self.session.live(), ms as u64);
            self.answer(job);
        }
    }

    /// The text selected when job `id` asked for it, or nothing.
    pub fn selection(&mut self, id: u32, text: &str, ms: f64) {
        self.out.clear();
        if id == self.live() {
            let job = self
                .session
                .selection_answer(self.session.live(), text, ms as u64);
            self.answer(job);
        }
    }

    /// Forgets which keys are down: their releases were not seen.
    pub fn release_all(&mut self) {
        self.out.clear();
        self.down.clear();
        self.session.release_all();
    }

    /// Returns whether Qallap is now paused.
    pub fn toggle_pause(&mut self, ms: f64) -> bool {
        self.interrupt(ms);
        self.session.engine_mut().toggle_pause()
    }

    /// The shortcuts file asked for by job `id`; `None` if there is none.
    pub fn lookup(&mut self, id: u32, file: Option<&str>, time: LocalTime, ms: f64) {
        self.out.clear();
        if id == self.live() {
            let list = parse_shortcuts(file.unwrap_or(EXAMPLE));
            let job = self
                .session
                .lookup_answer(self.session.live(), &list, time, ms as u64);
            self.answer(job);
        }
    }

    /// Writes the job down.
    fn answer(&mut self, job: Option<Job>) {
        if let Some(Job { ticket, work, .. }) = job {
            self.write(ticket, work);
        }
    }

    fn write(&mut self, id: u64, work: Work) {
        let id = ticket(id);
        match work {
            Work::Replace(r) => {
                let layout = r.layout.map_or(0, |layout| ticket(layout.0));
                let erase = u32::try_from(r.erase).unwrap_or(u32::MAX);
                self.words(&[1, id, erase, layout, length(&r.was), length(&r.text)]);
                self.out.extend_from_slice(r.was.as_bytes());
                self.out.extend_from_slice(r.text.as_bytes());
            }
            Work::Replay(keys) => {
                self.words(&[2, id, u32::try_from(keys.len()).unwrap_or(u32::MAX)]);
                for key in keys {
                    let code = keymap::to_code(key.scan, key.extended);
                    self.words(&[code | u32::from(key.down) << 16]);
                }
            }
            Work::Paused(paused) => self.words(&[3, id, u32::from(paused)]),
            Work::ReadSelection(_) => {
                // Here the selection is read and typed over through the input
                // method, which held keys do not touch: none are let go.
                self.session.forget_lifted();
                self.words(&[5, id]);
            }
            Work::Lookup => self.words(&[6, id]),
            // Only paste history asks for these, and it is off.
            Work::Paste { .. } | Work::Mask => {}
        }
    }

    fn words(&mut self, words: &[u32]) {
        for word in words {
            self.out.extend_from_slice(&word.to_le_bytes());
        }
    }
}

/// Tickets and layout numbers count up from 0 and never come near the limit.
fn ticket(id: u64) -> u32 {
    (id & u64::from(u32::MAX)) as u32
}

fn length(text: &str) -> u32 {
    u32::try_from(text.len()).unwrap_or(u32::MAX)
}

#[cfg(test)]
mod tests {
    use super::*;

    const US: u32 = 1;
    const ARA: u32 = 3;
    const WORD: [u32; 5] = [38, 47, 25, 33, 35]; // lvpfh
    const SHIFT: u32 = 42;

    #[derive(Debug, PartialEq)]
    enum Seen {
        Replace {
            ticket: u32,
            erase: u32,
            layout: u32,
            was: String,
            text: String,
        },
        Replay {
            ticket: u32,
            keys: Vec<(u32, bool)>,
        },
        Paused(bool),
        Commit(String),
        Select(u32),
        Lookup(u32),
    }

    struct Desk {
        door: Door,
        ms: f64,
    }

    impl Desk {
        fn new() -> Self {
            Self {
                door: Door::new(US, ARA).unwrap(),
                ms: 1000.0,
            }
        }

        fn key(&mut self, code: u32, down: bool, origin: u32, layout: u32) -> u32 {
            self.ms += 5.0;
            self.door.key(code, down, false, self.ms, origin, layout)
        }

        fn taps(&mut self, codes: &[u32], layout: u32) {
            for &code in codes {
                self.key(code, true, 0, layout);
                self.key(code, false, 0, layout);
            }
        }

        fn seen(&self) -> Option<Seen> {
            let out = self.door.out();
            let word = |i: usize| u32::from_le_bytes(out[i * 4..i * 4 + 4].try_into().unwrap());
            let text = |from: usize, len: u32| {
                String::from_utf8(out[from..from + len as usize].to_vec()).unwrap()
            };
            if out.is_empty() {
                return None;
            }
            Some(match word(0) {
                1 => {
                    let (was, new) = (word(4), word(5));
                    assert_eq!(out.len(), 24 + (was + new) as usize);
                    Seen::Replace {
                        ticket: word(1),
                        erase: word(2),
                        layout: word(3),
                        was: text(24, was),
                        text: text(24 + was as usize, new),
                    }
                }
                2 => Seen::Replay {
                    ticket: word(1),
                    keys: (0..word(2) as usize)
                        .map(|i| (word(3 + i) & 0xFFFF, word(3 + i) >> 16 == 1))
                        .collect(),
                },
                3 => Seen::Paused(word(2) == 1),
                4 => Seen::Commit(text(12, word(2))),
                5 => Seen::Select(word(1)),
                6 => Seen::Lookup(word(1)),
                other => panic!("unknown job {other}"),
            })
        }

        /// Types the word, asks for the fix and returns its ticket.
        fn fix(&mut self) -> u32 {
            self.taps(&WORD, US);
            self.taps(&[SHIFT, SHIFT], US);
            match self.seen() {
                Some(Seen::Replace { ticket, .. }) => ticket,
                other => panic!("no fix: {other:?}"),
            }
        }
    }

    fn typed(layout: u32, scan: u16, shift: bool) -> String {
        let table = tables::table(layout).unwrap();
        match table.get(Stroke {
            scan,
            shift,
            ..Stroke::default()
        }) {
            KeyOut::Text(text) => text.to_owned(),
            other => panic!("{other:?}"),
        }
    }

    #[test]
    fn tables_match_ubuntu() {
        assert_eq!(typed(ARA, 0x30, false), "لا");
        assert_eq!(typed(ARA, 0x14, true), "لإ");
        assert_eq!(typed(ARA, 0x23, false), "ا");
        assert_eq!(typed(US, 0x2B, false), "\\");
        assert_eq!(typed(2, 0x04, true), "£");
    }

    #[test]
    fn a_selection_is_asked_for_and_answered_while_ctrl_is_held() {
        const CTRL: u32 = 29;
        const C: u32 = 46;
        let mut d = Desk::new();
        d.key(CTRL, true, 0, US);
        d.taps(&[SHIFT, SHIFT], US);
        let Some(Seen::Select(ticket)) = d.seen() else {
            panic!("not asked: {:?}", d.seen());
        };
        d.door.selection(ticket, "lvpfh", d.ms);
        let Some(Seen::Replace {
            ticket,
            erase,
            layout,
            text,
            ..
        }) = d.seen()
        else {
            panic!("no replacement");
        };
        assert_eq!((erase, layout, text.as_str()), (0, ARA, "مرحبا"));
        d.door.done(ticket, d.ms);
        // Ctrl never went up for the program, so Ctrl+C is not held back.
        assert_eq!(d.key(C, true, 0, ARA), PASS);
        assert_eq!(d.seen(), None);
    }

    #[test]
    fn a_late_selection_is_ignored() {
        let mut d = Desk::new();
        d.key(29, true, 0, US);
        d.taps(&[SHIFT, SHIFT], US);
        let Some(Seen::Select(ticket)) = d.seen() else {
            panic!("not asked");
        };
        d.door.interrupt(d.ms);
        d.door.selection(ticket, "lvpfh", d.ms);
        assert_eq!(d.seen(), None);
    }

    #[test]
    fn double_shift_asks_for_the_word() {
        let mut d = Desk::new();
        let ticket = d.fix();
        assert_eq!(ticket, d.door.live());
        assert!(d.door.busy());
        assert_eq!(
            d.seen(),
            Some(Seen::Replace {
                ticket,
                erase: 5,
                layout: ARA,
                was: "lvpfh".into(),
                text: "مرحبا".into(),
            })
        );
    }

    #[test]
    fn keys_during_a_job_are_held_then_replayed_in_order() {
        let mut d = Desk::new();
        let ticket = d.fix();
        for (code, down) in [(57, true), (57, false), (30, true), (30, false)] {
            assert_eq!(d.key(code, down, 0, ARA), HOLD);
        }
        d.door.done(ticket, d.ms);
        let Some(Seen::Replay { ticket, keys }) = d.seen() else {
            panic!("nothing replayed");
        };
        assert_eq!(keys, [(57, true), (57, false), (30, true), (30, false)]);
        for (code, down) in keys {
            assert_eq!(d.key(code, down, 1, ARA), PASS);
        }
        d.door.done(ticket, d.ms);
        assert_eq!(d.seen(), None);
        assert!(!d.door.busy());
    }

    #[test]
    fn a_replayed_lam_alef_is_committed() {
        let mut d = Desk::new();
        assert_eq!(d.key(48, true, 1, ARA), COMMIT);
        assert_eq!(d.seen(), Some(Seen::Commit("لا".into())));
        assert_eq!(d.key(48, false, 1, ARA), PASS);
        assert_eq!(d.key(48, true, 0, ARA), PASS, "a key from the keyboard");
        assert_eq!(d.seen(), None);
        d.door.field(1);
        assert_eq!(d.key(48, true, 1, ARA), PASS, "in a password field");
    }

    #[test]
    fn a_replayed_shifted_lam_alef_keeps_its_hamza() {
        let mut d = Desk::new();
        d.key(SHIFT, true, 1, ARA);
        assert_eq!(d.key(0x14, true, 1, ARA), COMMIT);
        assert_eq!(d.seen(), Some(Seen::Commit("لإ".into())));
    }

    #[test]
    fn a_replayed_shortcut_is_not_turned_into_text() {
        let mut d = Desk::new();
        d.key(29, true, 1, ARA);
        assert_eq!(d.key(48, true, 1, ARA), PASS);
    }

    #[test]
    fn nothing_is_remembered_in_a_password_field() {
        let mut d = Desk::new();
        d.door.field(1);
        d.taps(&WORD, US);
        d.door.field(0);
        d.taps(&[SHIFT, SHIFT], US);
        assert_eq!(d.seen(), None);
    }

    #[test]
    fn pausing_during_a_job_sends_on_held_keys() {
        let mut d = Desk::new();
        let ticket = d.fix();
        d.key(30, true, 0, US);
        assert!(d.door.toggle_pause(d.ms));
        assert_ne!(d.door.live(), ticket);
        assert!(matches!(d.seen(), Some(Seen::Replay { keys, .. }) if keys == [(30, true)]));
    }

    #[test]
    fn the_hotkey_pauses() {
        let mut d = Desk::new();
        d.key(29, true, 0, US);
        d.key(SHIFT, true, 0, US);
        assert_eq!(d.key(88, true, 0, US), HOLD);
        assert_eq!(d.seen(), Some(Seen::Paused(true)));
    }

    #[test]
    fn unknown_pairs_are_refused() {
        assert!(Door::new(1, 1).is_none());
        assert!(Door::new(1, 9).is_none());
    }

    const TIME: LocalTime = LocalTime {
        year: 2026,
        month: 12,
        day: 25,
        hour: 9,
        minute: 5,
    };

    /// Types `=d` and Space and returns the ticket of the question.
    fn ask(d: &mut Desk) -> u32 {
        d.taps(&[13, 32], US);
        d.key(57, true, 0, US);
        match d.seen() {
            Some(Seen::Lookup(ticket)) => ticket,
            other => panic!("not asked: {other:?}"),
        }
    }

    /// What answering with this file makes of `=d `.
    fn answered(file: Option<&str>) -> (Desk, Option<Seen>) {
        let mut d = Desk::new();
        let ticket = ask(&mut d);
        d.door.lookup(ticket, file, TIME, d.ms);
        let seen = d.seen();
        (d, seen)
    }

    fn replaced(seen: Option<Seen>) -> (u32, u32, String, String) {
        match seen {
            Some(Seen::Replace {
                erase,
                layout,
                was,
                text,
                ..
            }) => (erase, layout, was, text),
            other => panic!("no replacement: {other:?}"),
        }
    }

    #[test]
    fn a_shortcut_asks_for_the_file() {
        let mut d = Desk::new();
        let ticket = ask(&mut d);
        assert_eq!(ticket, d.door.live());
        assert!(d.door.busy());
    }

    #[test]
    fn no_file_gives_the_examples() {
        let (_, seen) = answered(None);
        assert_eq!(replaced(seen), (3, 0, "=d ".into(), "25/12/2026 ".into()));
    }

    #[test]
    fn a_windows_file_is_understood() {
        let (_, seen) = answered(Some("\u{feff}d = يوم\r\n"));
        assert_eq!(replaced(seen).3, "يوم ");
    }

    #[test]
    fn an_empty_file_gives_nothing() {
        let (d, seen) = answered(Some(""));
        assert_eq!(seen, None);
        assert!(!d.door.busy());
    }

    #[test]
    fn a_late_lookup_is_ignored() {
        let mut d = Desk::new();
        let ticket = ask(&mut d);
        d.door.interrupt(d.ms);
        d.door.lookup(ticket, None, TIME, d.ms);
        assert_eq!(d.seen(), None);
    }

    #[test]
    fn each_call_empties_the_buffer() {
        let mut d = Desk::new();
        d.fix();
        d.door.tick(d.ms);
        assert_eq!(d.seen(), None);
    }

    /// Passes today. It fails if `core` waits for the end of a replay while
    /// `done` here still drops the ticket of a replay that was interrupted.
    #[test]
    fn the_keyboard_is_free_once_an_interrupted_replay_ends() {
        let mut d = Desk::new();
        d.fix();
        d.key(30, true, 0, US);
        d.door.interrupt(d.ms);
        let Some(Seen::Replay { ticket, keys }) = d.seen() else {
            panic!("nothing replayed");
        };
        d.door.interrupt(d.ms);
        for (code, down) in keys {
            d.key(code, down, 1, US);
        }
        d.door.done(ticket, d.ms);
        assert!(!d.door.busy());
    }
}
