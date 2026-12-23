#!/usr/bin/python3
"""Writes crates/wasm/src/tables.rs from this computer's keyboard data.

    gen_tables.py           write the file
    gen_tables.py --check   exit 1 if the file differs from what would be written
"""
import ctypes as C
import json
import pathlib
import re
import subprocess
import sys
import unicodedata

ROOT = pathlib.Path(__file__).resolve().parent.parent
OUT = ROOT / "crates/wasm/src/tables.rs"
LAYOUTS = ("us", "gb", "ara")
DEAD = "\0"
SHIFT_CAPS = ((0, 0), (1, 0), (0, 1), (1, 1))


class Names(C.Structure):
    _fields_ = [(n, C.c_char_p) for n in ("rules", "model", "layout", "variant", "options")]


xkb = C.CDLL("libxkbcommon.so.0")
for name, result, args in (
    ("xkb_context_new", C.c_void_p, [C.c_int]),
    ("xkb_keymap_new_from_names", C.c_void_p, [C.c_void_p, C.POINTER(Names), C.c_int]),
    ("xkb_keymap_mod_get_index", C.c_uint32, [C.c_void_p, C.c_char_p]),
    ("xkb_state_new", C.c_void_p, [C.c_void_p]),
    ("xkb_state_update_mask", C.c_int, [C.c_void_p] + [C.c_uint32] * 6),
    ("xkb_state_key_get_utf8", C.c_int, [C.c_void_p, C.c_uint32, C.c_char_p, C.c_size_t]),
    ("xkb_state_key_get_syms", C.c_int,
     [C.c_void_p, C.c_uint32, C.POINTER(C.POINTER(C.c_uint32))]),
):
    function = getattr(xkb, name)
    function.restype, function.argtypes = result, args


def typing_scans():
    """The keys `core` treats as typing, read from its source."""
    source = (ROOT / "crates/core/src/keys.rs").read_text()
    body = re.search(r"TYPING_SCANS: &\[u16\] = &\[(.*?)\];", source, re.S).group(1)
    return [int(code, 16) for code in re.findall(r"0x[0-9A-F]+", body)]


def typed(state, scan):
    # Linux key codes equal the scan codes here; xkb adds 8.
    symbols = C.POINTER(C.c_uint32)()
    count = xkb.xkb_state_key_get_syms(state, scan + 8, C.byref(symbols))
    if any(0xFE50 <= symbols[i] <= 0xFE93 for i in range(count)):
        return DEAD
    buffer = C.create_string_buffer(64)
    xkb.xkb_state_key_get_utf8(state, scan + 8, buffer, 64)
    text = buffer.value.decode()
    if any(unicodedata.category(c) == "Cc" for c in text):
        return ""
    # Programs receive the two letters of lam-alef, not the joined form.
    return "".join(unicodedata.normalize("NFKC", c) if "\ufef5" <= c <= "\ufefc" else c
                   for c in text)


def literal(text):
    if text == DEAD:
        return "DEAD"
    # Marks and signs that could hide in the source are written as numbers.
    out = "".join(c if c.isascii() or unicodedata.category(c) == "Lo" else f"\\u{{{ord(c):x}}}"
                  for c in json.dumps(text, ensure_ascii=False)[1:-1])
    return f'"{out}"'


def generate():
    context = xkb.xkb_context_new(0)
    scans = typing_scans()
    lines = [
        "//! What each key types in Ubuntu's layouts.",
        "//! Written by `linux/gen_tables.py`; do not edit.",
        "",
        "use qallap_core::keys::{Stroke, TYPING_SCANS};",
        "use qallap_core::table::KeyTable;",
        "",
        "const DEAD: &str = \"\\0\";",
        "",
        f"type Keys = [&'static str; {len(scans)}];",
        "",
        "/// One layout, in the order of `TYPING_SCANS`: plain, Shift, Caps Lock, both.",
        "type Layout = [Keys; 4];",
        "",
    ]
    for layout in LAYOUTS:
        names = Names(b"evdev", b"pc105", layout.encode(), b"", b"")
        keymap = xkb.xkb_keymap_new_from_names(context, C.byref(names), 0)
        if not keymap:
            sys.exit(f"no keyboard data for {layout}")
        state = xkb.xkb_state_new(keymap)
        shift, lock = (1 << xkb.xkb_keymap_mod_get_index(keymap, m) for m in (b"Shift", b"Lock"))
        lines.append(f"static {layout.upper()}: Layout = [")
        for with_shift, with_caps in SHIFT_CAPS:
            xkb.xkb_state_update_mask(state, shift * with_shift, 0, lock * with_caps, 0, 0, 0)
            lines.append("[" + ", ".join(literal(typed(state, s)) for s in scans) + "],")
        lines += ["];", ""]
    lines.append("""/// The table of a layout by its number: 1 `us`, 2 `gb`, 3 `ara`.
pub fn table(layout: u32) -> Option<KeyTable> {
    let keys = match layout {
        1 => &US,
        2 => &GB,
        3 => &ARA,
        _ => return None,
    };
    let mut table = KeyTable::new();
    for (row, (shift, caps)) in keys
        .iter()
        .zip([(false, false), (true, false), (false, true), (true, true)])
    {
        for (&scan, &text) in TYPING_SCANS.iter().zip(row) {
            let stroke = Stroke { scan, shift, caps, altgr: false };
            if text == DEAD {
                table.set_dead(stroke);
            } else {
                table.set(stroke, text);
            }
        }
    }
    Some(table)
}""")
    return subprocess.run(["rustfmt", "--edition", "2024"], input="\n".join(lines) + "\n",
                          text=True, capture_output=True, check=True).stdout


text = generate()
if "--check" in sys.argv:
    if OUT.read_text() != text:
        sys.exit("tables.rs is out of date: run linux/gen_tables.py")
else:
    OUT.write_text(text)
