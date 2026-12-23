#!/usr/bin/env python3
"""Draws crates/win/assets/qallap.ico: ق and Q turning into each other.

Needs Pillow and the Noto Sans fonts. Run from anywhere:
    python3 scripts/icon.py
"""
from pathlib import Path

from PIL import Image, ImageDraw, ImageFont

SIZE = 1024
TEAL = (15, 118, 110, 255)  # the tray icon's colour
WHITE = (255, 255, 255, 255)
SIZES = (16, 20, 24, 32, 40, 48, 64, 256)
FONTS = Path("/usr/share/fonts/truetype/noto")
OUT = Path(__file__).resolve().parent.parent / "crates/win/assets/qallap.ico"


def circle_mask():
    mask = Image.new("L", (SIZE, SIZE), 0)
    ImageDraw.Draw(mask).ellipse((0, 0, SIZE - 1, SIZE - 1), fill=255)
    return mask


def teal_half():
    """The teal side of the S curve: ق's lobe upper left, Q's cut out lower right."""
    mask = Image.new("L", (SIZE, SIZE), 0)
    draw = ImageDraw.Draw(mask)
    draw.pieslice((0, 0, SIZE - 1, SIZE - 1), 90, 270, fill=255)
    draw.ellipse((256, 0, 768, 512), fill=255)
    draw.ellipse((256, 512, 768, SIZE), fill=0)
    return mask.rotate(45, resample=Image.BICUBIC)


def draw_icon():
    icon = Image.new("RGBA", (SIZE, SIZE), WHITE)
    icon.paste(Image.new("RGBA", (SIZE, SIZE), TEAL), (0, 0), teal_half())
    icon.putalpha(circle_mask())
    draw = ImageDraw.Draw(icon)
    for letter, font, size, at, colour in (
        ("ق", "NotoSansArabic-Bold.ttf", 370, (335, 320), WHITE),
        ("Q", "NotoSans-Bold.ttf", 350, (690, 680), TEAL),
    ):
        face = ImageFont.truetype(str(FONTS / font), size)
        draw.text(at, letter, font=face, fill=colour, anchor="mm")
    return icon


def main():
    master = draw_icon()
    images = [master.resize((n, n), Image.LANCZOS) for n in SIZES]
    images[-1].save(OUT, sizes=[(n, n) for n in SIZES], append_images=images[:-1])


if __name__ == "__main__":
    main()
