//! Random typing, clicks and delays against a simulated program and typist that
//! work one small step at a time.
mod common;
use common::{US, layouts, now, type_into};
use qallap_core::engine::{Engine, LayoutId, Options};
use qallap_core::gate::Verdict;
use qallap_core::keys::{KeyInput, scan};
use qallap_core::session::{Job, Origin, Session, Work};
use qallap_core::shortcuts::parse_shortcuts;
use std::collections::VecDeque;

struct Rng(u64);
impl Rng {
    fn n(&mut self, max: u64) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0 % max
    }
}

enum Step {
    Key(KeyInput),
    Lift(KeyInput),
    Back(u64),
    Char(u64, char),
    Layout(LayoutId),
    Wait,
    Done(u64),
}

struct Sim {
    s: Session,
    t: u64,
    text: String,
    layout: LayoutId,
    held: Vec<u16>,
    phys: Vec<u16>,
    typist: VecDeque<(Job, u32)>,
    steps: VecDeque<Step>,
    worker: VecDeque<(Job, u32)>,
    sent: Vec<u16>,
    got: Vec<u16>,
    window: u32,
    log: Vec<String>,
    clicks: u64,
    tables: qallap_core::engine::Layouts,
}
const LETTERS: [u16; 6] = [0x1E, 0x1F, 0x20, 0x26, 0x30, 0x12];
fn is_letter(c: u16) -> bool {
    LETTERS.contains(&c)
}

impl Sim {
    fn new(clicks: u64) -> Self {
        let mut e = Engine::new(Options::default(), Some(layouts()));
        e.set_layout(US);
        for c in ["one", "two two", "three"] {
            e.copied(c);
        }
        Sim {
            s: Session::new(e),
            t: 1000,
            text: String::new(),
            layout: US,
            held: vec![],
            phys: vec![],
            typist: VecDeque::new(),
            steps: VecDeque::new(),
            worker: VecDeque::new(),
            sent: vec![],
            got: vec![],
            window: 0,
            log: vec![],
            clicks,
            tables: layouts(),
        }
    }
    fn dispatch(&mut self, j: Option<Job>) {
        let Some(j) = j else { return };
        self.log.push(format!("   job {} {:?}", j.ticket, j.work));
        match j.work {
            Work::Lookup | Work::ReadSelection(_) => self.worker.push_back((j, self.window)),
            Work::Paused(_) => {}
            _ => self.typist.push_back((j, self.window)),
        }
    }
    fn feed(&mut self, k: KeyInput, o: Origin) {
        let layout = k.down.then_some(self.layout);
        let (v, j) = self.s.key(k, o, layout);
        let code = if k.extended { 0x100 + k.scan } else { k.scan };
        self.log.push(format!(
            "{} {o:?} {code:#x} {} -> {v:?}",
            self.t,
            if k.down { "down" } else { "up" }
        ));
        self.dispatch(j);
        if v == Verdict::Hold {
            return;
        }
        if k.down {
            if !self.held.contains(&code) {
                self.held.push(code);
                if is_letter(code) {
                    self.got.push(code);
                }
            }
            let table = if self.layout == US {
                &self.tables.a.1
            } else {
                &self.tables.b.1
            };
            type_into(&mut self.text, &self.held, table, code);
        } else {
            self.held.retain(|&h| h != code);
        }
    }
    fn phys(&mut self, code: u16, down: bool) {
        if down {
            if !self.phys.contains(&code) {
                self.phys.push(code);
                if is_letter(code) {
                    self.sent.push(code);
                }
            }
        } else {
            if !self.phys.contains(&code) {
                return;
            }
            self.phys.retain(|&c| c != code);
        }
        let ext = code >= 0x100;
        let k = KeyInput {
            scan: code & 0xFF,
            extended: ext,
            down,
            caps: false,
            time_ms: self.t,
        };
        self.feed(k, Origin::Keyboard);
    }
    fn typist_step(&mut self) {
        if let Some(step) = self.steps.pop_front() {
            match step {
                Step::Key(mut k) => {
                    k.time_ms = self.t;
                    self.feed(k, Origin::Replay);
                }
                Step::Lift(k) => {
                    let c = if k.extended { 0x100 + k.scan } else { k.scan };
                    self.held.retain(|&h| h != c);
                }
                Step::Back(t) => {
                    if self.s.live() == t {
                        self.text.pop();
                    }
                }
                Step::Char(t, c) => {
                    if self.s.live() == t {
                        self.text.push(c)
                    }
                }
                Step::Layout(l) => self.layout = l,
                Step::Wait => {}
                Step::Done(t) => {
                    let j = self.s.done(t, self.t);
                    self.dispatch(j);
                }
            }
            return;
        }
        let Some((j, window)) = self.typist.pop_front() else {
            return;
        };
        let ok = self.s.live() == j.ticket && self.t <= j.deadline_ms && self.window == window;
        self.log
            .push(format!("{} typist takes {} ok={ok}", self.t, j.ticket));
        match j.work {
            Work::Replay(keys) => {
                self.steps.extend(keys.into_iter().map(Step::Key));
                self.steps.push_back(Step::Done(j.ticket));
            }
            Work::Replace(_) | Work::Paste { .. } if !ok => {
                let n = self.s.abandon(j.ticket, self.t);
                self.dispatch(n);
            }
            Work::Replace(r) => {
                assert!(
                    self.text.to_lowercase().ends_with(&r.was.to_lowercase()),
                    "would erase something else"
                );
                assert!(self.text.chars().count() >= r.erase, "erases too much");
                for _ in 0..r.erase {
                    self.text.pop();
                }
                self.text.push_str(&r.text);
                if let Some(l) = r.layout {
                    self.steps.push_back(Step::Wait);
                    self.steps.push_back(Step::Layout(l));
                    self.steps.push_back(Step::Wait);
                }
                self.steps.push_back(Step::Done(j.ticket));
            }
            Work::Paste {
                replacement: r,
                lift,
            } => {
                self.steps.extend(lift.into_iter().map(Step::Lift));
                assert!(
                    self.text.chars().count() >= r.erase,
                    "paste erases too much"
                );
                self.steps
                    .extend((0..r.erase).map(|_| Step::Back(j.ticket)));
                self.steps.extend(
                    r.text
                        .chars()
                        .map(|c| Step::Char(j.ticket, c))
                        .collect::<Vec<_>>(),
                );
                self.steps.push_back(Step::Done(j.ticket));
            }
            _ => {}
        }
    }
    fn worker_step(&mut self) {
        let Some((j, _)) = self.worker.pop_front() else {
            return;
        };
        if let Work::ReadSelection(lift) = &j.work {
            self.steps.extend(lift.iter().copied().map(Step::Lift));
        }
        let n = match j.work {
            Work::Lookup => {
                self.s
                    .lookup_answer(j.ticket, &parse_shortcuts("a = xyz"), now(), self.t)
            }
            _ => self.s.selection_answer(j.ticket, "", self.t),
        };
        self.dispatch(n);
    }
    fn settle(&mut self, r: &mut Rng) {
        for _ in 0..3000 {
            if self.typist.is_empty() && self.steps.is_empty() && self.worker.is_empty() {
                break;
            }
            self.t += r.n(8) / 7;
            self.worker_step();
            self.typist_step();
        }
        let j = self.s.tick(self.t);
        self.dispatch(j);
        for _ in 0..200 {
            self.typist_step();
        }
    }
    fn act(&mut self, r: &mut Rng) {
        self.t += u64::from(r.n(4) == 0);
        match r.n(100) {
            0..=29 => {
                let c = LETTERS[r.n(6) as usize];
                let d = !self.phys.contains(&c);
                self.phys(c, d);
            }
            30..=33 => {
                self.phys(scan::SPACE, true);
                self.phys(scan::SPACE, false);
            }
            34..=36 => {
                self.phys(scan::BACKSPACE, true);
                self.phys(scan::BACKSPACE, false);
            }
            37..=42 => {
                for _ in 0..2 {
                    self.phys(scan::LSHIFT, false);
                    self.phys(scan::LSHIFT, true);
                    self.phys(scan::LSHIFT, false);
                }
            }
            43..=45 => {
                for c in [scan::SPACE, scan::EQUALS, 0x1E, scan::SPACE] {
                    self.phys(c, false);
                    self.phys(c, true);
                    self.phys(c, false);
                }
            }
            46..=50 => {
                let c = [scan::LSHIFT, scan::CTRL, scan::ALT, 0x11D][r.n(4) as usize];
                let d = !self.phys.contains(&c);
                self.phys(c, d);
            }
            51..=53 => {
                self.phys(scan::CTRL, true);
                self.phys(scan::ALT, true);
                self.phys(0x2F, true);
                self.phys(0x2F, false);
            }
            54..=57 => {
                for c in [scan::ALT, scan::CTRL, 0x11D, scan::LSHIFT] {
                    self.phys(c, false);
                }
            }
            58..=60 => {
                if let Some(&c) = self.phys.last() {
                    self.phys(c, true);
                }
            }
            61..=63 => {
                let j = self.s.tick(self.t);
                self.dispatch(j);
            }
            64..=66 if self.clicks > 0 => {
                for _ in 0..=r.n(self.clicks) {
                    self.log.push(format!("{} click", self.t));
                    self.window += 1;
                    self.text = "x".repeat(50);
                    let j = self.s.interrupt(self.t);
                    self.dispatch(j);
                }
            }
            67..=75 => self.worker_step(),
            _ => self.typist_step(),
        }
    }
}

fn run(clicks: u64, runs: u64, steps: usize) {
    let (mut stuck, mut order, mut busy, mut first) = (0, 0, 0, None);
    for seed in 1..=runs {
        let mut r = Rng(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1);
        let mut m = Sim::new(clicks);
        for _ in 0..steps {
            m.act(&mut r);
        }
        for c in m.phys.clone() {
            m.phys(c, false);
        }
        m.settle(&mut r);
        let bad_stuck = !m.held.is_empty();
        let bad_order = m.sent != m.got;
        stuck += u32::from(bad_stuck);
        order += u32::from(bad_order);
        busy += u32::from(m.s.busy());
        if (bad_stuck || bad_order || m.s.busy())
            && first
                .as_ref()
                .is_none_or(|f: &(u64, Vec<u16>, Vec<u16>, Vec<u16>, String)| {
                    f.4.len() > m.log.join("\n").len()
                })
        {
            first = Some((
                seed,
                m.held.clone(),
                m.sent.clone(),
                m.got.clone(),
                m.log.join("\n"),
            ));
        }
    }
    if let Some((seed, held, sent, got, log)) = first {
        panic!(
            "{runs} runs: stuck {stuck}, wrong order {order}, busy {busy}; seed {seed} held {held:x?}\nsent {sent:x?}\ngot  {got:x?}\n{log}"
        );
    }
}
#[test]
fn no_clicks() {
    run(0, 6_000, 60);
}
#[test]
fn single_clicks() {
    run(1, 6_000, 60);
}
#[test]
fn clicks_with_focus_events() {
    run(3, 6_000, 60);
}
