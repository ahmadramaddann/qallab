<p align="right"><a href="technical.md">العربية</a></p>

# Technical page

More than the [Qallap page](../README.en.md) holds, for those who want it.

- [Editing the files by hand, and settings](#editing-the-files-by-hand-and-settings)
- [Check the file and the network](#check-the-file-and-the-network)
- [Ubuntu in detail](#ubuntu-in-detail)
- [All the limits](#all-the-limits)
- [Build it yourself](#build-it-yourself)

## <picture><img src="media/icons/settings.svg" alt="" width="26" height="26"></picture>&nbsp;Editing the files by hand, and settings

On Windows, shortcuts and settings are plain text files in `%APPDATA%\qallap`; the settings open from "Edit settings" in the menu. Saved changes apply by themselves. One shortcut per line, `shortcut, alias = text`; `{date}` and `{time}` are filled in. Shortcuts work in either layout. Ideas: [`suggestions/common.txt`](../suggestions/common.txt).

```
سلام = السلام عليكم ورحمة الله وبركاته
d, date = {date}
```

Turn the paste history off with `paste-history-size = 0`. Word and Excel use Ctrl + Alt + V for Paste Special: change the key with `paste-cycle`.

## <picture><img src="media/icons/trust.svg" alt="" width="26" height="26"></picture>&nbsp;Check the file and the network

Compare your download with [`SHA256SUMS`](https://github.com/ahmadramaddann/qallap/releases/download/v0.5.0/SHA256SUMS). In PowerShell:

```
Get-FileHash qallap-0.5.0-setup.exe
```

No networking library is imported (checked on every build), and the installer adds a firewall rule that blocks the program. Check it yourself with `llvm-readobj --coff-imports qallap.exe`: no `ws2_32`, `winhttp` or `wininet`.

[![CI](https://github.com/ahmadramaddann/qallap/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/ahmadramaddann/qallap/actions/workflows/ci.yml)

## <picture><img src="media/icons/terminal.svg" alt="" width="26" height="26"></picture>&nbsp;Ubuntu in detail

An extension for GNOME 50 on Ubuntu 26.04 (Wayland). The install steps are on the [Qallap page](../README.en.md#on-ubuntu-a-first-stage-to-try). It fixes the last word with a double Shift, puts it back, converts the selection with Ctrl + double Shift, pauses from its icon or with Ctrl + Shift + F12, and has shortcuts. Paste history and the window are not in it yet.

Your shortcuts are in `~/.config/qallap/shortcuts.txt`, one `shortcut = text` per line, as on Windows; a `gswitch` shortcuts file can be copied there. Changes count at once. With no file, the examples apply: `=سلام`, `=جزاك`, `=بسم`, `=d` and `=t`.

**Start a shortcut with = every time: without it nothing appears.** For example `=d`, then Space. A double Shift at once puts back what you typed.

To remove it:

```
gnome-extensions uninstall qallap@ahmadramaddann.github.io
```

- It needs no administrator rights, does not read the keyboard device, and is off on the
  lock screen.
- On any error it stops by itself, leaves the keyboard working and dims its icon.
- Some programs do not say a field is secret, and terminal password prompts cannot be
  detected: pause it there.
- If you move to another window or field while a fix is being made, the word is lost. It
  is never typed somewhere else.
- In a terminal, a word typed with Arabic vowel marks is left as it is, and a selection
  is not converted.
- In Firefox, select with the mouse or Shift + arrows: it tells the system nothing of
  Ctrl + A. If you press another key after selecting (even Ctrl + C), select again.
- Ctrl + Shift + F12 works while the cursor is in a text field; elsewhere use the icon.
- It does not work in old X11 programs. In LibreOffice a fix takes about half a second.
- An extension is part of GNOME itself, so no firewall rule can be made for it alone.
  Instead, its build fails if it uses the network or starts another program.

## <picture><img src="media/icons/limits.svg" alt="" width="26" height="26"></picture>&nbsp;All the limits

- Some programs do not say a field is secret, and terminal password prompts cannot be
  detected: pause Qallap there.
- It does not work inside windows run as administrator.
- The portable version has no firewall rule.
- Converting a selection may copy it for a moment and then restore your clipboard. With
  Windows cloud clipboard on, the other program may sync its own copy. A program that
  takes more than a second to copy can leave the selection on your clipboard. When no copy
  comes back within that second, nothing copied in the next 3 seconds enters the paste
  history.
- Converting a selection from Arabic to English reads لا as the `b` key, since text alone
  cannot say whether it was `gh`. Fixing the last word is always exact.
- Autocorrect and address-bar suggestions can change text underneath it.
- Copies over 5,000 characters are not kept, and one round of pasting puts at most 10,000
  characters on screen.
- A copy with an emoji or a tab is pasted but not swapped out by the next press, because
  programs differ in how they delete it. Terminals and spreadsheets skip copies of several
  lines. Line breaks at the end of a copy are dropped.
- Qallap does not recognise every terminal. In one it misses, each line break in a pasted
  copy runs what is before it.
- The paste keys type wherever the keyboard is, text box or not. Outside one, the letters
  may act as shortcuts, and pressing V again sends Backspaces.
- Right after a paste, Ctrl, Alt or Shift still held down do not apply to a click or the
  mouse wheel. Let go and press again.
- In Excel, LibreOffice and WPS a selection of several lines is left alone, because a line
  break would leave the cell. Web spreadsheets such as Google Sheets cannot be told apart
  from other pages: do not convert a multi-line selection there.

## <picture><img src="media/icons/terminal.svg" alt="" width="26" height="26"></picture>&nbsp;Build it yourself

```sh
cargo build --release      # on Windows 10 or 11, with Rust stable
linux/build.sh             # the GNOME extension; needs the wasm32-unknown-unknown target
```

See [CONTRIBUTING.md](../CONTRIBUTING.md), [ARCHITECTURE.md](ARCHITECTURE.md) and [SECURITY.md](../SECURITY.md).
