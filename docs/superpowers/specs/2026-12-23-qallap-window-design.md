# Qallap 0.2.0: new name, new icon, shortcuts window and intro

Addition to `2026-12-12-qallab-windows-design.md`. Everything there still applies,
except where this says otherwise: the name changes, and "a settings window" stops
being a non-goal for shortcuts and help.

## Intent

0.1.0 works, but someone who installs it sees only a small tray icon, finds no
explanation, and must edit a Notepad file where every example is switched off.
The people using it are at ease with computers, read and write Arabic and English
daily, and fill many files and forms in Word and elsewhere. They should understand
it within a minute and add a shortcut without opening a text file.

## Goals

1. Rename Qallab to Qallap. The Arabic name stays قلّاب.
2. A tray icon, a circle, showing ق while the foreground program types Arabic and
   Q while it types English. It stays grey when paused.
3. One window, in Arabic (right to left) or English, that shows every shortcut as
   `=name` and what it gives, adds, edits and deletes them, and has a box to try.
4. A short intro in both languages, shown once after installing and reachable from
   the tray icon at any time.

## Non-goals

A window for the other settings, automatic updates, multi-line shortcut texts,
import or export, a step-by-step tour, any new conversion behaviour.

## Anti-goals

- The window loses or rewrites anything the user put in `shortcuts.txt`.
- The intro appears on every start, or interrupts typing.
- Any new way to reach the network, or anything typed in the try box stored.
- The keyboard slows or stops while the window is open.

## Approaches

| Route | For | Against |
|---|---|---|
| **Native Win32 controls (chosen)** | No new dependency of weight, no network surface, right to left is built in | Plain look, more code |
| A Rust GUI toolkit (egui) | Easier to style | Arabic support believed weak (not verified); larger program |
| A page in WebView2 | Easiest to style | Brings in the Edge engine, against the no-network promise |

For the icon: an endless animation was set aside because constant movement pulls
the eye all day. Showing the current language was chosen.

## Why this shape

Nielsen Norman Group finds that tutorials pushed at users are often skipped and
soon forgotten, and that help works better when it can be reopened and is near the
task (https://www.nngroup.com/articles/onboarding-tutorials/). Carroll and Rosson's
"paradox of the active user" (1987) says people want to start doing, not reading.
This is general research, not a test of Qallap. So: little text, try it at once,
and the same help always one click away.

## The window

    قلّاب Qallap                                   [ العربية | English ]
    [ Shortcuts ]  [ How to use ]

    | You type   | You get                      |
    | =سلام      | السلام عليكم ورحمة الله وبركاته |
    | =d         | 23/12/2026                   |

    =[ name ]  →  [ text                      ]  [Insert date] [Insert time]
    [Add]  [Save change]  [Delete]

    Try here: [                                                        ]

- The `=` is fixed beside the name box; the user never types it. Then Space.
- Several names for one text are written with commas, as in the file.
- `{date}` and `{time}` rows show today's value in "You get".
- A name that is empty, contains `=`, or is already used is refused, with the
  reason beside the box. So is an empty text.
- Delete asks first.
- "How to use" has, in this order: the one thing to try (type `lvpfh`, Shift
  twice), then `=name` and Space, then converting a selection, pause, and the paste
  keys, each as one line with its keys. The keys shown are the ones in use, so a
  changed `trigger` or paste key shows correctly.
- The try box is on both tabs and is an ordinary text box: Qallap works in it as
  it works anywhere. Nothing from it is saved.
- The language button follows Windows until pressed; pressing it saves
  `language =` in `settings.ini`.

## Opening it

- First start of 0.2.0, new or upgraded: the window opens on "How to use". A
  marker in the data folder stops it opening again.
- Later: left click on the icon, or the menu items "Shortcuts" and "How to use".
  Right click shows the menu. "Edit shortcuts" (Notepad) is removed from the menu;
  the file remains and may still be edited by hand.
- One window only; asking again brings it forward. Closing it leaves Qallap running.

## The file

The format does not change. The window edits only the line concerned and keeps
comments, unknown lines and order. If the file changes on disk, the window reloads
it. A save that fails says so and keeps what was typed. A new file starts with
working examples (سلام, جزاك, بسم, d, t). An untouched 0.1.0 file, all comments,
is replaced by the new one; a file with any change is kept as it is.

## The rename

Program, installer, window titles and documents say Qallap. An upgrade from 0.1.0
must leave one program behind:

- `%APPDATA%\qallab` is copied to `%APPDATA%\qallap` when the new folder does not
  exist. The old folder is left in place.
- The installer keeps the same application id, closes the old program, removes the
  old exe, firewall rule and start-with-Windows value, and keeps "start with
  Windows" on if it was.
- 0.2.0 must not run beside a running 0.1.0.
- The published 0.1.0 release is left as it is.

Renaming the GitHub repository is done at release time, only when the author says so.

## Parts

- `core`: reading the shortcuts file into editable lines, adding, changing,
  deleting and checking names. No Windows calls. Tested first, on any system.
- `win`: the window (new module), the icon, the current-layout watch, the moved
  data folder, the strings in both languages.
- `installer`: the upgrade steps above.

The layout watch asks Windows on a short timer from the tray thread; it never runs
in the keyboard hook.

## Risk to settle first

Qallap has not yet typed into a window of its own. Before building the window, try
on Windows that fixing a word and expanding a shortcut work in a text box owned by
the program, without a stall.

## Testing

Automated: every file-editing rule, name checks, the folder move, both languages
for every string. Manual on Windows 10 and 11, added to `docs/testing.md`: the
window in both languages at 100% and 150% scaling, keyboard only use, the try box,
the icon following the layout in Notepad, Word, a browser and a terminal, and an
upgrade from 0.1.0.

## Left to the builder

Sizes and spacing, exact wording (the author reads it), icon drawing, timer period.
