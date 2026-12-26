<div align="center">

<p><a href="README.md"><img src="docs/media/lang-ar.svg" alt="العربية" width="96"></a></p>

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/brand/logo-for-dark.svg">
  <img src="docs/brand/logo-for-light.svg" alt="قلّاب Qallap" width="460">
</picture>

<h3>Wrong keys, right words. Long texts, short work.</h3>

<p>Typed in the wrong keyboard layout, Arabic or English? Tap <b>Shift twice</b>.</p>
<p>Tired of typing your long email every time? Add a shortcut and go.&nbsp;🚀</p>
<p>Converts a word or selection &nbsp;|&nbsp; Shortcuts for long phrases &nbsp;|&nbsp; Pastes your last 20 copies &nbsp;|&nbsp; No network &nbsp;|&nbsp; Free and open source</p>

<picture><source media="(prefers-color-scheme: dark)" srcset="docs/media/demo-en-night.gif"><img src="docs/media/demo-en.gif" alt="Illustration: lvpfh becomes مرحبا after Shift twice" width="640"></picture>

<a href="https://github.com/ahmadramaddann/qallap/releases/download/v0.5.0/qallap-0.5.0-setup.exe"><img src="docs/media/download-windows-en.svg" alt="Download for Windows (beta)" width="250"></a>
<a href="https://github.com/ahmadramaddann/qallap/releases/download/v0.5.0/qallap-0.5.0-gnome.zip"><img src="docs/media/download-ubuntu-en.svg" alt="Download for Ubuntu (beta)" width="250"></a>
<br>
<a href="https://github.com/ahmadramaddann/qallap/releases/download/v0.5.0/qallap-0.5.0-portable.zip"><img src="docs/media/download-portable-en.svg" alt="Portable zip for Windows (beta)" width="200"></a>

<p>Windows 10 · 11 &nbsp;|&nbsp; Ubuntu 26.04, GNOME 50 (first stage)</p>

[![Release](https://img.shields.io/github/v/release/ahmadramaddann/qallap?include_prereleases&color=2861EC)](https://github.com/ahmadramaddann/qallap/releases)
[![License: MIT](https://img.shields.io/badge/license-MIT-0AA595)](LICENSE)

</div>

## <picture><img src="docs/media/icons/install.svg" alt="" width="26" height="26"></picture>&nbsp;Install

### On Windows

1. Download [`qallap-0.5.0-setup.exe`](https://github.com/ahmadramaddann/qallap/releases/download/v0.5.0/qallap-0.5.0-setup.exe) (or the [portable zip](https://github.com/ahmadramaddann/qallap/releases/download/v0.5.0/qallap-0.5.0-portable.zip)).
2. Run it. Windows warns because the file is **unsigned**.
3. The Qallap window opens by itself on the first start.

To check the file before you run it, see [Check the file](docs/technical.en.md#check-the-file-and-the-network).

### On Ubuntu (a first stage, to try)

It fixes the last word and the selection, and has shortcuts. Paste history and the window are not in it yet.

1. If you use `gswitch`, stop it first: the two cannot work together.
2. Download [`qallap-0.5.0-gnome.zip`](https://github.com/ahmadramaddann/qallap/releases/download/v0.5.0/qallap-0.5.0-gnome.zip), then install it:<br>`gnome-extensions install --force qallap-0.5.0-gnome.zip`
3. Log out and in once.
4. Turn it on:<br>`gnome-extensions enable qallap@ahmadramaddann.github.io`

Arabic and English (US or UK) must both be in your keyboard settings. To remove it, and for the rest, see [Ubuntu in detail](docs/technical.en.md#ubuntu-in-detail).

## <picture><img src="docs/media/icons/usage.svg" alt="" width="26" height="26"></picture>&nbsp;First use

Typed `lvpfh` when you meant مرحبا? Tap **Shift twice**. Qallap rewrites the word and switches the layout.

| You do | Qallap does |
|---|---|
| Double Shift | Converts the last word and switches layout |
| Double Shift again, at once | Puts it back |
| Ctrl + double Shift | Converts the selected text |

"Double Shift" is two taps of the **same** Shift key within 400 ms with nothing in between.

**Changing the keys (Windows):** the "Keys" tab of the window chooses the gesture for the last word and, on its own, for a selection: Shift or Ctrl twice, Ctrl + Shift, Alt + Shift, an F key, or a combination with Ctrl or Alt. Ctrl + Shift and Alt + Shift switch the typing language on many computers, and programs no longer see a combination you choose.

<p align="center"><picture><source media="(prefers-color-scheme: dark)" srcset="docs/media/selection-en-night.gif"><img src="docs/media/selection-en.gif" alt="Illustration: a selection typed in the wrong layout becomes Arabic with Ctrl and Shift twice" width="640"></picture></p>

## <picture><img src="docs/media/icons/shortcuts.svg" alt="" width="26" height="26"></picture>&nbsp;Your shortcuts

Save a long phrase once, then type `=shortcut` and press Space: Qallap types the whole phrase.

**Start a shortcut with = every time: without it nothing appears.** For example `=d`, then Space. A double Shift at once puts back what you typed.

<p align="center"><picture><source media="(prefers-color-scheme: dark)" srcset="docs/media/shortcut-en-night.gif"><img src="docs/media/shortcut-en.gif" alt="Illustration: typing =ty then Space, and Qallap types the full sentence" width="640"></picture></p>

- **On Windows:** add, change and delete them in the window, on the **Shortcuts** tab: a table of what you type and what you get. You never type the `=` in the shortcut box. Put `{date}` or `{time}` in a text to get today's date or the time.
- **On Ubuntu:** they live in a text file, explained in [Ubuntu in detail](docs/technical.en.md#ubuntu-in-detail).

## <picture><img src="docs/media/icons/paste.svg" alt="" width="26" height="26"></picture>&nbsp;Paste recent copies

This one is on Windows. Keep Ctrl and Alt held and press V until you reach the one you want, then let go.

| You press | Qallap does |
|---|---|
| Ctrl + Alt + V | Pastes the newest copy; each further press swaps it for an older one |
| Ctrl + Alt + Shift + V | Adds the next older copy after it |
| Ctrl + Alt + Shift + Enter | Adds it on a new line |
| Esc, with Ctrl + Alt still held | Removes what this round pasted |

The last 20 pieces of text are kept **in memory only** and are gone when Qallap closes. Copies that a password manager marks as secret, and copies made in a password field, are not kept. Clear the history from the tray menu.

Word and Excel use Ctrl + Alt + V for Paste Special. To change the key or turn the history off, see [Settings](docs/technical.en.md#editing-the-files-by-hand-and-settings).

<p align="center"><picture><source media="(prefers-color-scheme: dark)" srcset="docs/media/paste-en-night.gif"><img src="docs/media/paste-en.gif" alt="Illustration: Ctrl and Alt with V again and again pastes copies from newest to oldest" width="640"></picture></p>

## <picture><img src="docs/media/icons/window.svg" alt="" width="26" height="26"></picture>&nbsp;The window and pausing

Left click the Qallap icon (the circle near the clock):

- **Shortcuts:** your table of shortcuts.
- **How to use:** a tab for each feature with a small moving picture, naming the keys in use. It opens after installing and after an update, and has a button that turns off the Sticky Keys question Windows asks after five Shifts.
- A **try box** at the bottom of both pages; nothing typed in it is saved.
- The **العربية / English** button switches the language of the window and menus.

Right click the icon for the menu. The icon shows **ق** while you type Arabic and **Q** while you type English.

**To pause or resume,** press Ctrl + Shift + F12.

## <picture><img src="docs/media/icons/trust.svg" alt="" width="26" height="26"></picture>&nbsp;Your privacy

The program sees everything you type, so it keeps to this:

- **No network,** and the installer adds a firewall rule that blocks the program.
- **Nothing typed or copied is stored.** No files, no logs; the paste history is in memory.
- **Password fields** that Windows reports are left alone.
- **Small and open** (MIT), so it can be read and built by anyone.

## <picture><img src="docs/media/icons/limits.svg" alt="" width="26" height="26"></picture>&nbsp;Before you use it: the main limits

- Some programs do not say a field is secret, and terminal password prompts cannot be detected: **pause Qallap** there.
- It does not work inside windows run as administrator.
- Qallap does not recognise every terminal. In one it misses, each line break in a pasted copy **runs what is before it**.
- The paste keys type wherever the keyboard is. Outside a text box, the letters may act as shortcuts.

Then read [all the limits](docs/technical.en.md#all-the-limits).

## <picture><img src="docs/media/icons/thanks.svg" alt="" width="26" height="26"></picture>&nbsp;Help and other pages

- Found a fault, or have an idea? [Open an issue](https://github.com/ahmadramaddann/qallap/issues). Or write to qallap.app@gmail.com. For security faults, see the [security policy](SECURITY.md).
- [Technical page](docs/technical.en.md): settings, checks, Ubuntu in detail, limits, building from source.
- [Contributing](CONTRIBUTING.md) · [Qallap brand](docs/brand/README.md) · [العربية](README.md)
- MIT licence. Logic translated from [gswitch](https://github.com/arumata/gswitch), © 2025 arumata.
