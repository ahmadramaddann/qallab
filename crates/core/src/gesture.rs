//! Recognising the gesture that asks for a fix.

use std::collections::HashSet;

use crate::keys::{KeyInput, Modifier};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Trigger {
    DoubleShift,
    DoubleCtrl,
    /// One key, by scan code (Pause, Scroll Lock, F1 to F12).
    Key(u16),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Gesture {
    FixWord,
    FixSelection,
}

/// One half of a double tap.
#[derive(Debug, Clone, Copy)]
struct Tap {
    key: (u16, bool),
    /// Press time while the key is down, release time afterwards.
    time_ms: u64,
    /// Whether the selection modifier was held.
    modified: bool,
}

#[derive(Debug)]
pub struct Gestures {
    trigger: Trigger,
    window_ms: u64,
    held: HashSet<(u16, bool)>,
    /// The tap key that is down now.
    pressing: Option<Tap>,
    /// The completed first tap.
    tapped: Option<Tap>,
}

impl Gestures {
    pub fn new(trigger: Trigger, double_tap_ms: u64) -> Self {
        Self {
            trigger,
            window_ms: double_tap_ms,
            held: HashSet::new(),
            pressing: None,
            tapped: None,
        }
    }

    /// Feeds one event; returns a gesture when this event completes one.
    pub fn key(&mut self, k: &KeyInput) -> Option<Gesture> {
        let repeat = if k.down {
            !self.held.insert(k.id())
        } else {
            self.held.remove(&k.id());
            false
        };
        if repeat {
            return None;
        }
        match self.trigger {
            Trigger::Key(scan) => self.single_key(k, scan),
            Trigger::DoubleShift => self.double_tap(k, Modifier::Shift, Modifier::Ctrl),
            Trigger::DoubleCtrl => self.double_tap(k, Modifier::Ctrl, Modifier::Shift),
        }
    }

    /// A mouse click or a change of focus breaks a gesture in progress.
    pub fn cancel(&mut self) {
        self.pressing = None;
        self.tapped = None;
    }

    /// Forgets which keys are down, for when releases may have been missed.
    pub fn release_all(&mut self) {
        self.held.clear();
        self.cancel();
    }

    fn single_key(&self, k: &KeyInput, scan: u16) -> Option<Gesture> {
        if !k.down || k.scan != scan || k.extended || self.blocked() {
            return None;
        }
        Some(Self::gesture(self.holds(Modifier::Ctrl)))
    }

    fn double_tap(&mut self, k: &KeyInput, tap: Modifier, select: Modifier) -> Option<Gesture> {
        if k.modifier() != Some(tap) {
            // Releasing a letter typed just before the taps is harmless; any
            // other key, or a modifier changing, is not.
            if k.down || k.modifier().is_some() {
                self.cancel();
            }
            return None;
        }
        if k.down {
            if self.blocked() || self.pressing.is_some() {
                self.cancel();
                return None;
            }
            if self.tapped.is_some_and(|first| first.key != k.id()) {
                self.tapped = None;
            }
            self.pressing = Some(Tap {
                key: k.id(),
                time_ms: k.time_ms,
                modified: self.holds(select),
            });
            return None;
        }
        let press = self.pressing.take().filter(|p| p.key == k.id())?;
        if k.time_ms.saturating_sub(press.time_ms) > self.window_ms {
            self.tapped = None;
            return None;
        }
        match self.tapped.take() {
            Some(first)
                if first.key == press.key
                    && first.modified == press.modified
                    && k.time_ms.saturating_sub(first.time_ms) <= self.window_ms =>
            {
                Some(Self::gesture(press.modified))
            }
            _ => {
                self.tapped = Some(Tap {
                    time_ms: k.time_ms,
                    ..press
                });
                None
            }
        }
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

    fn blocked(&self) -> bool {
        self.holds(Modifier::Alt) || self.holds(Modifier::Win)
    }

    fn gesture(selection: bool) -> Gesture {
        if selection {
            Gesture::FixSelection
        } else {
            Gesture::FixWord
        }
    }
}
