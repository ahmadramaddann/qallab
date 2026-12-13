//! The recent copies, newest first. Kept in memory only.

use std::collections::VecDeque;
use std::fmt;

#[derive(Default)]
pub struct Clips {
    max: usize,
    items: VecDeque<String>,
}

/// Copied text must never reach a log.
impl fmt::Debug for Clips {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Clips")
            .field("items", &self.items.len())
            .finish_non_exhaustive()
    }
}

impl Clips {
    /// The longest copy that is kept.
    pub const MAX_CHARS: usize = 5_000;
    /// The most copies the setting can ask for.
    pub const MAX_ITEMS: usize = 100;

    /// Keeps up to `max` copies; none at all when `max` is 0.
    pub fn new(max: usize) -> Self {
        Self {
            max: max.min(Self::MAX_ITEMS),
            items: VecDeque::new(),
        }
    }

    /// Records a copy. `false` when it is not kept.
    pub fn add(&mut self, text: &str) -> bool {
        // Every way of writing a line break becomes `\n`, so that one is typed,
        // and counted when erasing, as one character.
        let text = text.replace("\r\n", "\n").replace(
            ['\r', '\u{b}', '\u{c}', '\u{85}', '\u{2028}', '\u{2029}'],
            "\n",
        );
        let text = without_trailing_breaks(&text);
        // Typed into a terminal, other control characters act as commands.
        let unsafe_to_type = |c: char| c.is_control() && c != '\n' && c != '\t';
        if self.max == 0
            || text.is_empty()
            || text.chars().count() > Self::MAX_CHARS
            || text.contains(unsafe_to_type)
        {
            return false;
        }
        self.items.retain(|item| item != text);
        self.items.push_front(text.to_owned());
        self.items.truncate(self.max);
        true
    }

    /// The copy `index` steps back; 0 is the newest.
    pub fn get(&self, index: usize) -> Option<&str> {
        self.items.get(index).map(String::as_str)
    }

    pub fn len(&self) -> usize {
        self.items.len()
    }

    pub fn is_empty(&self) -> bool {
        self.items.is_empty()
    }

    pub fn clear(&mut self) {
        self.items.clear();
    }

    /// Changes the limit, dropping the oldest copies beyond it.
    pub fn set_max(&mut self, max: usize) {
        self.max = max.min(Self::MAX_ITEMS);
        self.items.truncate(self.max);
    }
}

/// The text without the blank end that holds a line break: a copied whole line
/// ends in one, and typing it would run the line or send it.
fn without_trailing_breaks(text: &str) -> &str {
    let kept = text.trim_end().len();
    if text[kept..].contains('\n') {
        &text[..kept]
    } else {
        text
    }
}
