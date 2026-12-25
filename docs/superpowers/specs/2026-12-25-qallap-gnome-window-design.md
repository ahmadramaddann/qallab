# Qallap for Ubuntu: shortcuts and a window

Addition to `2026-12-23-qallap-gnome-design.md`. Everything there still applies,
except where this says otherwise. The author chose the approach and the order on
2026-12-25. Lines marked *(call)* were decided while writing and not yet
discussed.

## Intent

Windows users add a shortcut and learn Qallap in a window. Ubuntu users get the
same, without editing a file by hand. Shortcuts do not work on Ubuntu yet, so
they come first.

## Goals

- `=name` then Space types the text, with the file format and rules of Windows.
- A window like the Windows one, in Arabic (right to left) or English.
- People are told plainly that a shortcut starts with `=`.

**Not goals:** paste history, other settings (trigger, pause keys), import or
export.

**It has failed if** the window loses or rewrites anything in `shortcuts.txt`,
the part inside GNOME Shell gains the power to write files or reach a network, or
reading a file stalls the desktop.

## Approaches

| | For | Against |
|---|---|---|
| **A. The extension's preferences window (chosen)** | Same zip; GTK 4 and libadwaita look; its own process, so its faults do not stop the desktop | Opened from the top-bar icon or the Extensions app, not the app grid |
| B. A separate program | In the app grid | A second install step and more files |
| C. A menu under the icon | Close at hand | No room for a table or a try box |

## Stages

Each is tried by the author before the next.

### 1. Shortcuts

- The file is `~/.config/qallap/shortcuts.txt`; a `gswitch` file can be copied in.
- The Rust door passes `core`'s request to look a shortcut up on to JavaScript,
  which answers with the file's text and the local time. Rust reads the lines and
  decides. JavaScript decides nothing.
- The file is read when it is needed, so a change counts at once. Only a regular
  file of at most 1 MB is used. *(call)*
- With no file, the examples Windows starts with apply. The extension writes
  nothing. *(call)*
- A file that cannot be read gives no shortcuts, and nothing is erased.
- Erasing, typing, undo and password, terminal and spreadsheet rules are those of
  a word fix. Linux program names are added where `core` needs them.

### 2. The window

As the Windows window: the table of `=name` and what it gives; add, save a change,
delete (asks first); insert date and time; the `=` fixed beside the name box;
refusals with their reason; a try box; a "How to use" page with one tab each for
the last word, a selection, shortcuts, and pause with the icon.

- The shortcuts tab's first line: "ابدأ الاختصار دائمًا بعلامة =، فدونها لا يظهر
  شيء." / "Start a shortcut with = every time: without it nothing appears."
  Windows has the same line.
- Other lines say what the Windows ones say, adjusted where Ubuntu differs (no
  paste history; Firefox does not report Ctrl+A).
- One item in the icon's menu opens it: "اختصاراتي والشرح".
- It also opens by itself after installing (the first login with Qallap), on "How
  to use", as the author asked. It does the same once after each update, as on
  Windows. *(call)*
- To know whether it has been shown, the extension reads
  `~/.config/qallap/welcomed`, which holds the version last shown; only the window
  writes it. The extension asks for the window at most once per login, so a file
  that cannot be written does not bring it back again and again. *(call)*
- Editing goes through `core`'s `shortcuts_doc`, so comments, unknown lines and
  order are kept. If the file changed since it was loaded, the window reloads it
  and does not save over it. A failed save says so and keeps what was typed.
- The first time the window opens with no file, it writes the examples.
- The language follows the system until the button is pressed; then
  `language =` is saved in `~/.config/qallap/settings.ini`.

Added by the author on 2026-12-25:

- An "About" tab ("حول البرنامج"): name, version, licence, the credit to
  gswitch and the address. The icon's menu gets the same item, which opens it.
- A box "يبدأ مع الجهاز" / "Start with the computer", ticked from installing. An
  extension is loaded by GNOME whenever it is enabled, so unticking it means
  Qallap starts paused after the next login, and the icon's menu resumes it.
  *(call)*

### 3. Animations

Each tab gets the small looping picture of Windows, still when the system's
animations are off, and running only while seen. What the picture shows at each
moment comes from the same Rust code as on Windows, moved where both can use it.

### 4. Paste history

Later, with its own design. Until then there is no tab for it.

## Safety

- The files GNOME Shell loads stay as limited as now: they may read the shortcuts
  file, never write. Only the window's files may write, and only Qallap's three
  files (shortcuts, settings, `welcomed`). The module check enforces both lists and that Shell files do not import
  window files.
- Nothing typed in the try box is saved. No network, no other program started.

## Risk to settle first

Whether `core`'s WebAssembly loads in the preferences process has not been tried.
Try it before building the window.

## Testing

Rust tests for the door and the file rules; the simulated `gjs` test for the hook;
in the hidden GNOME session, shortcuts in each program already listed, and the
window in both languages with keyboard only. A short manual list per stage.

## Left to the builder

The door's job numbers, widget choices, spacing.
