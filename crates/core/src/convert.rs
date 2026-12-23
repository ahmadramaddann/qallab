//! Turning text typed in one layout into what the same keys type in another.

use crate::keys::Stroke;
use crate::table::{KeyOut, KeyTable};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Direction {
    AToB,
    BToA,
}

/// What `strokes` type in `to`, or `None` if any of them has no plain text there.
pub fn convert_strokes(strokes: &[Stroke], to: &KeyTable) -> Option<String> {
    let mut out = String::new();
    for &stroke in strokes {
        match to.get(stroke) {
            KeyOut::Text(text) => out.push_str(text),
            KeyOut::Dead | KeyOut::Nothing => return None,
        }
    }
    Some(out)
}

/// Converts character by character; anything `from` cannot type is left as it is.
pub fn convert_text(text: &str, from: &KeyTable, to: &KeyTable) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(first) = rest.chars().next() {
        let converted = from
            .stroke_for(rest)
            .and_then(|(stroke, len)| match to.get(stroke) {
                KeyOut::Text(new) => Some((new, len)),
                KeyOut::Dead | KeyOut::Nothing => None,
            });
        match converted {
            Some((new, len)) => {
                out.push_str(new);
                rest = &rest[len..];
            }
            None => {
                out.push(first);
                rest = &rest[first.len_utf8()..];
            }
        }
    }
    out
}

/// Which way to convert, counting only characters that one of the two tables can type.
pub fn direction(text: &str, a: &KeyTable, b: &KeyTable) -> Option<Direction> {
    let (mut only_a, mut only_b) = (0usize, 0usize);
    for c in text.chars() {
        match (a.can_type(c), b.can_type(c)) {
            (true, false) => only_a += 1,
            (false, true) => only_b += 1,
            _ => {}
        }
    }
    match only_a.cmp(&only_b) {
        std::cmp::Ordering::Greater => Some(Direction::AToB),
        std::cmp::Ordering::Less => Some(Direction::BToA),
        std::cmp::Ordering::Equal => None,
    }
}
