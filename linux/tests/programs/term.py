#!/usr/bin/python3
"""A VTE terminal (GNOME Terminal's widget) running `cat > FILE`."""
import sys

import gi

gi.require_version("Gtk", "3.0")
gi.require_version("Vte", "2.91")
from gi.repository import GLib, Gtk, Vte  # noqa: E402


def main(out):
    window = Gtk.Window(title="qallap-term")
    term = Vte.Terminal()
    window.add(term)
    term.spawn_async(Vte.PtyFlags.DEFAULT, None,
                     ["/bin/sh", "-c", 'exec cat > "$0"', out],
                     None, GLib.SpawnFlags.DEFAULT, None, None, -1, None, None)
    window.connect("destroy", Gtk.main_quit)
    window.set_default_size(600, 300)
    window.show_all()
    term.grab_focus()
    Gtk.main()


main(sys.argv[1])
