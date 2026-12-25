#!/usr/bin/env python3
"""Builds crates/win/assets/qallap.ico from the SVG drawings beside it.

The drawing is a Q ring holding the head of ق, under its two dots, crossed by a
wavy arrow with a head at each end. Sizes of 32 pixels and less have their own,
heavier drawing.

Needs Pillow and librsvg (Debian: python3-pil, gir1.2-rsvg-2.0). Run from
anywhere:
    python3 scripts/icon.py
"""
import re
from pathlib import Path

import gi

gi.require_version("Rsvg", "2.0")
from gi.repository import Rsvg
from PIL import Image

ASSETS = Path(__file__).resolve().parent.parent / "crates/win/assets"
DRAWINGS = {
    "qallap-16.svg": (16, 20),
    "qallap-24.svg": (24, 32),
    "qallap.svg": (40, 48, 64, 256),
}
SCALE = 8  # drawn larger, then reduced


def render(svg, size):
    big = size * SCALE
    svg = re.sub("<svg ", f'<svg width="{big}" height="{big}" ', svg, count=1)
    pixels = Rsvg.Handle.new_from_data(svg.encode()).get_pixbuf()
    image = Image.frombytes(
        "RGBA", (big, big), pixels.get_pixels(), "raw", "RGBA", pixels.get_rowstride()
    )
    return image.resize((size, size), Image.LANCZOS)


def main():
    images = [
        render((ASSETS / name).read_text(encoding="utf-8"), size)
        for name, sizes in DRAWINGS.items()
        for size in sizes
    ]
    images[-1].save(
        ASSETS / "qallap.ico",
        sizes=[image.size for image in images],
        append_images=images[:-1],
    )


if __name__ == "__main__":
    main()
