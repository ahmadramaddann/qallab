//! WIN-21: a shortcut looked up while held keys are still being sent on.
mod common;

use common::{US, layouts, now};
use qallap_core::engine::{Engine, Options};
use qallap_core::gate::Verdict;
use qallap_core::keys::{KeyInput, scan};
use qallap_core::session::{Job, Origin, Session, Work};
use qallap_core::shortcuts::parse_shortcuts;

struct Run {
    session: Session,
    ms: u64,
    jobs: Vec<Job>,
    /// What the program received: scan code, and whether it went down.
    got: Vec<(u16, bool)>,
}

impl Run {
    fn new() -> Self {
        let mut engine = Engine::new(Options::default(), Some(layouts()));
        engine.set_layout(US);
        Self {
            session: Session::new(engine),
            ms: 1000,
            jobs: Vec::new(),
            got: Vec::new(),
        }
    }

    fn event(&mut self, scan: u16, down: bool, origin: Origin) {
        self.ms += 5;
        let key = KeyInput {
            scan,
            down,
            time_ms: self.ms,
            ..KeyInput::default()
        };
        let (verdict, job) = self.session.key(key, origin, None);
        self.jobs.extend(job);
        if verdict == Verdict::Pass {
            self.got.push((scan, down));
        }
    }

    fn tap(&mut self, scan: u16) {
        self.event(scan, true, Origin::Keyboard);
        self.event(scan, false, Origin::Keyboard);
    }
}

#[test]
fn a_lookup_answered_during_a_replay_keeps_the_order() {
    let mut run = Run::new();
    for scan in [0x26, 0x2F, 0x19, scan::LSHIFT, scan::LSHIFT] {
        run.tap(scan);
    }
    run.got.clear();
    let typed = [
        scan::SPACE,
        scan::EQUALS,
        0x1E,
        scan::SPACE,
        0x23,
        0x17,
        0x26,
    ];
    for scan in typed {
        run.tap(scan);
    }
    let fix = run.jobs.remove(0);
    let replay = run.session.done(fix.ticket, run.ms).unwrap();
    let Work::Replay(keys) = replay.work else {
        panic!("nothing was held");
    };
    let mut since_asked = 0;
    for key in keys {
        run.event(key.scan, key.down, Origin::Replay);
        since_asked += usize::from(!run.jobs.is_empty());
        if since_asked == 3 {
            // The answer comes in the middle of the replay.
            let lookup = run.jobs.remove(0);
            let list = parse_shortcuts("a = x");
            let job = run
                .session
                .lookup_answer(lookup.ticket, &list, now(), run.ms);
            run.jobs.extend(job);
            since_asked = usize::MAX / 2;
        }
    }
    let _ = run.session.done(replay.ticket, run.ms);
    let expansion = run.jobs.remove(0);
    let mut next = run.session.done(expansion.ticket, run.ms);
    while let Some(Job {
        ticket,
        work: Work::Replay(keys),
        ..
    }) = next
    {
        for key in keys {
            run.event(key.scan, key.down, Origin::Replay);
        }
        next = run.session.done(ticket, run.ms);
    }
    let pressed: Vec<u16> = run.got.iter().filter(|e| e.1).map(|e| e.0).collect();
    assert_eq!(pressed, typed);
}
