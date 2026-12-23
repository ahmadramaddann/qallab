"""Runs JavaScript inside the hidden session started by session.sh."""
import json
import os
import time

from gi.repository import Gio, GLib

UUID = "qallap@ahmadramaddann.github.io"


class Shell:
    def __init__(self, root):
        self.root = root
        with open(os.path.join(root, "bus")) as f:
            address = f.read().strip()
        flags = (Gio.DBusConnectionFlags.AUTHENTICATION_CLIENT
                 | Gio.DBusConnectionFlags.MESSAGE_BUS_CONNECTION)
        self.bus = Gio.DBusConnection.new_for_address_sync(address, flags, None, None)

    def js(self, code):
        ok, out = self.bus.call_sync(
            "org.gnome.Shell", "/org/gnome/Shell", "org.gnome.Shell", "Eval",
            GLib.Variant("(s)", (code,)), None, Gio.DBusCallFlags.NONE, 10000, None,
        ).unpack()
        if not ok:
            raise RuntimeError(out)
        return json.loads(out) if out else None

    def wait(self, code, seconds=10):
        """Waits until the JavaScript expression is true."""
        end = time.monotonic() + seconds
        while time.monotonic() < end:
            if self.js(f"Boolean({code})"):
                return
            time.sleep(0.02)
        raise TimeoutError(code)
