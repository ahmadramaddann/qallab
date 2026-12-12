# Testing

## Automated

`cargo test` covers every rule in `core`, the simulated editor, interrupted
replacements, and the parts of `win` that need no Windows. On Windows it also
checks the test key tables against `ToUnicodeEx` and the clipboard round trip.

## Manual, before each release

Use made-up text. Run on **Windows 10** and **Windows 11**, with Arabic (101) and
US English. Write the result and date in each column.

### Fix the last word

In each program: type `lvpfh`, double Shift → `مرحبا`; again → `lvpfh`. Switch to
Arabic, type `b`, double Shift → `b` with nothing else erased. Keep typing during
a fix → nothing lost or doubled.

| Program | Win 10 | Win 11 |
|---|---|---|
| Notepad | | |
| Word | | |
| Excel cell | | |
| Edge address bar and a web form | | |
| Chrome address bar and a web form | | |
| Outlook | | |
| WhatsApp | | |
| File Explorer rename | | |
| `cmd` (note whether the layout is detected) | | |
| Windows Terminal (note the same) | | |
| Remote desktop, both directions | | |

### Selection (Ctrl + double Shift)

| Check | Win 10 | Win 11 |
|---|---|---|
| Line in Notepad, Word, Excel cell, Edge address bar, Explorer rename | | |
| Two lines in a chat box: becomes two lines, **not sent** | | |
| Nothing selected in VS Code: nothing happens | | |
| Text selected on a web page (not editable): nothing happens | | |
| An image copied beforehand is still on the clipboard | | |
| With a clipboard manager running, and in Word or over remote desktop: what was copied before is still there | | |

### Shortcuts

| Check | Win 10 | Win 11 |
|---|---|---|
| `=d ` and an Arabic name in Notepad, Word, Outlook, WhatsApp | | |
| Double Shift restores; nothing appears in Win+V history | | |
| File saved by Notepad (and as UTF-16) still works | | |
| `=سلام` expands whether لا is typed with its own key or as ل then ا | | |

### Safety

| Check | Win 10 | Win 11 |
|---|---|---|
| Password fields in Edge, Chrome, a Windows credential dialog: nothing happens | | |
| Click elsewhere, then double Shift: nothing changes | | |
| Lock and unlock, sleep and wake: fixing still works, no stuck keys | | |
| Alt+Tab to an administrator window and back: no stuck keys | | |
| Caps Lock on: fix erases correctly | | |
| US-International: AltGr characters, also typed during a fix | | |
| Pause with Ctrl+Shift+F12 and from the menu | | |
| Ctrl+Shift+F12 in Word and Excel pauses **without** opening Print | | |
| With Ctrl+Shift set as the layout switch hotkey: note whether pausing also switches layout | | |
| `trigger = f5` in a browser: fixes the word **without** reloading the page | | |
| Shift let go while a fix is being typed: the letters keep their case | | |
| Two lines selected inside an Excel cell: nothing happens | | |

### Tray and installer

| Check | Win 10 | Win 11 |
|---|---|---|
| Every menu item; Arabic wording reads well | | |
| Restart Explorer: the icon returns | | |
| Edit settings, save: applies without restart; a bad line shows in the tooltip | | |
| Start with Windows: starts after sign-in | | |
| Install: firewall rule `Qallab block` exists. Uninstall: it is gone, your files stay | | |

## Known points to watch

- Programs that raise a focus event on every keystroke would forget the word at
  each key. Record any such program.
- Ctrl+Pause and Ctrl+Scroll Lock arrive from Windows as Break; check the
  selection gesture if one of them is the trigger.
