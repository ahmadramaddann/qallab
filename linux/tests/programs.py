"""The programs typed into, and how to read what they hold."""
import json
import pathlib
import tempfile
import time

HERE = pathlib.Path(__file__).resolve().parent / "programs"

CTRL, SHIFT, ALT, SUPER = 29, 42, 56, 125
TAB, BACKSPACE, SPACE, HOME, LEFT, END = 15, 14, 57, 102, 105, 107
KEYS = dict(zip("1234567890-=qwertyuiop[]asdfghjkl;'`\\zxcvbnm,./ ",
                [*range(2, 14), *range(16, 28), *range(30, 42), *range(43, 54), 57]))


def end_of(text):
    """As page.html shows a text: long ones by their length and end."""
    return f"…{len(text)}…{text[-60:]}" if len(text) > 200 else text


class Program:
    def __init__(self, shell):
        self.s = shell
        shell.js((HERE.parent / "helpers.js").read_text())
        self.open()

    def keys(self, codes, hold=()):
        """Presses keys at once, with no time between them."""
        down = "".join(f"global.q.key({c},true);" for c in hold)
        up = "".join(f"global.q.key({c},false);" for c in reversed(hold))
        self.s.js(f"{down} global.q.taps({json.dumps(list(codes))}); {up} 0")

    def type(self, text):
        self.keys([KEYS[c] for c in text])

    def double_shift(self, then=""):
        """Two taps of Shift, with `then` typed before anything can answer."""
        self.keys([SHIFT, SHIFT, *(KEYS[c] for c in then)])

    def settle(self):
        """Waits until the program answers as fast as it will when in use: it
        is slow for some seconds after starting."""
        quick = 0
        for _ in range(200):
            before = self.state()["around"][0] or ""
            self.type("a")
            start = time.monotonic()
            while (self.state()["around"][0] or "") == before:
                if time.monotonic() - start > 1:
                    break
                time.sleep(0.005)
            quick = quick + 1 if time.monotonic() - start < 0.06 else 0
            if quick == 8:
                return
            time.sleep(0.1)
        raise TimeoutError(f"the program stays slow: {self.state()}")

    def source(self, name):
        self.s.js(f"global.q.source('{name}'); 0")

    def state(self):
        return self.s.js("global.q.state()")

    def until(self, check, what, seconds=3):
        end = time.monotonic() + seconds
        while time.monotonic() < end:
            if check():
                return
            time.sleep(0.02)
        raise TimeoutError(what)

    def result(self, expected, seconds=1.2):
        """The text once it is as expected and stays so, or whatever it is."""
        end = time.monotonic() + seconds
        while time.monotonic() < end and self.read() != end_of(expected):
            time.sleep(0.02)
        time.sleep(0.08)
        return self.read()

    def reset(self, source="us", at=0):
        self.focus(at)
        self.keys([30], hold=[CTRL])
        self.keys([BACKSPACE])
        self.until(lambda: self.read() == "", "the field did not empty")
        self.source(source)
        self.until(lambda: self.state()["source"] == source, "layout")
        time.sleep(0.03)

    def paste(self, text):
        self.s.js("imports.gi.St.Clipboard.get_default().set_text("
                  f"imports.gi.St.ClipboardType.CLIPBOARD, {json.dumps(text)}); 0")
        time.sleep(0.1)
        self.keys([47], hold=[CTRL])

    def look(self):
        raise NotImplementedError

    def read(self):
        look = self.look()
        return end_of(look["values"][look["at"]])

    def focus(self, at):
        for _ in range(6):
            now = self.look()["at"]
            if now == at:
                return
            self.keys([TAB], hold=() if now < at else self.back)
            self.until(lambda: self.look()["at"] != now, "focus to move")
            time.sleep(0.1)
        raise TimeoutError(f"focus on field {at}")


class Gtk(Program):
    back = (CTRL, SHIFT)
    # Where a click lands inside a Latin word, from the cursor GNOME was told of.
    into_latin = -14

    def open(self):
        self.window("fields.json")

    def window(self, name):
        path = f"{self.s.root}/{name}"
        pathlib.Path(path).unlink(missing_ok=True)
        self.s.js(f"global.q.spawn('/usr/bin/python3 {HERE}/fields.py {path}'); 0")
        self.until(lambda: self.state()["title"] == name and self.state()["im"], name, 15)

    def look(self):
        return json.loads(pathlib.Path(f"{self.s.root}/fields.json").read_text())


class Firefox(Program):
    back = (SHIFT,)
    into_latin = 14  # Firefox tells of the start of the field, not the end

    def open(self):
        # A new one each time: after a sudden end Firefox asks questions.
        profile = pathlib.Path(tempfile.mkdtemp(prefix="firefox-", dir=self.s.root))
        (profile / "user.js").write_text(
            'user_pref("browser.aboutwelcome.enabled", false);\n'
            'user_pref("datareporting.policy.dataSubmissionEnabled", false);\n'
            'user_pref("browser.shell.checkDefaultBrowser", false);\n'
            'user_pref("signon.rememberSignons", false);\n'
            'user_pref("termsofuse.bypassNotification", true);\n'
            'user_pref("app.normandy.enabled", false);\n')
        self.s.js("global.q.spawn('/snap/firefox/current/usr/lib/firefox/firefox --no-remote "
                  f"--profile {profile} file://{HERE}/page.html'); 0")
        self.until(lambda: "qallap {" in (self.state()["title"] or ""), "Firefox", 40)
        self.until(lambda: self.state()["im"] and self.look()["at"] == 0, "Firefox's field")
        self.settle()

    def look(self):
        title = self.state()["title"]
        return json.loads(title[title.index("{"):title.rindex("}") + 1])


PROGRAMS = {"gtk": Gtk, "firefox": Firefox}
