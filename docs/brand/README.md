# Qallap brand · هوية قلّاب

This folder is the one source for how Qallap looks. New designs, pages and releases start
from these files.

<div dir="rtl" lang="ar">

هذا المجلد هو المرجع الوحيد لشكل قلّاب. كل تصميم أو صفحة أو إصدار جديد يبدأ من هذه الملفات.

</div>

<p align="center"><img src="icon.svg" alt="Qallap icon" width="160"></p>

## The mark

A Q ring holds the head of ق, under its two dots, crossed by a wavy arrow with a head at
each end: it flips both ways.

| File | Use |
|---|---|
| `icon.svg` | The program icon, above 32 px |
| `icon-small.svg` | 32 px and below (heavier lines, wider gap) |
| `mark-white.svg` | The mark alone, on the gradient or a dark ground |
| `symbolic.svg` | One colour, for a desktop that recolours icons |
| `logo-for-light.svg`, `logo-for-dark.svg` | The icon with the name |
| `tokens.json` | Colours and fonts, in the design tokens format |

## Colours

| Name | Value | Use |
|---|---|---|
| blue | `#2861EC` | Start of the gradient (top left) |
| teal | `#0AA595` | End of the gradient (bottom right) |
| navy | `#1E293B` | Text |
| slate | `#F8FAFC` | Light background |
| paused | `#808080` | Tray badge while paused |

White on teal is about 3:1, enough for large marks and not for small text.

## Type

IBM Plex Sans Arabic (OFL) for the logo, pages and posts. Inside the program, the system
font (Segoe UI) stays. The logo files hold outlines, so no font needs installing.

## Rules

- Keep a clear space of a quarter of the icon's width around it.
- Do not stretch, rotate or recolour the icon.
- Write the name قلّاب in Arabic and Qallap in English.

## Checked by the tests

`cargo test` fails if the program's icon differs from `icon.svg`, or if the tray's colours
differ from `tokens.json`. To change the brand, change both in one pull request, then
rebuild the `.ico` with `scripts/icon.py`.
