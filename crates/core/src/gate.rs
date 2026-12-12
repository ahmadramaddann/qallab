//! Holding back the keys typed while a replacement is being written, so they
//! land after it and not in the middle of it.

use std::collections::HashSet;

use crate::keys::KeyInput;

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
    /// A replacement has been asked for and its held keys not yet taken back.
    acting: bool,
    /// Keys the program currently believes are down.
    down: HashSet<(u16, bool)>,
    /// Keys whose press is held or on its way back to the program.
    pending: HashSet<(u16, bool)>,
    held: Vec<KeyInput>,
    /// How many of `held` are replayed keys taken back, which go first.
    requeued: usize,
}

impl Gate {
    /// The longest the keyboard is ever held.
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
        if k.down {
            if self.down.contains(&id) && !self.pending.contains(&id) {
                // Auto-repeat of a key that is already down: drop it. Sent
                // after the real release, it would leave the key stuck.
                return Verdict::Hold;
            }
            self.pending.insert(id);
        } else if self.down.contains(&id) || !self.pending.contains(&id) {
            self.deliver(k);
            return Verdict::Pass;
        }
        self.held.push(*k);
        Verdict::Hold
    }

    /// One of the held keys, coming back through the hook.
    pub fn replayed(&mut self, k: &KeyInput) -> Verdict {
        if self.acting && self.holding(k.time_ms) {
            if k.down {
                self.pending.insert(k.id());
            }
            self.held.insert(self.requeued, *k);
            self.requeued += 1;
            return Verdict::Hold;
        }
        self.deliver(k);
        Verdict::Pass
    }

    /// Starts holding, for at most [`LIMIT_MS`](Self::LIMIT_MS) from now.
    pub fn close(&mut self, now_ms: u64) {
        self.closed_at = Some(now_ms);
        self.acting = true;
        self.requeued = 0;
    }

    /// Takes the held events, to be replayed. The gate stays closed.
    pub fn drain(&mut self) -> Vec<KeyInput> {
        self.acting = false;
        self.requeued = 0;
        std::mem::take(&mut self.held)
    }

    /// Lets everything through again. Drain first, or held keys are lost.
    pub fn open(&mut self) {
        self.closed_at = None;
        self.acting = false;
        self.requeued = 0;
        self.pending.clear();
        self.held.clear();
    }

    /// Forgets which keys are down, for when releases may have been missed.
    pub fn forget_down(&mut self) {
        self.down.clear();
    }

    /// Whether the gate has been closed for too long and must be opened.
    pub fn expired(&self, now_ms: u64) -> bool {
        self.closed_at
            .is_some_and(|at| now_ms.saturating_sub(at) > Self::LIMIT_MS)
    }

    fn holding(&self, now_ms: u64) -> bool {
        self.closed_at.is_some() && !self.expired(now_ms)
    }

    fn deliver(&mut self, k: &KeyInput) {
        let id = k.id();
        if k.down {
            self.down.insert(id);
        } else {
            self.down.remove(&id);
        }
        self.pending.remove(&id);
    }
}
