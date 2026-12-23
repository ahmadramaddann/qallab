# Qallap for Ubuntu (GNOME): design

Status: approved by the author on 2026-12-23. Lines marked *(call)* are choices
made while writing, which the author accepted with the rest.

## Why

Text typed in the wrong layout is fixed on Windows with two taps of Shift. The
author wants the same on Ubuntu, with the same promises, in place of a patched
`gswitch`. Qallap sees what people type, so it should hold no more power over the
computer than it needs.

## Goals

- The same gestures, rules and shortcut file format as on Windows.
- No root, no background service, no direct access to the keyboard device.
- One copy of every decision: the existing `core` crate.

**Not goals:** X11 programs, KDE, other desktops, Snap, Flatpak.

**It has failed if** it erases text the user did not mean, touches a password,
leaves a key stuck, or makes the desktop unusable.

## Approaches

| | For | Against |
|---|---|---|
| **A. GNOME extension only (chosen)** | No special rights; simple to install | No X11 programs; follows GNOME versions |
| B. Service + extension | Sees keys in every program | Reads the whole keyboard; needs `sudo`; a fault can stop typing |
| C. IBus engine | Official route | Takes the place of the user's two layouts |

## What the tests showed

Hidden GNOME 50.1 session, Ubuntu 26.04, simulated keys.

- Replacing `vfunc_filter_key_event` of GNOME's input method lets an extension
  see, hold and release keys in order.
- Erasing must queue behind keys still in IBus, and new text must wait until the
  program has erased. A fixed wait is not reliable: 30 ms gave 28 of 30.
- Waiting for the program to report the erased text gave 40 of 40 in GTK and
  40 of 40 in Firefox, with ` asd` typed during the fix and kept in order.
- Password fields are reported by GTK and Firefox, terminals by VTE.
- The لا key types two characters and takes two Backspaces, as on Windows.
- GNOME's JavaScript engine runs WebAssembly. `core` itself has not been tried
  in it.

With the real extension, on the same day, one session at a time. Each program
had 40 fixes, 40 fixes with ` asd` typed at once after them, and (except GTK and
Firefox) 40 fixes undone:

| Program | Right | How it knows the word is erased |
|---|---|---|
| GTK entry | 80 of 80 | The program reports it |
| Firefox | 80 of 80 | The program reports it |
| VS Code editor | 120 of 120 | The program reports it |
| Vivaldi (Chromium's engine; Chromium itself was not installed) | 120 of 120 | The program reports it |
| LibreOffice Writer | 120 of 120 | It never does: Qallap waits 320 to 470 ms |
| Terminal (VTE) | 120 of 120 | It reports nothing: 50 ms |

- VS Code's first run of 40 had one fix not made and one reading that came back
  empty, unexplained, while it was still starting. 120 fixes after a warm-up had
  neither.
- Programs that answer slowly, as Firefox does for some seconds after it starts,
  are left alone: nothing is erased.
- GNOME does not show extensions clicks inside windows. Comparing the text before
  the cursor covers them.
- Not tried: Ptyxis, VS Code's own terminal, LibreOffice Calc.

## Parts

```
crates/core        unchanged decisions, no dependencies
crates/wasm        thin door to core's Session, built for wasm32-unknown-unknown
linux/extension    JavaScript: GNOME calls only, no decisions
linux/tests        the hidden-session tests, made from the experiments
```

- `crates/wasm` uses no binding library, to keep `core`'s rule that all of it can
  be read. *(call)*
- Linux key codes equal the PC scan codes `core` uses for the typing keys. Arrows,
  right Ctrl, right Alt and the Windows key differ and are mapped.
- Layout tables for `us`, `gb` and `ara` are generated from Ubuntu's keyboard data
  and built in, because GNOME gives extensions no way to read them. With any other
  pair Qallap stays off and says so. *(call)*
- Names of programs, terminals and spreadsheets on Linux are added to `core`'s
  field rules.

## One fix

1. Each key goes to `Session`, then on to the program as usual.
2. The second Shift release completes the gesture. New keys are held.
3. If the program reports its text and the text before the cursor does not end
   with the remembered word, nothing is done. This also covers clicks that moved
   the cursor.
4. Backspaces are sent behind any keys still in IBus.
5. When the program reports the word gone, the new text is typed and the layout
   switched. If it reports text but the word is not gone in time, the new text is
   typed just before the held keys must go: giving up there lost the word. If it never reports text (terminals), a fixed 50 ms wait is used. *(call)*
6. Held keys go on, in order. `core`'s limits apply: at most 500 ms.

## Safety

- **Any error**, in JavaScript or `core`, removes the hook, sends on held keys and
  shows a paused icon. It does not retry by itself.
- At start it checks that the GNOME functions it relies on exist. If not, it stays
  off. Only tested GNOME versions are listed; the first is 50.
- It is not active on the lock screen or login screen.
- Fields marked password, hidden or sensitive are left alone and nothing typed
  there is remembered. Some programs do not mark them: pause Qallap there.
- No logs of anything typed. Nothing is written except the user's own files.
- No network: the build fails if the extension uses anything outside a short list
  of allowed GNOME modules, or starts another program. An extension runs inside
  GNOME Shell, so no firewall rule can be made for it alone; the README says so.

## Stages

Each has its own plan, and is tried by the author before the next.

1. **Fix the last word, undo, pause.** Top-bar icon showing ق or Q, with Pause.
   Begins by proving `core` runs inside GNOME, then VS Code, LibreOffice, a
   terminal and Chromium. If one of the four fails, stop and report.
2. **Shortcuts, selection, paste history.** Files in `~/.config/qallap`, same
   format; a `gswitch` shortcuts file can be copied in.
3. **Window and menu in Arabic and English,** with the try box.

## Testing

- `core` tests as today, plus tests of the key mapping and layout tables.
- The hidden-session tests run on the author's machine before each release. CI
  builds and runs the Rust tests; its machines lack GNOME 50. *(call)*
- Always in the hidden session first, never first on the author's desktop.
- A manual list for the real desktop. `gswitch` is paused by the author meanwhile.

## Delivery

A zip on the GitHub pre-release, installed with `gnome-extensions install`, then
log out and in once. *(call)* The GNOME extensions site may refuse compiled code;
that is to be checked before promising it.

## Left to the builder

Names of functions, the shape of the door between JavaScript and `core`, the
drawing of the icon states from the existing tray letters.
