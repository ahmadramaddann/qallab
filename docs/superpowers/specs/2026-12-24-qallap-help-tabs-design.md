# Help that is watched rather than read (Windows)

## Why

People should understand each feature by looking, without reading much, and see
this again after an update. Repeated Shift can bring up Windows' Sticky Keys
question, which surprises people who use Qallap's double Shift.

## What the person gets

- "How to use" has one tab per feature: fix the last word, convert a selection,
  shortcuts, paste earlier copies, pause and the icon. The paste tab is left out
  when copies are turned off.
- Each tab: a small looping animation, then at most three short lines.
- The animation shows the text before, the keys lighting as they are pressed, and
  the text after. It names the keys in the person's settings.
- The window opens once after installing and once after each update, on the first
  tab. Today it opens only on the very first start.
- On the first tab, while the trigger uses double Shift and Windows' five-times-Shift
  shortcut is on: a short warning and a button, "Turn off the Shift shortcut in
  Windows". After pressing it, the button offers to turn it back on.

## Rules

- Qallap changes the Windows setting only when the button is pressed, and only the
  shortcut: whether Sticky Keys itself is on is never changed. If Sticky Keys is
  on, neither warning nor button is shown.
- With Windows' animation effects turned off, each tab shows a still picture of
  before, keys and after.
- The animation runs only while it can be seen.
- The text lines say what the animation shows, so nothing is lost to someone who
  cannot see it.
- No new dependency, no picture files, no networking.

## Approaches considered

1. **Drawn by the program (chosen).** Sharp at every screen scale, shows the
   person's own keys, mirrors for Arabic, adds almost no size. More code.
2. **GIF or frame images.** Easier to design, but fixed keys and two languages
   mean many files, blurred at 150%, and a much larger program.
3. **A web view.** Richest, but adds a browser component to a program that
   promises to be small and to have no network.

## How it is built

- A portable module says what a tab's picture shows at a given moment (text,
  selection, which keys are down). It is tested on Linux.
- A small control of our own draws that with GDI, without flicker, from a timer.
- The sub-tabs are a second tab control inside the "How to use" page.
- The `welcomed` file holds the version last shown. A different or empty content
  (everyone coming from 0.2.3 or earlier) opens the window. A folder that cannot
  be written never does.
- Sticky Keys: `SPI_GETSTICKYKEYS` and `SPI_SETSTICKYKEYS`, clearing only
  `SKF_HOTKEYACTIVE`, saved for the user; no administrator rights.

## Not now

The Ubuntu extension has no window, so nothing changes there. Uninstalling does
not turn the shortcut back on; the button does.
