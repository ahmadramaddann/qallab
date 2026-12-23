# Qallab (قلّاب): design (approved 2026-12-12)

Since 0.2.0: see `2026-12-23-qallap-window-design.md` (new name, a shortcuts window).

**قلّاب Qallab: يقلب الخطأ صح!**

File and program names use `qallab`. The name has not been checked for clashes.

## Intent

A free, open-source program for Windows 10 and 11 that fixes text typed in the wrong
keyboard layout, so the writer never has to erase it and type it again. It is for the
author, their colleagues and anyone else. It must never connect to any network.

A program like this sees every keystroke, so people's typing is a trust (amanah).
It should be small enough for a stranger to read and check.

## Goals (version 1)

1. Fix the last word with one gesture, and undo it with the same gesture.
2. Fix selected text with one gesture.
3. Expand `=name` shortcuts from a personal file.
4. Arabic (101, 102, 102 AZERTY) with English works correctly, including lam-alef (لا).
5. No network activity of any kind.
6. Public repository that others can build, fix and extend.

## Non-goals (version 1)

Automatic correction, phrase correction, case swapping, a settings window, automatic
updates, cloud sync, Linux or macOS support, working inside administrator windows.

## Anti-goals (any of these means failure, even if the features work)

- Text is changed without the user asking.
- The keyboard freezes, or keys are lost or duplicated.
- Typed text is written to disk or sent anywhere.
- A fix erases more or fewer characters than were typed.

## Constraints

- Rust, stable toolchain. Windows access through Microsoft's `windows` crate.
- One small executable, no runtime to install. Minimum Windows 10 version 1607.
- Development happens on Ubuntu; Windows behaviour is tested on real Windows machines.
- MIT licence. Logic translated from gswitch keeps its copyright notice
  (© 2025 arumata). Anything borrowed from other projects is credited.

## Approaches considered

| Route | For | Against |
|---|---|---|
| Adapt rust-switcher | Handles ligatures; maintained | About 31,000 lines; states Windows 11 only; uses the network; converts password fields; no shortcuts |
| Adapt ReShift | Smaller; Windows 10 and 11 | No Arabic; one character per key; no shortcuts; very early |
| **Write our own (chosen)** | Proven gswitch behaviour; small and checkable | Most new work |

Chosen by the author because the no-network rule and the trust involved favour a small
codebase that we fully understand.

## Behaviour

| Gesture | Result |
|---|---|
| Double Shift | Convert the last word (and any spaces after it) and switch layout |
| Double Shift again, immediately | Put back the original text and layout |
| Ctrl + double Shift | Convert the selected text |
| `=name` then Space | Replace with the shortcut's text, followed by one space |
| Double Shift right after an expansion | Restore what was typed |
| Ctrl + Shift + F12, or tray menu | Pause or resume |

"Double Shift" means two taps of the same Shift key within 400 ms with no other key
between. "Immediately" means before any other key or click. The gesture can be changed in the settings file, because some programs
(JetBrains editors) already use it.

### Fixing the last word

The program remembers the keys of the current word, not just its characters. On the
gesture it works out what those keys produce in the other layout, erases exactly the
number of characters that were typed, types the replacement, then switches layout.

- The replacement is typed as Unicode characters, so it does not depend on the layout
  switch having finished, and it does not use the clipboard.
- One key can produce two characters (لا). Both are counted when erasing.
- If Backspace splits such a pair, or the word used a dead key, the word is forgotten.
- With more than two layouts installed, the pair is the first two, or the pair named in
  the settings file. With only one layout, conversion is off and the tray says so.

### When the remembered word is forgotten

Mouse click, change of window or focus, arrows, Home, End, Delete, Enter, Tab, Esc,
any Ctrl, Alt or Windows-key combination, a layout change, keys sent by another
program, 30 seconds without typing, pause, and lock or sleep.

### Fixing a selection

Read the selection through Windows accessibility (UI Automation). If the program does
not offer that, copy with Ctrl+Insert and restore the previous clipboard afterwards.
The direction comes from which script most of the text is in; other characters stay as
they are. The result is typed over the selection. Limit: 5,000 characters. Not offered
in terminal windows, where typing does not replace a selection.

### Shortcuts

- File: `%APPDATA%\qallab\shortcuts.txt`, UTF-8, read again at each use.
- One per line: `name, alias = text`. Lines starting with `#` are comments.
- `{date}` becomes DD/MM/YYYY and `{time}` becomes HH:MM.
- Matched by physical keys, ignoring Shift, so a name works in either layout.
- One line of text per shortcut, up to 1,000 characters, typed directly (nothing goes
  to clipboard history).
- Common suggestions live in `suggestions/` in the repository for people to copy. They
  contain nothing about any person or workplace. The program never fetches them.
- A missing or broken file never affects typing.

### Passwords and exclusions

On each focus change, ask Windows whether the field is a password field. If it is, keep
nothing and do nothing, and discard any keys typed there before the answer arrived. Some programs do not say, and terminal password prompts cannot
be detected; the pause key covers those, and the README says so plainly. The settings
file can list programs to ignore (for example password managers and remote desktop).

### Tray

An icon showing running or paused. Menu in Arabic or English: Pause, Edit shortcuts,
Edit settings, Start with Windows, About, Exit. Settings are a plain text file.

## No network

1. No networking crate is used; the build fails if one appears (`cargo-deny`).
2. Every release checks that the executable imports no networking library.
3. The installer adds a Windows Firewall rule blocking the program.
4. Windows error reporting is told not to collect this program's memory.
5. There is no update check. Users download new versions themselves.

No log ever contains typed, selected or converted text.

The portable version has no firewall rule. The clipboard fallback is used only for
selections; if a user has turned on Windows cloud clipboard, the application's own copy
may be synced by Windows. The README states both.

## Parts

| Part | Does | Tested |
|---|---|---|
| `core` | Word memory, conversion, gestures, shortcuts, settings parsing. No Windows calls. | Automated, on Linux and Windows |
| `win` | Keyboard and mouse hooks, sending keys, layouts, focus, password check, clipboard, tray | Windows build checks and manual tests |

Risks the `win` part must handle:

- Windows silently removes a slow hook. The hook only makes a quick decision in memory;
  reading files or selections and typing happen on another thread. If Windows reports new input that the hook did not see,
  install the hook again.
- Keys pressed during a replacement are held and sent afterwards, for at most 500 ms, so
  a fault can never lock the keyboard. A change of window cancels the replacement.
- The program marks the keys it sends and ignores them.
- Key meanings come from Windows itself (`ToUnicodeEx`, without changing keyboard
  state), so no layout tables are hand-written.
- Console windows may report the wrong layout. This needs an early experiment.

## Testing and success

- Automated: each rule above, with recorded Arabic and English key tables and a
  simulated text field, including لا, diacritics and interrupted replacements.
- Manual, on Windows 10 and 11: Notepad, Word, Excel, Edge and Chrome (address bar and
  forms), Outlook, WhatsApp, File Explorer rename, Windows Terminal, password fields,
  remote desktop.
- Success: in that list, a wrong-layout word is fixed with no extra or missing
  characters; after a week of daily use the author has not had to erase one by hand.
- Known limits to record from testing: autocorrect and address-bar suggestions can
  change text under the program.

## Publishing

- Repository with README (Arabic and English), LICENSE, CONTRIBUTING, SECURITY, issue
  forms, and automated builds on Windows.
- Releases: an installer and a portable zip, with SHA-256 checksums.
- First releases are unsigned, so Windows will show a warning. Apply to SignPath
  Foundation for free open-source signing once there is a public release.
- Creating the public repository is confirmed with the author at the time.

## Order of work

1. `core` with tests.
2. Fix last word on Windows, including the console experiment.
3. Shortcuts.
4. Selection.
5. Tray, installer, automated builds, documentation, first release.

## Left to the builder

Internal structure, the choice of crates (none that uses the network), tray icon
artwork, the installer tool, and exact Arabic wording of the menu (reviewed by the
author).
