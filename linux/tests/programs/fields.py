#!/usr/bin/python3
"""A window with a text field, a password field and a text area. Writes what
each holds, and which has the keyboard, to the JSON file given."""
import json
import os
import sys

import gi

gi.require_version("Gtk", "4.0")
from gi.repository import GLib, Gtk  # noqa: E402


def main(out):
    Gtk.init()
    loop = GLib.MainLoop()
    window = Gtk.Window(title=os.path.basename(out))
    box = Gtk.Box(orientation=Gtk.Orientation.VERTICAL)
    entry, password, area = Gtk.Entry(), Gtk.PasswordEntry(), Gtk.TextView()
    area.set_wrap_mode(Gtk.WrapMode.CHAR)
    scroll = Gtk.ScrolledWindow(vexpand=True)
    scroll.set_child(area)
    for widget in (entry, password, scroll):
        box.append(widget)
    window.set_child(box)
    window.set_default_size(500, 400)

    def save(*_):
        buf = area.get_buffer()
        focus = window.get_focus()
        at = [i for i, w in enumerate((entry, password, area))
              if focus and (focus == w or focus.is_ancestor(w))]
        with open(out + ".new", "w") as f:
            json.dump({"at": at[0] if at else -1,
                       "values": [entry.get_text(), password.get_text(),
                                  buf.get_text(*buf.get_bounds(), False)]}, f)
        os.replace(out + ".new", out)

    entry.connect("changed", save)
    password.connect("changed", save)
    area.get_buffer().connect("changed", save)
    window.connect("notify::focus-widget", save)
    window.connect("close-request", lambda *_: loop.quit())
    window.present()
    entry.grab_focus()
    save()
    loop.run()


main(sys.argv[1])
