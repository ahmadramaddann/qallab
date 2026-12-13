# Qallab paste history: design (approved 2026-12-13)

Addition to `2026-12-12-qallab-windows-design.md`. Everything there still applies.

## Intent

Paste from recent copies without opening a menu or selecting anything: keep pressing
Ctrl+Alt+V and Qallab walks back through what was copied until you stop. It is faster
than Windows' own history (Win+V), which needs a menu and a selection.

## Goals

1. **Cycle** (main use): each Ctrl+Alt+V replaces what was just pasted with the next
   older copy. Stopping keeps the current one.
2. **Add**: Ctrl+Alt+Shift+V puts the next older copy right after what is already pasted.
3. **Add on a new line**: Ctrl+Alt+Shift+Enter puts the next older copy on a new line.
4. The history lives in memory only.

## Non-goals

Saving history across restarts (asked for, then dropped by the author for the trust
reason below), images or files, a history menu or window, search, pinning, sync.

## Anti-goals

- Copied text is written to disk, a log, or anywhere outside Qallab's memory.
- A password-manager copy enters the history.
- Cycling erases more or fewer characters than Qallab typed.
- A line break in a pasted item sends a chat message or runs a terminal command.
- The clipboard's current contents change because of a paste.

## Approaches

| Route | For | Against |
|---|---|---|
| **Type the item as Unicode (chosen)** | Clipboard untouched; exact erase when cycling; reuses the word-fix typing | Slow for long items (about 1–2 s per 1,000 characters) |
| Put on clipboard, send Ctrl+V, restore | Instant | Races the target program; cannot know what to erase when cycling |
| Hybrid by length | Fast for long items | Two paths, both sets of risks |

Chosen by the author: only typing lets Qallab know exactly what it put in.

## Behaviour

A **paste sequence** starts with any of the three keys and lasts while Ctrl and Alt stay
held. Each press moves one step back in the history (newest first):

| Key | Result |
|---|---|
| Ctrl+Alt+V | Erase the item pasted by the previous press (if any) and type the next older one |
| Ctrl+Alt+Shift+V | Type the next older item right after what is there |
| Ctrl+Alt+Shift+Enter | Type a line break, then the next older item |
| Esc, while Ctrl+Alt are held | Erase everything this sequence typed |

- Releasing Ctrl or Alt ends the sequence; the text stays.
- The three keys can be changed in the settings file (`paste-cycle`, `paste-add`,
  `paste-add-line`), because Word and Excel use Ctrl+Alt+V for Paste Special.
- AltGr+V is a typing key, not this hotkey (AltGr is reported as Ctrl+Alt).
- Past the oldest item, the next press does nothing (no wrap-around).
- One sequence puts at most 10,000 characters on screen, so Esc never holds the keyboard
  for long; a press that would pass that does nothing (author's choice, 2026-12-13).
- Any click, focus change, or other key ends the sequence, as it forgets the last word.

## History

- Qallab listens for clipboard changes and keeps **text only**, newest first.
- Up to 20 items; 5,000 characters each (longer copies are not kept); copying the same
  text again moves it to the top.
- Not recorded: copies marked `ExcludeClipboardContentFromMonitorProcessing` or
  `CanIncludeInClipboardHistory = 0` (what password managers set), copies made while
  focus is in a password field or an ignored program, and Qallab's own clipboard use.
- The history is emptied only when Qallab exits or restarts, or by "Clear paste history"
  in the tray menu. It survives pause, lock and sleep (author's choice). While paused,
  nothing new is recorded and the keys do nothing.
- On by default; `paste-history-size = 0` turns the feature off.
- Its `Debug` output shows only counts, never text.

## Line breaks

A line break is sent as Shift+Enter, which is a new line
in Notepad, Word, browsers and chat programs (where plain Enter sends). Each line break
counts as one character when erasing. In terminal windows, items with a line break are
not typed at all. Line breaks at the end of a copy are dropped when it is recorded. Besides
terminal windows, known terminal programs and xterm.js boxes (VS Code's terminal) count as
terminals; in a terminal Qallab does not recognise, a multi-line item still runs.

## Parts

- `core`: the history list (add, dedupe, limit, clear, filters as inputs) and the
  paste-sequence state machine, which returns `Type`/`Erase` actions. Tested on Linux
  with the simulated text field, including Arabic, لا, line breaks and Esc.
- `win`: clipboard listener (`AddClipboardFormatListener`), the exclusion formats,
  hotkeys through the existing hook, typing through the existing sender.

## Testing

Manual on Windows 10 and 11: Notepad, Word (with Paste Special remapped), Excel cell,
Edge and Chrome forms, WhatsApp (multi-line item must not send), Windows Terminal
(multi-line item refused), a copy from a password manager (must not appear).

## Left to the builder

How the key-holding gate treats keys pressed while a long item is being typed (the
existing 500 ms limit may need a paste-specific rule), and where the work sits in the
plan's order (after Shortcuts is suggested).
