# Changelog

All notable changes to Qallab are listed here.

## [0.6.0] - pre-release

- **Windows:** "Suggestions…" on the Shortcuts tab adds ready shortcuts:
  greetings, mail, Claude commands and common programs. The lists are fixed;
  nothing you type is looked at, and no shortcut is replaced.
- A shortcut whose name starts with `@` also works stuck to what is before it:
  `someone=@g` then Space gives `someone@gmail.com`.
- **Windows:** the "About" tab gives the address qallap.app@gmail.com, with
  buttons that copy it and open the feedback page.
- **Windows:** the Keys tab's automatic choice names the keys it means.
- **Windows:** a password shown in letters (the eye button) is left alone: a
  one-line box labelled as a password, or seen holding one, counts as a password
  field.
- A shortcut is now called a shortcut everywhere: `=shortcut` then Space, not
  `=name`.

## [0.5.0] - pre-release

- **Windows:** a "Keys" tab chooses the gesture that fixes the last word and, on
  its own, the one that converts a selection: Shift or Ctrl twice, Ctrl + Shift,
  Alt + Shift, an F key, Pause, Scroll Lock, or a combination with Ctrl or Alt.
  The settings file takes the same as `trigger` and `selection-trigger`. The
  keys on Ubuntu cannot be changed yet.

## [0.4.0] - pre-release

- A new program icon: a Q ring holding the head of ق, crossed by a two-headed
  arrow, on blue to teal. The tray icon takes the same blue to teal.
- **Windows:** the Shortcuts tab of "How to use" now says first that a shortcut
  starts with `=`.
- **Windows:** the installer has a box, ticked on a first install, that starts
  Qallap with Windows. The window has an "About" tab, which the menu's item now
  opens.
- **Ubuntu:** shortcuts: `=shortcut` then Space types the text from
  `~/.config/qallap/shortcuts.txt`, in the format of Windows, and a double Shift
  at once puts back what was typed.

## [0.3.1] - pre-release

- **Windows:** Ctrl with a double Shift converts the selection at the second tap,
  without waiting for you to let go of Ctrl.
- **Ubuntu:** Ctrl with a double Shift now converts the selected text, the same way.
  In Firefox, select with the mouse or with Shift and the arrows: it tells the
  system nothing of a selection made with Ctrl + A.

## [0.3.0] - pre-release

- **Ubuntu 26.04 (GNOME 50, Wayland), first stage:** a GNOME extension that fixes
  the last word with a double Shift, undoes it, and can be paused. Shortcuts,
  selections, paste history and the window are not in it yet.
- **Windows:** "How to use" has a tab for each feature, with a small moving
  picture, and opens after an update too.
- **Windows:** a warning about the five-Shift Sticky Keys question, with a button
  that turns that shortcut off and back on.
- In terminals, a word or shortcut with Arabic vowel marks is left as it is: some
  shells erase a letter and its mark together, which took away text before it.

- **Windows:** fixes from a review: held keys keep their order through
  interruptions, long shortcuts and selections get the time they need, no copy
  keys are pressed for a request nobody waits for, an unreadable settings file
  keeps the settings in force, a slow password check is asked again, and `ignore`
  understands more of what people write.

Not yet tried by hand on Windows or on Ubuntu: try it on unimportant text first.
Windows will warn before running it, since it is not signed yet.

## [0.2.3] - pre-release

- A new program icon, drawn from the author's sketch: ق and Q in one face, with
  simpler drawings for small sizes. The tray icon is unchanged.

Windows will warn before running it, since it is not signed yet.

## [0.2.2] - pre-release

- A new program icon, ق and Q turning into each other, for the program file,
  its window and the installer. The tray icon is unchanged.
- The program file carries its name and version.

Windows will warn before running it, since it is not signed yet.

## [0.2.1] - pre-release

- "How to use" explains each feature step by step, with examples, and scrolls.
- The label above the try box names the gesture you have set.
- The project is now at github.com/ahmadramaddann/qallap.

Windows will warn before running it, since it is not signed yet.

## [0.2.0] - pre-release

- New name: **Qallap** (the Arabic name stays قلّاب).
- A window for shortcuts: see what you type and what you get, add, change and
  delete them, and try them in a box.
- A short "How to use" page in Arabic and English, shown on the first start.
- The tray icon is a circle showing ق or Q for the language you are typing in.
- A new shortcuts file has examples that work at once.
- Upgrading from 0.1.0 keeps your shortcuts and settings.

Not yet tested by hand on Windows: try it on unimportant text first. This
release is not signed, so Windows will warn before running it.

## [0.1.0] - pre-release

First version.

- Double Shift fixes the last word and switches layout; again to undo.
- Ctrl + double Shift converts the selected text.
- `=shortcut` then Space expands a shortcut from your own file.
- Ctrl + Alt + V pastes recent copies, kept in memory only: cycle, add, add on a
  new line, Esc to take it back.
- Arabic 101, 102 and 102 AZERTY with English, including lam-alef (لا).
- Tray menu in Arabic and English; settings in a text file.
- No network: no networking library, checked on every build.

This release is not signed yet, so Windows will warn before running it. Check
the file against `SHA256SUMS`.
