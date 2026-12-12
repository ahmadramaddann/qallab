//! Saving the clipboard and putting it back.

/// Whether a clipboard format is a memory block that can be copied byte for
/// byte. The others are GDI handles or belong to the program that put them
/// there; Windows recreates bitmaps from the DIB.
pub fn is_memory_format(format: u32) -> bool {
    !matches!(
        format,
        2 | 3 | 9 | 14 | 0x80 | 0x82 | 0x83 | 0x8E | 0x200..=0x3FF
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_memory_block_formats_are_saved() {
        // Text, Unicode text, DIB, file list, and a registered format.
        for format in [1, 13, 8, 15, 0xC012] {
            assert!(is_memory_format(format), "{format:#x}");
        }
        // Bitmap, metafiles, palette, owner display, private and GDI handles.
        for format in [
            2, 3, 9, 14, 0x80, 0x82, 0x83, 0x8E, 0x200, 0x2FF, 0x300, 0x3FF,
        ] {
            assert!(!is_memory_format(format), "{format:#x}");
        }
    }
}
