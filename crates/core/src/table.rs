//! What each key types in one keyboard layout.

use std::collections::HashMap;

use crate::keys::Stroke;

/// What a key produces.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KeyOut<'a> {
    /// One or more characters (Arabic لا is two on one key).
    Text(&'a str),
    /// A dead key: it combines with whatever comes next.
    Dead,
    Nothing,
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum Entry {
    Text(String),
    Dead,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct KeyTable {
    keys: HashMap<Stroke, Entry>,
}

impl KeyTable {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn set(&mut self, stroke: Stroke, text: &str) {
        if !text.is_empty() {
            self.keys.insert(stroke, Entry::Text(text.to_owned()));
        }
    }

    pub fn set_dead(&mut self, stroke: Stroke) {
        self.keys.insert(stroke, Entry::Dead);
    }

    pub fn get(&self, stroke: Stroke) -> KeyOut<'_> {
        match self.keys.get(&stroke) {
            Some(Entry::Text(text)) => KeyOut::Text(text),
            Some(Entry::Dead) => KeyOut::Dead,
            None => KeyOut::Nothing,
        }
    }

    /// Longest output matching the start of `text`; unshifted preferred.
    /// Returns the stroke and the bytes consumed.
    pub fn stroke_for(&self, text: &str) -> Option<(Stroke, usize)> {
        self.keys
            .iter()
            .filter_map(|(&stroke, entry)| match entry {
                Entry::Text(out) if text.starts_with(out.as_str()) => Some((stroke, out.len())),
                _ => None,
            })
            .min_by_key(|&(s, len)| (usize::MAX - len, s.shift, s.caps, s.altgr, s.scan))
    }

    /// Whether any key of this layout can type `c`.
    pub fn can_type(&self, c: char) -> bool {
        self.keys
            .values()
            .any(|entry| matches!(entry, Entry::Text(out) if out.contains(c)))
    }
}
