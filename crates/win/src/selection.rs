//! Reading the selected text.

/// Whether text copied by Ctrl+Insert can be trusted to be a real selection.
/// Editors that copy the whole line (or cell) when nothing is selected end it
/// with a line break.
pub fn usable_copy(text: &str) -> bool {
    !text.is_empty() && !text.ends_with(['\n', '\r'])
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Editors such as VS Code copy the whole line when nothing is selected,
    /// and Excel copies the cell. Typing that back would change unasked text.
    #[test]
    fn a_copied_whole_line_or_cell_is_not_a_selection() {
        assert!(usable_copy("hello"));
        assert!(usable_copy("two\r\nlines"));
        assert!(!usable_copy("a whole line\r\n"));
        assert!(!usable_copy("cell\n"));
        assert!(!usable_copy(""));
    }
}
