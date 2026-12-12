//! US and Arabic 101 fixtures shared by the tests.
#![allow(dead_code)]

use qallab_core::keys::Stroke;
use qallab_core::table::KeyTable;

/// Scan codes of the printable keys, in the same order as the strings below.
const ROWS: [&[u16]; 4] = [
    &[
        0x29, 0x02, 0x03, 0x04, 0x05, 0x06, 0x07, 0x08, 0x09, 0x0A, 0x0B, 0x0C, 0x0D,
    ],
    &[
        0x10, 0x11, 0x12, 0x13, 0x14, 0x15, 0x16, 0x17, 0x18, 0x19, 0x1A, 0x1B, 0x2B,
    ],
    &[
        0x1E, 0x1F, 0x20, 0x21, 0x22, 0x23, 0x24, 0x25, 0x26, 0x27, 0x28,
    ],
    &[0x2C, 0x2D, 0x2E, 0x2F, 0x30, 0x31, 0x32, 0x33, 0x34, 0x35],
];

const US_PLAIN: [&str; 4] = [
    "`1234567890-=",
    "qwertyuiop[]\\",
    "asdfghjkl;'",
    "zxcvbnm,./",
];
const US_SHIFT: [&str; 3] = ["QWERTYUIOP{}|", "ASDFGHJKL:\"", "ZXCVBNM<>?"];

const AR_PLAIN: [&[&str]; 4] = [
    &[
        "ذ", "1", "2", "3", "4", "5", "6", "7", "8", "9", "0", "-", "=",
    ],
    &[
        "ض", "ص", "ث", "ق", "ف", "غ", "ع", "ه", "خ", "ح", "ج", "د", "\\",
    ],
    &["ش", "س", "ي", "ب", "ل", "ا", "ت", "ن", "م", "ك", "ط"],
    &["ئ", "ء", "ؤ", "ر", "لا", "ى", "ة", "و", "ز", "ظ"],
];
const AR_SHIFT: [&[&str]; 3] = [
    &[
        "\u{64E}", "\u{64B}", "\u{64F}", "\u{64C}", "لإ", "إ", "‘", "÷", "×", "؛", "<", ">", "|",
    ],
    &[
        "\u{650}", "\u{64D}", "]", "[", "لأ", "أ", "ـ", "،", "/", ":", "\"",
    ],
    &["~", "\u{652}", "}", "{", "لآ", "آ", "’", ",", ".", "؟"],
];

pub fn stroke(scan: u16) -> Stroke {
    Stroke {
        scan,
        ..Stroke::default()
    }
}

pub fn shifted(scan: u16) -> Stroke {
    Stroke {
        scan,
        shift: true,
        ..Stroke::default()
    }
}

fn common(table: &mut KeyTable) {
    table.set(stroke(0x39), " ");
    table.set(stroke(0x56), "\\");
    table.set(
        Stroke {
            scan: 0x12,
            altgr: true,
            ..Stroke::default()
        },
        "€",
    );
}

pub fn us() -> KeyTable {
    let mut table = KeyTable::new();
    for (row, chars) in ROWS.iter().zip(US_PLAIN) {
        for (&scan, c) in row.iter().zip(chars.chars()) {
            table.set(stroke(scan), &c.to_string());
        }
    }
    for (row, chars) in ROWS[1..].iter().zip(US_SHIFT) {
        for (&scan, c) in row.iter().zip(chars.chars()) {
            table.set(shifted(scan), &c.to_string());
        }
    }
    common(&mut table);
    table
}

pub fn arabic101() -> KeyTable {
    let mut table = KeyTable::new();
    for (row, texts) in ROWS.iter().zip(AR_PLAIN) {
        for (&scan, text) in row.iter().zip(texts) {
            table.set(stroke(scan), text);
        }
    }
    for (row, texts) in ROWS[1..].iter().zip(AR_SHIFT) {
        for (&scan, text) in row.iter().zip(texts) {
            table.set(shifted(scan), text);
        }
    }
    common(&mut table);
    table
}
