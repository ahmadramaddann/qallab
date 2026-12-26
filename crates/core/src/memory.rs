//! The word being typed, as keys and as the characters they produced.

use std::fmt;

use crate::keys::Stroke;

/// Longer than this without a space and the word is forgotten.
const MAX_STROKES: usize = 100;

#[derive(Clone, Default)]
pub struct Word {
    keys: Vec<(Stroke, String)>,
    /// Set when part of the word is no longer known: nothing more is kept
    /// until the next space.
    spoiled: bool,
}

/// Typed text must never reach a log, so only the length is shown.
impl fmt::Debug for Word {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Word")
            .field("strokes", &self.keys.len())
            .finish()
    }
}

impl Word {
    /// Records a key and what it typed. A non-space after a space starts a new word.
    pub fn push(&mut self, stroke: Stroke, typed: &str) {
        let space = typed == " ";
        if self.spoiled {
            if space {
                self.clear();
            }
            return;
        }
        if !space && self.ends_with_space() {
            self.keys.clear();
        }
        if self.keys.len() == MAX_STROKES {
            if space {
                self.clear();
            } else {
                self.spoil();
            }
            return;
        }
        self.keys.push((stroke, typed.to_owned()));
    }

    /// Removes one character. A key that typed several cannot be split, so the
    /// word is forgotten instead.
    pub fn backspace(&mut self) {
        match self.keys.last() {
            Some((_, typed)) if typed.chars().count() > 1 => self.spoil(),
            Some(_) => {
                self.keys.pop();
            }
            None => {}
        }
    }

    /// Forgets the word; the next key starts a new one.
    pub fn clear(&mut self) {
        self.keys.clear();
        self.spoiled = false;
    }

    /// Forgets the word, including whatever is typed up to the next space.
    pub fn spoil(&mut self) {
        self.keys.clear();
        self.spoiled = true;
    }

    pub fn is_empty(&self) -> bool {
        self.keys.is_empty()
    }

    pub fn typed(&self) -> String {
        self.keys.iter().map(|(_, typed)| typed.as_str()).collect()
    }

    /// Characters (Unicode scalar values) on screen: what a replacement erases.
    pub fn char_count(&self) -> usize {
        self.keys
            .iter()
            .map(|(_, typed)| typed.chars().count())
            .sum()
    }

    /// Drops the first `keys` keys and returns how many characters they typed.
    pub fn split_to(&mut self, keys: usize) -> usize {
        let keys = keys.min(self.keys.len());
        self.keys
            .drain(..keys)
            .map(|(_, typed)| typed.chars().count())
            .sum()
    }

    pub fn strokes(&self) -> Vec<Stroke> {
        self.keys.iter().map(|&(stroke, _)| stroke).collect()
    }

    fn ends_with_space(&self) -> bool {
        self.keys.last().is_some_and(|(_, typed)| typed == " ")
    }
}
