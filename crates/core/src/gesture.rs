//! Recognising the gesture that asks for a fix.

use std::collections::HashSet;

use crate::engine::Hotkey;
use crate::keys::{KeyInput, Modifier};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Trigger {
    DoubleShift,
    DoubleCtrl,
    /// Ctrl and Shift pressed together and let go, with nothing else.
    CtrlShift,
    /// As `CtrlShift`, with Alt and Shift.
    AltShift,
    /// One key, by scan code (Pause, Scroll Lock, F1 to F12).
    Key(u16),
    /// A key with modifiers. The engine recognises the press, because it keeps
    /// the key from the program; see [`Gestures::arm`].
    Combo(Hotkey),
}

impl Trigger {
    pub fn uses_alt(self) -> bool {
        match self {
            Self::AltShift => true,
            Self::Combo(key) => key.alt,
            _ => false,
        }
    }

    /// The scan code of the key in it, if it has one that is not a modifier.
    pub fn scan(self) -> Option<u16> {
        match self {
            Self::Key(scan) => Some(scan),
            Self::Combo(key) => Some(key.scan),
            _ => None,
        }
    }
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

/// One way of making a gesture: how, and what it asks for without and with the
/// selection modifier.
#[derive(Debug)]
struct Watch {
    how: How,
    plain: Option<Gesture>,
    modified: Option<Gesture>,
}

#[derive(Debug)]
enum How {
    Twice {
        tap: Modifier,
        select: Modifier,
        /// The tap key that is down now.
        pressing: Option<Tap>,
        /// The completed first tap.
        tapped: Option<Tap>,
    },
    Together {
        first: Modifier,
        /// The chord being made, until every modifier is up again.
        chord: Option<Chord>,
    },
    Key(u16),
}

/// A chord of `first` and Shift.
#[derive(Debug, Clone, Copy)]
struct Chord {
    since_ms: u64,
    first: bool,
    shift: bool,
    /// Something else happened, so it is not a tap of the chord.
    spoiled: bool,
}

impl Watch {
    fn new(trigger: Trigger, plain: Option<Gesture>, modified: Option<Gesture>) -> Option<Self> {
        let twice = |tap, select| How::Twice {
            tap,
            select,
            pressing: None,
            tapped: None,
        };
        let together = |first| How::Together { first, chord: None };
        let how = match trigger {
            Trigger::DoubleShift => twice(Modifier::Shift, Modifier::Ctrl),
            Trigger::DoubleCtrl => twice(Modifier::Ctrl, Modifier::Shift),
            Trigger::CtrlShift => together(Modifier::Ctrl),
            Trigger::AltShift => together(Modifier::Alt),
            Trigger::Key(scan) => How::Key(scan),
            Trigger::Combo(_) => return None,
        };
        Some(Self {
            how,
            plain,
            modified,
        })
    }
}

/// The gesture that converts a selection, and the key to hold while making it.
/// The same trigger for both means no choice was made.
pub fn selection_keys(word: Trigger, selection: Option<Trigger>) -> (Trigger, Option<Modifier>) {
    match selection.filter(|&chosen| chosen != word) {
        Some(chosen) => (chosen, None),
        None => match word {
            Trigger::DoubleCtrl => (word, Some(Modifier::Shift)),
            Trigger::DoubleShift | Trigger::Key(_) => (word, Some(Modifier::Ctrl)),
            _ => (Trigger::DoubleShift, Some(Modifier::Ctrl)),
        },
    }
}

/// What to listen for: the word's gesture, and the selection's. With no choice
/// for the selection it is the word's gesture with Ctrl held (Shift for double
/// Ctrl), or Ctrl with double Shift where holding one more key would not do.
fn watches(word: Trigger, selection: Option<Trigger>) -> Vec<Watch> {
    let fix = Some(Gesture::FixWord);
    let select = Some(Gesture::FixSelection);
    let watches = match selection.filter(|&chosen| chosen != word) {
        Some(chosen) => [
            Watch::new(word, fix, None),
            Watch::new(chosen, select, None),
        ],
        None => match word {
            Trigger::DoubleShift | Trigger::DoubleCtrl | Trigger::Key(_) => {
                [Watch::new(word, fix, select), None]
            }
            _ => [
                Watch::new(word, fix, None),
                Watch::new(Trigger::DoubleShift, None, select),
            ],
        },
    };
    watches.into_iter().flatten().collect()
}

#[derive(Debug)]
pub struct Gestures {
    window_ms: u64,
    held: HashSet<(u16, bool)>,
    watches: Vec<Watch>,
    /// A combination was pressed; it counts once every modifier is up.
    armed: Option<Gesture>,
}

impl Gestures {
    pub fn new(trigger: Trigger, double_tap_ms: u64) -> Self {
        Self::choosing(trigger, None, double_tap_ms)
    }

    pub fn choosing(word: Trigger, selection: Option<Trigger>, double_tap_ms: u64) -> Self {
        Self {
            window_ms: double_tap_ms,
            held: HashSet::new(),
            watches: watches(word, selection),
            armed: None,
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
        if k.down && k.modifier().is_none() {
            self.armed = None;
        }
        let held = Held {
            ctrl: self.holds(Modifier::Ctrl),
            shift: self.holds(Modifier::Shift),
            alt: self.holds(Modifier::Alt),
            win: self.holds(Modifier::Win),
        };
        let window_ms = self.window_ms;
        let mut fired = None;
        for watch in &mut self.watches {
            let modified = match &mut watch.how {
                How::Twice {
                    tap,
                    select,
                    pressing,
                    tapped,
                } => double_tap(
                    k,
                    *tap,
                    held.has(*select),
                    held,
                    pressing,
                    tapped,
                    window_ms,
                ),
                How::Together { first, chord } => together(k, *first, held, chord, window_ms),
                How::Key(scan) => {
                    (k.down && k.scan == *scan && !k.extended && !held.alt && !held.win)
                        .then_some(held.ctrl)
                }
            };
            if let Some(modified) = modified {
                fired = fired.or(if modified {
                    watch.modified
                } else {
                    watch.plain
                });
            }
        }
        if !k.down && k.modifier().is_some() && !held.any() {
            fired = self.armed.take().or(fired);
        }
        fired
    }

    /// A combination for `gesture` was pressed. It is reported when the last
    /// modifier is let go, so that nothing is typed while one is held.
    pub fn arm(&mut self, gesture: Gesture) {
        self.armed = Some(gesture);
    }

    /// Whether a chord or a combination is still on its way.
    pub fn pending(&self) -> bool {
        self.armed.is_some()
            || self.watches.iter().any(|watch| {
                matches!(watch.how, How::Together { chord: Some(c), .. }
                    if c.first && c.shift && !c.spoiled)
            })
    }

    /// Whether one of the single-key gestures is this key.
    pub fn is_key(&self, scan: u16) -> bool {
        self.watches
            .iter()
            .any(|watch| matches!(watch.how, How::Key(key) if key == scan))
    }

    /// A mouse click or a change of focus breaks a gesture in progress.
    pub fn cancel(&mut self) {
        self.armed = None;
        for watch in &mut self.watches {
            match &mut watch.how {
                How::Twice {
                    pressing, tapped, ..
                } => {
                    *pressing = None;
                    *tapped = None;
                }
                How::Together { chord, .. } => {
                    if let Some(chord) = chord {
                        chord.spoiled = true;
                    }
                }
                How::Key(_) => {}
            }
        }
    }

    /// Forgets which keys are down, for when releases may have been missed.
    pub fn release_all(&mut self) {
        self.held.clear();
        self.cancel();
        for watch in &mut self.watches {
            if let How::Together { chord, .. } = &mut watch.how {
                *chord = None;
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
}

/// The modifiers down after an event.
#[derive(Debug, Clone, Copy)]
struct Held {
    ctrl: bool,
    shift: bool,
    alt: bool,
    win: bool,
}

impl Held {
    fn has(self, modifier: Modifier) -> bool {
        match modifier {
            Modifier::Ctrl => self.ctrl,
            Modifier::Shift => self.shift,
            Modifier::Alt => self.alt,
            Modifier::Win => self.win,
        }
    }

    fn any(self) -> bool {
        self.ctrl || self.shift || self.alt || self.win
    }
}

/// `Some(modified)` when this event completes a double tap of `tap`.
fn double_tap(
    k: &KeyInput,
    tap: Modifier,
    selecting: bool,
    held: Held,
    pressing: &mut Option<Tap>,
    tapped: &mut Option<Tap>,
    window_ms: u64,
) -> Option<bool> {
    if k.modifier() != Some(tap) {
        // Releasing a letter typed just before the taps is harmless; any
        // other key, or a modifier changing, is not.
        if k.down || k.modifier().is_some() {
            *pressing = None;
            *tapped = None;
        }
        return None;
    }
    if k.down {
        if held.alt || held.win || pressing.is_some() {
            *pressing = None;
            *tapped = None;
            return None;
        }
        if tapped.is_some_and(|first| first.key != k.id()) {
            *tapped = None;
        }
        *pressing = Some(Tap {
            key: k.id(),
            time_ms: k.time_ms,
            modified: selecting,
        });
        return None;
    }
    let press = pressing.take().filter(|p| p.key == k.id())?;
    if k.time_ms.saturating_sub(press.time_ms) > window_ms {
        *tapped = None;
        return None;
    }
    match tapped.take() {
        Some(first)
            if first.key == press.key
                && first.modified == press.modified
                && k.time_ms.saturating_sub(first.time_ms) <= window_ms =>
        {
            Some(press.modified)
        }
        _ => {
            *tapped = Some(Tap {
                time_ms: k.time_ms,
                ..press
            });
            None
        }
    }
}

/// `Some(false)` when this event completes a tap of `first` with Shift: each
/// pressed once, nothing else touched, and all let go soon.
fn together(
    k: &KeyInput,
    first: Modifier,
    held: Held,
    chord: &mut Option<Chord>,
    window_ms: u64,
) -> Option<bool> {
    let Some(modifier) = k.modifier() else {
        if let Some(chord) = chord {
            chord.spoiled |= k.down;
        }
        return None;
    };
    if k.down {
        let new = Chord {
            since_ms: k.time_ms,
            first: false,
            shift: false,
            spoiled: false,
        };
        let chord = chord.get_or_insert(new);
        let seen = if modifier == first {
            &mut chord.first
        } else if modifier == Modifier::Shift {
            &mut chord.shift
        } else {
            chord.spoiled = true;
            return None;
        };
        chord.spoiled |= std::mem::replace(seen, true);
        return None;
    }
    if held.any() {
        return None;
    }
    let chord = chord.take()?;
    // Two keys take longer than one, so twice the time of a tap.
    let quick = k.time_ms.saturating_sub(chord.since_ms) <= 2 * window_ms;
    (chord.first && chord.shift && !chord.spoiled && quick).then_some(false)
}
