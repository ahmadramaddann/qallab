# Testing

## Automated

`cargo test` covers every rule in `core`, the simulated editor, interrupted
replacements, and the parts of `win` that need no Windows. On Windows it also
checks the test key tables against `ToUnicodeEx` and the clipboard round trip.

## The GNOME extension

`hook.js` with the real `core` and stand-ins for GNOME, in a few seconds, anywhere
with `gjs` (CI runs it):

```sh
linux/build.sh && gjs -m linux/tests/sim/run.js
```

Then in real programs:

```sh
linux/tests/all.sh /tmp/qallap-tests gtk,firefox
linux/tests/all.sh /tmp/qallap-tests terminal,chromium,code,writer fix fix_typing undo_trials
python3 linux/gen_tables.py --check
```

On Ubuntu 26.04. Each program runs in a hidden GNOME session with its own settings,
never on the desktop in use. `chromium` is Vivaldi, for its engine. The first line
takes about three minutes, the second about ten. Leave the computer alone meanwhile:
a busy one answers late, and a fix is then not made. Text that is wrong, rather than
unchanged, is always a fault.

Then by hand on the real desktop, with `gswitch` stopped and made-up text. Type
`lvpfh`, double Shift → `مرحبا`; again → `lvpfh`; keep typing during a fix.

| Check | Ubuntu 26.04 |
|---|---|
| Text Editor, Firefox (address bar and a web form), Files rename | |
| VS Code: editor and its terminal | |
| LibreOffice Writer and a Calc cell | |
| Ptyxis | |
| Chromium or Chrome | |
| Password fields in Firefox, Settings and the unlock prompt: nothing happens | |
| Click elsewhere, then double Shift: nothing changes | |
| Select, keep Ctrl held, double Shift: converted at once (Firefox: select with the mouse or Shift + arrows) | |
| Super+Space and Alt+Tab, then a fix: works, no stuck key | |
| Lock and unlock, sleep and wake: works, no stuck key; a pause is still on | |
| `=سلام` then Space, and `=d`, with no shortcuts file: Text Editor, Firefox, Writer, a terminal | |
| Double Shift at once after a shortcut: what was typed comes back (same four) | |
| A `gswitch` shortcuts file copied to `~/.config/qallap/shortcuts.txt` works at once | |
| The icon shows ق / Q and dims when paused; its menu reads well in Arabic | |
| Holding a key, and typing fast for a minute: nothing lost or doubled | |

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
| Keep Ctrl held: the text changes at the second tap, in WhatsApp, Firefox and Claude too | | |
| Line in Notepad, Word, Excel cell, Edge address bar, Explorer rename | | |
| Two lines in a chat box: becomes two lines, **not sent** | | |
| Nothing selected in VS Code: nothing happens | | |
| Text selected on a web page (not editable): nothing happens | | |
| An image copied beforehand is still on the clipboard | | |
| With a clipboard manager running, and in Word or over remote desktop: what was copied before is still there | | |

### Shortcuts

| Check | Win 10 | Win 11 |
|---|---|---|
| `=d ` and an Arabic shortcut in Notepad, Word, Outlook, WhatsApp | | |
| Double Shift restores; nothing appears in Win+V history | | |
| File saved by Notepad (and as UTF-16) still works | | |
| `=سلام` expands whether لا is typed with its own key or as ل then ا | | |

### The Keys page

| Check | Win 10 | Win 11 |
|---|---|---|
| Each choice for the word, then for a selection: works at once, without restart, also after one | | |
| Ctrl + Shift and Alt + Shift: the word is fixed; Alt alone, Alt + Tab and Ctrl + Shift + arrows do nothing | | |
| With Alt + Shift or Ctrl + Shift also set as the layout hotkey: note which layout you end in | | |
| Own combination (Ctrl + Shift + V): recorded with any layout active; fixes after you let go; no menu opens with Alt | | |
| A combination that pauses or pastes, or the other gesture's keys: refused, and the file unchanged | | |
| Keyboard only: arrows move through each list, past a refused line; Tab reaches the box and its button | | |
| Arabic and English, 100% and 150%: nothing cut off; "How to use" names the chosen keys | | |

### Paste recent copies

Copy three lines first. Keep Ctrl+Alt held between presses.

| Check | Win 10 | Win 11 |
|---|---|---|
| Cycle, add, add on a new line and Esc in Notepad, Excel cell, Edge and Chrome forms | | |
| The same in Word after changing `paste-cycle`; with `paste-history-size = 0`, Ctrl+Alt+V opens Paste Special | | |
| Cycling deletes no extra words, undoes nothing and opens no menu | | |
| With Alt+Shift as the layout hotkey, add mode does not switch layout; also with an empty history | | |
| After a paste, keep Ctrl held and press C: it copies | | |
| A two-line copy in WhatsApp does **not send**; in Windows Terminal it is skipped | | |
| In the VS Code terminal, also after moving there with the keyboard: a two-line copy is skipped, and a whole line copied in the editor is typed but **not run** | | |
| A short copy with a tab into a web form and a dialog: note whether the tab moves to another field | | |
| Ctrl + double Shift with nothing selected, then copy after 3 s: the copy appears | | |
| A 5,000-character copy, with V pressed again while it types, is replaced once | | |
| A click while a long copy is typing stops it | | |
| Copies made from a right-click menu, a toolbar button and a web page "copy" button appear | | |
| A copy from KeePassXC or Bitwarden never appears | | |
| Arabic with tashkeel, cycled: nothing too much or too little is erased | | |
| Lock and unlock: the history is still there; Win+V shows nothing new from Qallap | | |
| The clipboard holds the same item before and after a paste | | |
| After a selection fix, the selection is not in the paste history | | |
| Note any program where a second V appends instead of replacing (a focus event ends the round) | | |

### Safety

| Check | Win 10 | Win 11 |
|---|---|---|
| Password fields in Edge, Chrome, a Windows credential dialog: nothing happens | | |
| The same with the letters shown (the eye button), Facebook and another site, in Vivaldi, Chrome, Edge and Firefox | | |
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
| First install: the box "Start Qallap with Windows" is ticked, and it starts after sign-in; unticked, it does not. An upgrade changes nothing | | |
| "About" in the menu opens the window's About tab, in both languages | | |
| Install: firewall rule `Qallap block` exists. Uninstall: it is gone, your files stay | | |

### How to use: tabs, pictures and Sticky Keys

| Check | Win 10 | Win 11 |
|---|---|---|
| Five tabs in each language; each picture moves, loops and matches the lines under it | | |
| Arabic: tab order and boxes read right to left, no letters drawn backwards, keys read "Ctrl + Shift" | | |
| At 100% and 150% scaling nothing is cut off or overlaps | | |
| Resize the window, with animation effects on and off: the picture stays whole | | |
| After the Sticky Keys button, restart Qallap: "Turn the Shift shortcut back on" is still offered | | |
| Windows animation effects off: a still before and after; on again: moves, without reopening | | |
| Window minimized or on the shortcuts page: Qallap uses no processor time | | |
| Five Shifts ask about Sticky Keys; after the button they do not; after turning it back they do | | |
| Sticky Keys already on: no warning and no button | | |
| Keyboard only: Tab reaches the tabs, arrows move between them, the button works and keeps focus | | |
| Screen reader: the tabs and lines are read | | |
| Upgrade from 0.2.3: the window opens once, not on the next start | | |
| `paste-history-size = 0`: no paste tab, also when saved while it is open | | |

### Window, intro and icon (0.2.0)

| Check | Win 10 | Win 11 |
|---|---|---|
| In the try box: `lvpfh` + double Shift, `=d `, undo; no stall | | |
| Both languages at 100% and 150% scaling: nothing cut off; Arabic reads right to left | | |
| Keyboard only: Tab reaches everything, also out of the try box; Esc closes | | |
| Select a row, type a new shortcut and text, press Enter: a new row, the old one unchanged | | |
| Add, change, delete; a comment in the file survives; a change made in Notepad shows | | |
| The icon shows ق / Q in Notepad, Word, Edge and Windows Terminal | | |
| First start shows "How to use" once; left click opens, right click gives the menu | | |
| Upgrade from 0.1.0: one program left, shortcuts and "Start with Windows" kept, firewall rule `Qallap block` only | | |

## Known points to watch

- Programs that raise a focus event on every keystroke would forget the word at
  each key. Record any such program.
- Ctrl+Pause and Ctrl+Scroll Lock arrive from Windows as Break; check the
  selection gesture if one of them is the trigger.
