# How Qallap is put together

Every **decision** is in `core`; every **Windows call** is in `win`, every **GNOME call**
in `linux/extension`.

```
crates/core   no dependencies, no unsafe, tested on any computer
crates/win    hooks, sending keys, layouts, focus, clipboard, tray
crates/wasm   core's Session as WebAssembly: plain functions of numbers
linux         the GNOME extension, its build and its tests
```

## core

| Module | Holds |
|---|---|
| `keys`, `table`, `convert` | Keys, what each key types per layout, conversion |
| `memory` | The word being typed, as keys and characters |
| `clips` | Recent copies for pasting, in memory only |
| `gesture` | Double Shift and the other triggers |
| `engine` | What one key event means: at most one `Action` |
| `gate` | Holding keys while a replacement is written |
| `session` | Engine + gate + jobs, with tickets so late work cannot type |
| `shortcuts`, `settings`, `field` | File formats, password and terminal rules |

## win: four threads

| Thread | Does | Must never |
|---|---|---|
| hook (`hook.rs`) | Keyboard and mouse hooks; calls `Session` | Block. Windows drops slow hooks |
| typist (`worker.rs`) | Sends replacements and held keys | Wait on other programs |
| worker (`worker.rs`) | Password check, shortcuts file, selection | |
| tray (`tray.rs`) | Icon, menu, settings and layout changes, lock and sleep | |

## The window

`win/src/window` draws the shortcuts and help on the tray's thread with plain
Win32 controls. Editing the file is `core/src/shortcuts_doc.rs`, which changes
only the line concerned; `win/src/paths.rs` saves it only if nobody else has
changed it.

## One fix, step by step

1. The hook gives each key to `Session`; the engine remembers the word.
2. The second Shift release completes the gesture. The gate closes and a
   `Replace` job goes to the typist. Keys typed from now are held.
3. The typist checks the job is still wanted (same ticket, same window, in time),
   sends Backspaces and the new text in pieces of 100 characters (a word is one
   piece), and switches layout.
4. It reports done. Held keys are sent on, through the hook again, so the engine
   sees them. When none are left the gate opens.

For a fix or a shortcut of up to 100 characters the gate never holds longer
than 500 ms. A longer text gets 3 ms more for each character, and a click or a
change of window stops it between two pieces. If keys are still held 150 ms
before the limit, the job is given up and they are sent on while the gate is
still closed, so newer keys queue behind them. A click or change of window
cancels the job and releases the keys.

A selection fix (Ctrl + double Shift) is asked for at the second tap, with Ctrl
still held: the job carries the releases, the worker sends them, and only then
copies with Ctrl + Insert.

## One paste

A paste key is pressed while Ctrl and Alt are held, and a pasted item can be long.

- The job lists the held modifiers. The typist lets go of them, after a key that
  does nothing (so that no menu opens and no layout switches), and types in pieces
  of 100 characters, looking before each whether the job is still wanted.
- They are not pressed again, unless some other key is about to reach the program;
  then they are queued ahead of it. An administrator window hides releases, so
  focusing one forgets them.
- Keys wait for the whole item: 500 ms plus 3 ms a character. One round of pasting
  is at most 10,000 characters, so the worst wait is about 30 seconds, and a click
  ends it at once.

## On GNOME

A selection is not copied. The extension takes it from the text the program reports
around its cursor or, if that shows none, from the primary selection, and only while
no key, click or change of window has followed it. The new text is committed over it
through the input method, so no key is let go or erased.

The extension replaces `vfunc_filter_key_event` of GNOME's input method, so it sees
each key before IBus and the program do. `hook.js` gives the key to `core` through
`core.js`, and carries out the job that comes back; the form of a job is in
`crates/wasm/src/door.rs`. One fix:

1. Wait until IBus has answered every earlier key, then until the program reports
   the word before the cursor. If it does not, nothing is done. A click or touch in
   the focused window also reaches the hook, as `vfunc_reset`, and forgets the word:
   terminals report nothing to compare with.
2. Send Backspaces, and wait until the program reports the word gone. Text typed
   sooner can land among the letters still being erased.
3. Once Backspaces are sent the new text is owed, and `_pay` types it: when the word is
   gone, or before anything that ends the wait, such as `core` letting the held keys go,
   a pause or an error. If the focus leaves, the text is dropped: Mutter has already let
   go of the field, so it would reach another one or none. LibreOffice never reports the
   erasing, so there it always takes that long. Terminals report nothing at all, and get
   50 ms. GTK may remove a space together with a vowel mark; the space is typed again.
4. Change the layout and wait for GNOME to say it has, then send on the held keys,
   through IBus again.

Firefox does not report text that Qallap typed, nor a report equal to the last one.
Undo there compares with the report from before, and waits for the full time.

Any exception, from JavaScript or a trap in the WebAssembly, removes the hook and
sends on the held keys. `linux/check-modules.sh` allows only a short list of modules.
`crates/wasm/src/tables.rs` is written by `linux/gen_tables.py` from Ubuntu's keyboard
data.

## Safety rules built into the code

- Erase counts are in characters; a key that types two (لا) counts two.
- A lone Alt or Windows press, or any doubt, forgets the word.
- No restore of emoji sequences: one Backspace would remove several characters.
- Auto-repeat of a key already down is dropped during a fix, so none sticks.
- Held events keep their order: a release never overtakes a held press.
- The pause hotkey and a single-key trigger are swallowed, press and release, so
  they do not also act in the program (Ctrl+Shift+F12 is Print in Word).
- In spreadsheets a multi-line selection is left alone.
- A line break in a converted selection is typed as Shift+Enter, so a chat
  message is not sent half-written.
- Copied text ending in a line break is ignored: editors copy the whole line
  when nothing is selected.
- A selection copy that has not arrived in a second may still come: clipboard
  changes are ignored for 3 more seconds.
- Line breaks at the end of a copy are dropped before it enters the history, so
  pasting a copied line does not run or send it.
- Types that hold typed text print only lengths in `Debug`; there is no logging.

The design and the original plan are in [`superpowers/`](superpowers/).
