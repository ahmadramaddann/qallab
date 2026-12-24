//! Holding back the keys typed while a replacement is being written, so they
//! land after it and not in the middle of it.

use std::collections::HashSet;

use crate::keys::{KeyInput, Modifier};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Verdict {
    /// Let the program receive the key.
    Pass,
    /// Keep it from the program. Do not send it on.
    Hold,
}

#[derive(Debug, Default)]
pub struct Gate {
    closed_at: Option<u64>,
    /// How long it may stay closed.
    limit_ms: u64,
    /// A replacement has been asked for and its held keys not yet taken back.
    acting: bool,
    /// Keys the program currently believes are down.
    down: HashSet<(u16, bool)>,
    /// Keys lifted so that text could be typed: down on the keyboard, up for
    /// the program.
    lifted: HashSet<(u16, bool)>,
    /// Events waiting to be sent on, in the order they happened.
    held: Vec<KeyInput>,
    /// Events handed out to be replayed and not yet back through the hook.
    returning: Vec<KeyInput>,
    /// How many of `held` are replayed keys taken back, which go first.
    requeued: usize,
}

impl Gate {
    /// The longest the keyboard is held, unless a longer time is asked for.
    pub const LIMIT_MS: u64 = 500;

    pub fn new() -> Self {
        Self::default()
    }

    /// A key from the keyboard. Always tracks which keys are down.
    pub fn observe(&mut self, k: &KeyInput) -> Verdict {
        if !self.holding(k.time_ms) {
            self.deliver(k);
            return Verdict::Pass;
        }
        let id = k.id();
        let waiting = self
            .held
            .iter()
            .chain(&self.returning)
            .any(|e| e.id() == id);
        if k.down {
            if self.down.contains(&id) && !waiting {
                // Auto-repeat of a key that is already down: drop it. Sent
                // after the real release, it would leave the key stuck.
                return Verdict::Hold;
            }
        } else {
            // A release may pass only if it overtakes nothing: Shift let go
            // ahead of a held letter would leave the letter in lower case.
            let in_order = self.held.is_empty() && self.returning.is_empty();
            let known = self.down.contains(&id) || self.lifted.contains(&id) || waiting;
            if in_order || !known {
                self.deliver(k);
                return Verdict::Pass;
            }
        }
        self.held.push(*k);
        Verdict::Hold
    }

    /// One of the held keys, coming back through the hook.
    pub fn replayed(&mut self, k: &KeyInput) -> Verdict {
        if let Some(at) = self
            .returning
            .iter()
            .position(|e| e.id() == k.id() && e.down == k.down)
        {
            self.returning.remove(at);
        }
        if self.acting && self.holding(k.time_ms) {
            self.held.insert(self.requeued, *k);
            self.requeued += 1;
            return Verdict::Hold;
        }
        self.deliver(k);
        Verdict::Pass
    }

    /// Starts holding, for at most [`LIMIT_MS`](Self::LIMIT_MS) from now. If
    /// keys are already waiting, their wait is not made longer.
    pub fn close(&mut self, now_ms: u64) {
        self.close_for(now_ms, Self::LIMIT_MS);
    }

    /// As [`close`](Self::close), for a job that needs longer to type.
    pub fn close_for(&mut self, now_ms: u64, limit_ms: u64) {
        match self.closed_at {
            Some(at) if !(self.held.is_empty() && self.returning.is_empty()) => {
                // A wait already running is only ever cut short, so a long job
                // does not leave its long limit to the one after it.
                let from_now = now_ms.saturating_sub(at) + limit_ms;
                self.limit_ms = self.limit_ms.min(from_now);
                self.acting = true;
            }
            _ => self.extend_for(now_ms, limit_ms),
        }
    }

    /// As [`close_for`](Self::close_for), but the limit starts again even when
    /// keys are already waiting.
    pub fn extend_for(&mut self, now_ms: u64, limit_ms: u64) {
        self.closed_at = Some(now_ms);
        self.limit_ms = limit_ms;
        self.acting = true;
    }

    /// Lets go of Ctrl, Alt and Shift on the program's behalf. Returns the
    /// releases to send, Alt first so that no menu opens.
    ///
    /// Keys lifted before are included: the job that was to release them may
    /// have been cancelled, and a second release does no harm.
    pub fn lift(&mut self) -> Vec<KeyInput> {
        let held: HashSet<_> = self.down.union(&self.lifted).copied().collect();
        let keys = modifiers(&held, false);
        for key in &keys {
            self.down.remove(&key.id());
            self.lifted.insert(key.id());
        }
        keys
    }

    pub fn has_lifted(&self) -> bool {
        !self.lifted.is_empty()
    }

    /// Gives up on pressing the lifted keys again: they may have been let go
    /// where we could not see it.
    pub fn forget_lifted(&mut self) {
        self.lifted.clear();
    }

    /// Takes back a press that was just let through, and queues the lifted keys
    /// ahead of it. All of them then wait to be drained.
    pub fn press_again(&mut self, k: KeyInput) {
        self.down.remove(&k.id());
        let mut keys = modifiers(&self.lifted, true);
        keys.reverse(); // Ctrl before Alt
        keys.push(k);
        self.lifted.clear();
        self.extend_for(k.time_ms, Self::LIMIT_MS);
        self.requeued = keys.len();
        self.held.splice(0..0, keys);
    }

    /// Takes the held events, to be replayed. The gate stays closed.
    pub fn drain(&mut self) -> Vec<KeyInput> {
        self.acting = false;
        self.requeued = 0;
        self.returning.clone_from(&self.held);
        std::mem::take(&mut self.held)
    }

    /// The replayed keys have all been sent; any not seen never will be.
    pub fn all_returned(&mut self) {
        self.returning.clear();
    }

    /// Lets everything through again. Drain first, or held keys are lost.
    pub fn open(&mut self) {
        self.closed_at = None;
        self.acting = false;
        self.requeued = 0;
        self.held.clear();
        self.returning.clear();
    }

    /// Forgets which keys are down, for when releases may have been missed.
    pub fn forget_down(&mut self) {
        self.down.clear();
        self.lifted.clear();
    }

    /// Whether the gate has been closed for too long and must be opened.
    pub fn expired(&self, now_ms: u64) -> bool {
        self.closed_at
            .is_some_and(|at| now_ms.saturating_sub(at) > self.limit_ms)
    }

    /// Whether keys are held and the gate was closed more than `ms` ago.
    pub fn kept_waiting(&self, ms: u64, now_ms: u64) -> bool {
        !self.held.is_empty()
            && self
                .closed_at
                .is_some_and(|at| now_ms.saturating_sub(at) > ms)
    }

    /// How long the gate may stay closed, counted from when it last closed.
    pub fn limit_ms(&self) -> u64 {
        self.limit_ms
    }

    /// When the gate will open by itself, if it is closed.
    pub fn deadline(&self) -> Option<u64> {
        self.closed_at.map(|at| at + self.limit_ms)
    }

    fn holding(&self, now_ms: u64) -> bool {
        self.closed_at.is_some() && !self.expired(now_ms)
    }

    fn deliver(&mut self, k: &KeyInput) {
        // Pressed or let go, the program now agrees with the keyboard.
        self.lifted.remove(&k.id());
        if k.down {
            self.down.insert(k.id());
        } else {
            self.down.remove(&k.id());
        }
    }
}

/// The Ctrl, Alt and Shift keys among these, Alt first and Ctrl last.
fn modifiers(ids: &HashSet<(u16, bool)>, down: bool) -> Vec<KeyInput> {
    let mut keys: Vec<(u8, KeyInput)> = ids
        .iter()
        .filter_map(|&(scan, extended)| {
            let key = KeyInput {
                scan,
                extended,
                down,
                ..KeyInput::default()
            };
            let rank = match key.modifier()? {
                Modifier::Alt => 0,
                Modifier::Shift => 1,
                Modifier::Ctrl => 2,
                Modifier::Win => return None,
            };
            Some((rank, key))
        })
        .collect();
    keys.sort_by_key(|(rank, key)| (*rank, key.id()));
    keys.into_iter().map(|(_, key)| key).collect()
}
