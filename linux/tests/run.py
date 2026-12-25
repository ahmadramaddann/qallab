#!/usr/bin/python3
"""Tests of the extension in a hidden session.

    run.py DIR PROGRAM [TEST...]    DIR as given to session.sh, PROGRAM from
                                    programs.py; all tests if none is named
"""
import json
import pathlib
import sys
import time
import traceback
from collections import Counter
from contextlib import contextmanager

from programs import ALT, CTRL, END, HERE, KEYS, LEFT, PROGRAMS, SHIFT, SPACE, SUPER, TAB, end_of
from shell import UUID, Shell

TESTS = {}
WORD, FIXED = "lvpfh", "مرحبا"


def test(function):
    TESTS[function.__name__] = function
    return function


def equal(got, expected):
    assert got == expected, f"got {got!r}, expected {expected!r}"


STATE = f"Main.extensionManager.lookup('{UUID}').stateObj"


@test
def core_runs(p):
    s = p.s
    s.wait(f"Main.extensionManager.lookup('{UUID}')")
    equal(s.js(f"Main.extensionManager.lookup('{UUID}').error || null"), None)
    s.wait(STATE)
    jobs = s.js(f"""(() => {{
        const core = {STATE}.newCore('us', 'ara');
        let ms = 1000;
        const jobs = [];
        for (const code of [38, 47, 25, 33, 35, 42, 42])
            for (const down of [true, false])
                jobs.push(core.key(code, down, false, ms += 5, 0, 1));
        return [jobs.pop(), jobs.every(j => j.verdict === 0 && !j.job), core.busy(), core.live()];
    }})()""")
    equal(jobs, [{"verdict": 0, "job": {
        "kind": "replace", "ticket": jobs[3], "erase": 5, "layout": 3,
        "was": "lvpfh", "text": "مرحبا"}}, True, True, jobs[3]])


def trials(p, count, trial, expected, **reset):
    """Every trial must be right: one in forty wrong is someone's text."""
    seen = Counter()
    for i in range(count):
        p.reset(**reset)
        trial()
        got = p.result(expected)
        seen[got] += 1
        if got != expected:
            print(f"  number {i + 1}: {got!r}", flush=True)
    stats = p.s.js(f"{STATE}._hook?.stats ?? null")
    print(f"  {seen[expected]} of {count}  {stats}  copies missed: {getattr(p, 'missed', 0)}", flush=True)
    equal(dict(seen), {expected: count})


@test
def fix(p):
    def trial():
        p.type(WORD)
        time.sleep(0.05)
        p.double_shift()
    trials(p, 40, trial, FIXED)
    equal(p.state()["source"], "ara")


@test
def fix_typing(p):
    def trial():
        p.type(WORD)
        p.double_shift(" asd")
    trials(p, 40, trial, FIXED + " شسي")


@test
def fix_lam_alef(p):
    def trial():
        p.type(WORD)
        p.double_shift(" b")
    trials(p, 20, trial, FIXED + " \u0644\u0627")


@test
def undo(p):
    p.reset()
    p.type(WORD)
    p.double_shift()
    equal(p.result(FIXED), FIXED)
    p.double_shift()
    equal(p.result(WORD), WORD)
    equal(p.state()["source"], "us")


@test
def undo_trials(p):
    def trial():
        p.type(WORD)
        p.double_shift()
        time.sleep(0.6)
        p.double_shift()
    trials(p, 40, trial, WORD)
    equal(p.state()["source"], "us")


def today():
    """What `=d` and Space give with no shortcuts file."""
    return time.strftime("%d/%m/%Y ")


@test
def shortcut(p):
    def trial():
        p.type("=d ")
    trials(p, 40, trial, today())


@test
def shortcut_undo(p):
    def trial():
        p.type("=d ")
        time.sleep(0.6)
        p.double_shift()
    trials(p, 40, trial, "=d ")


@test
def shortcut_own(p):
    """The user's own file, read at the moment it is needed."""
    folder = pathlib.Path(p.s.root, "config", "qallap")
    folder.mkdir(exist_ok=True)
    file = folder / "shortcuts.txt"
    file.write_text("\ufeffme = أنا\r\n", encoding="utf-8")
    try:
        def trial():
            p.type("=me ")
        trials(p, 10, trial, "أنا ")
    finally:
        file.unlink()


@test
def shortcut_undo_long(p):
    """Hundreds of Backspaces: the old text must come after the last of them."""
    folder = pathlib.Path(p.s.root, "config", "qallap")
    folder.mkdir(exist_ok=True)
    file = folder / "shortcuts.txt"
    file.write_text("big = " + "x" * 400 + "\n", encoding="utf-8")
    try:
        def trial():
            p.type("=big ")
            time.sleep(1)
            p.double_shift()
            time.sleep(3)
        trials(p, 10, trial, "=big ")
    finally:
        file.unlink()


@test
def undo_second_line(p):
    """Firefox then reports the line above, both before and after erasing."""
    seen = Counter()
    for _ in range(15):
        p.reset(at=2)
        p.paste("hello\n")
        p.result("hello\n")
        p.type(WORD)
        p.double_shift()
        equal(p.result("hello\n" + FIXED), "hello\n" + FIXED)
        p.double_shift()
        seen[p.result("hello\n" + WORD)] += 1
    p.reset(at=2)
    equal(dict(seen), {"hello\n" + WORD: 15})


@test
def after_arabic(p):
    p.reset("ara")
    p.type(WORD + " ")
    equal(p.result(FIXED + " "), FIXED + " ")
    p.source("us")
    p.type(WORD)
    p.double_shift()
    equal(p.result(f"{FIXED} {FIXED}"), f"{FIXED} {FIXED}")


def unchanged(p, text):
    time.sleep(0.6)
    equal(p.read(), text)


@test
def password(p):
    p.reset()
    p.reset(at=1)
    p.type(WORD)
    p.double_shift()
    unchanged(p, WORD)
    p.focus(2)
    p.double_shift()
    unchanged(p, "")
    p.focus(1)
    equal(p.read(), WORD)
    p.reset(at=1)


def click_inside(p, dx):
    """Clicks beside the cursor, dx away, and checks that the cursor moved."""
    time.sleep(0.3)
    state = p.state()
    at = state["cursor"]
    p.s.js(f"global.q.click({at['x'] + dx}, {at['y'] + at['height'] / 2}); 0")

    def moved():
        text, cursor, _ = p.state()["around"]
        return text and cursor < len(text)
    p.until(moved, "the click to move the cursor")


@test
def clicked(p):
    p.reset()
    p.type(WORD)
    equal(p.result(WORD), WORD)
    click_inside(p, p.into_latin)
    p.double_shift()
    unchanged(p, WORD)


@test
def clicked_after_fix(p):
    p.reset()
    p.type(WORD)
    p.double_shift()
    equal(p.result(FIXED), FIXED)
    click_inside(p, 14)
    p.double_shift()
    unchanged(p, FIXED)


@test
def selected(p):
    p.reset()
    p.type(WORD)
    p.keys([LEFT, LEFT], hold=[SHIFT])
    p.double_shift()
    unchanged(p, WORD)


def fix_selection(p, expected):
    """Ctrl held through both taps, and still held while the text is replaced."""
    p.s.js(f"global.q.key({CTRL}, true); global.q.taps({[SHIFT, SHIFT]}); 0")
    time.sleep(0.8)
    p.s.js(f"global.q.key({CTRL}, false); 0")
    equal(p.result(expected), expected)


@test
def selection_all(p):
    # Firefox says nothing of Ctrl+A, neither to GNOME nor in PRIMARY.
    expected = WORD if type(p).__name__ == "Firefox" else FIXED
    for _ in range(5):
        p.reset()
        p.type(WORD)
        equal(p.result(WORD), WORD)
        p.keys([KEYS["a"]], hold=[CTRL])
        time.sleep(0.5)
        fix_selection(p, expected)
        equal(p.state()["source"], "ara" if expected == FIXED else "us")


@test
def selection_part(p):
    p.reset()
    p.type(f"123 {WORD}")
    equal(p.result(f"123 {WORD}"), f"123 {WORD}")
    p.keys([LEFT] * len(WORD), hold=[SHIFT])
    time.sleep(0.2)
    fix_selection(p, f"123 {FIXED}")


@test
def selection_dropped(p):
    """A selection given up with an arrow is not converted afterwards."""
    p.reset()
    p.type(WORD)
    equal(p.result(WORD), WORD)
    p.keys([LEFT] * len(WORD), hold=[SHIFT])
    time.sleep(0.2)
    p.keys([END])
    time.sleep(0.2)
    p.s.js(f"global.q.key({CTRL}, true); global.q.taps({[SHIFT, SHIFT]}); 0")
    time.sleep(0.6)
    p.s.js(f"global.q.key({CTRL}, false); 0")
    equal(p.result(WORD), WORD)


@test
def long(p):
    before = ("hello there " * 5 + "\n") * 330
    p.reset(at=2)
    p.paste(before)
    p.result(before, 5)
    p.type(WORD)
    p.double_shift(" asd")
    wanted = before + FIXED + " شسي"
    equal(p.result(wanted, 3), end_of(wanted))
    p.reset(at=2)


@test
def super_space(p):
    p.reset()
    for _ in range(2):
        p.keys([SPACE], hold=[SUPER])
        time.sleep(0.4)
    equal(p.state()["source"], "us")
    p.type(WORD)
    p.double_shift()
    equal(p.result(FIXED), FIXED)


@test
def alt_tab(p):
    p.reset()
    title = p.state()["title"]
    path = f"{p.s.root}/other.json"
    p.s.js(f"global.q.spawn('/usr/bin/python3 {__file__.rsplit('/', 1)[0]}/programs/fields.py {path}'); 0")
    p.until(lambda: p.state()["title"] == "other.json", "second window", 15)
    try:
        p.keys([TAB], hold=[ALT])
        p.until(lambda: p.state()["title"] == title, "back in the first window")
        p.until(lambda: p.state()["im"], "its field")
        p.source("us")
        time.sleep(0.1)
        p.type(WORD)
        p.double_shift()
        equal(p.result(FIXED), FIXED)
    finally:
        p.s.js("global.get_window_actors().map(a => a.meta_window)"
               ".find(w => w.title === 'other.json')?.delete(0); 0")
        time.sleep(0.3)


@test
def other_layouts(p):
    p.reset()
    set_to = lambda ids: p.s.js(
        "const S = imports.gi.Gio.Settings.new('org.gnome.desktop.input-sources');"
        "S.set_value('sources', new imports.gi.GLib.Variant('a(ss)', "
        f"[{','.join(f'[`xkb`,`{i}`]' for i in ids)}])); 0")
    try:
        set_to(["us", "fr"])
        p.until(lambda: p.s.js(f"{STATE}._hook === null"), "the hook to be removed")
        equal(icon(p)[1], True)
        assert "Arabic and English" in p.s.js(f"{BUTTON}._status.label.text")
        p.type(WORD)
        p.double_shift()
        unchanged(p, WORD)
    finally:
        set_to(["us", "ara"])
    p.until(lambda: p.s.js(f"{STATE}._hook !== null"), "the hook to return")
    p.reset()
    p.type(WORD)
    p.double_shift()
    equal(p.result(FIXED), FIXED)


class Frozen:
    """The program's report stays as it is now, as in LibreOffice, which never
    tells that the word was erased: every wait takes its full time."""

    def __init__(self, p):
        self.p = p

    def __enter__(self):
        self.p.s.js("{ const r = Main.inputMethod.getSurroundingText();"
                    "Main.inputMethod.getSurroundingText = () => r; } 0")

    def __exit__(self, *_):
        self.p.s.js("delete Main.inputMethod.getSurroundingText; 0")


def after(p, ms, code):
    p.s.js(f"imports.gi.GLib.timeout_add(0, {ms}, () => {{ {code}; return false; }}); 0")


@test
def key_after_a_pause(p):
    """The next key comes while the program still has not told."""
    seen = {}
    for ms in range(300, 520, 20):
        p.reset()
        p.type(WORD)
        p.reported(WORD)
        with Frozen(p):
            p.double_shift()
            after(p, ms, "global.q.taps([31])")
            time.sleep(0.8)
        if (got := p.result(FIXED + "س")) != FIXED + "س":
            seen[ms] = got
    equal(seen, {})


@test
def interrupted(p):
    """Once the word is erased, the new one is typed whatever happens."""
    seen = {}
    for name, code in {
        "layout": "global.q.source('us')",
        "pause": f"{STATE}._hook.togglePause()",
        "click": f"{STATE}._hook._interrupt()",
        "error": f"{STATE}._hook._fail(new Error('x'))",
    }.items():
        p.reset()
        p.type(WORD)
        p.reported(WORD)
        with Frozen(p):
            p.double_shift()
            after(p, 150, code)
            time.sleep(0.8)
        if (got := p.result(FIXED)) != FIXED:
            seen[name] = got
        recover(p)
    equal(seen, {})


def activate(title):
    return ("global.get_window_actors().map(a => a.meta_window)"
            f".find(w => w.title === {json.dumps(title)}).activate(0)")


def gtk_only(p):
    """Says so when skipped: these rely on the GTK program's title and layout."""
    if type(p).__name__ == "Gtk":
        return True
    print("  skipped: GTK only", flush=True)
    return False


@test
def left_during_fix(p):
    """The window is left once the word is erased: the new word is lost, and
    never typed into the other window."""
    if not gtk_only(p):
        return
    path = pathlib.Path(p.s.root, "other.json")
    with other_window(p, f"/usr/bin/python3 {HERE}/fields.py {path}", "other.json") as back:
        back()
        p.until(lambda: p.state()["title"] != "other.json" and p.state()["im"], "back")
        first = p.state()["title"]
        p.reset()
        p.type(WORD)
        p.reported(WORD)
        with Frozen(p):
            p.double_shift()
            after(p, 150, activate("other.json"))
            time.sleep(0.8)
        equal(p.state()["title"], "other.json")
        equal(json.loads(path.read_text())["values"], ["", "", ""])
        back()
        p.until(lambda: p.state()["title"] == first and p.state()["im"], "back again")
        equal(p.read(), "")


@test
def left_field_during_fix(p):
    """The same for another field of one program, clicked into during a fix."""
    if not gtk_only(p):
        return
    p.reset()
    p.type(WORD)
    p.reported(WORD)
    with Frozen(p):
        p.double_shift()
        after(p, 150, "const r = global.display.focus_window.get_frame_rect();"
                      "global.q.click(r.x + r.width / 2, r.y + r.height - 40)")
        time.sleep(0.8)
    equal(p.look()["at"], 2)
    equal(p.look()["values"], ["", "", ""])
    p.reset(at=2)


@test
def clicked_terminal(p):
    """A terminal reports nothing, so only the click itself can tell."""
    out = pathlib.Path(p.s.root, "clicked.txt")
    with other_window(p, f"/usr/bin/python3 {HERE}/term.py {out}", "qallap-term"):
        time.sleep(1)
        p.source("us")
        time.sleep(0.1)
        p.type(WORD)
        time.sleep(0.2)
        p.s.js("{ const r = global.display.focus_window.get_frame_rect();"
               "global.q.click(r.x + r.width / 2, r.y + r.height / 2); } 0")
        time.sleep(0.3)
        p.double_shift()
        time.sleep(0.6)
        p.keys([28])
        time.sleep(0.2)
        equal(out.read_text(), WORD + "\n")


@test
def stream(p):
    """Keys that keep coming while a held lam-alef waits: none lost or moved."""
    for gap in (15, 30, 45):
        p.reset()
        p.type(WORD)
        p.reported(WORD)
        with Frozen(p):
            p.double_shift(" b")
            for n in range(24):
                after(p, 20 + n * gap, f"global.q.taps([{(30, 31, 32, 33)[n % 4]}])")
            time.sleep(1.6)
        expected = FIXED + " لا" + "شسيب" * 6
        equal(p.result(expected), expected)


@test
def capital_during_fix(p):
    p.reset()
    p.type(WORD)
    p.s.js("global.q.taps([42, 42, 57]); global.q.key(42, true); global.q.taps([35]);"
           "global.q.key(42, false); global.q.taps([31]); 0")
    equal(p.result(FIXED + " أس"), FIXED + " أس")


@test
def ctrl_after_gesture(p):
    # Figures first: Writer gives the first word of a text a capital.
    for ms in (0, 1, 2, 3, 4, 5, 6, 8, 10, 15, 20, 60) * 3:
        p.reset()
        p.type("123 ")
        p.type(WORD)
        equal(p.result("123 " + WORD), "123 " + WORD)
        p.double_shift()
        after(p, ms, "global.q.key(29, true)")
        time.sleep(0.3)
        p.s.js("global.q.key(29, false); 0")
        got = p.result("123 " + FIXED)
        assert got in ("123 " + WORD, "123 " + FIXED), f"{ms} ms: {got!r}"


@test
def ibus_lost(p):
    """Held keys arrive although GNOME has lost its connection to IBus."""
    p.reset()
    p.type(WORD)
    p.reported(WORD)
    with Frozen(p):
        p.double_shift(" asd")
        after(p, 200, "global.savedIbus = Main.inputMethod._context; Main.inputMethod._context = null")
        time.sleep(0.8)
        p.s.js("Main.inputMethod._context = global.savedIbus; 0")
    equal(p.result(FIXED + " شسي"), FIXED + " شسي")


@contextmanager
def other_window(p, command, title):
    first = p.state()["title"]
    p.s.js(f"global.q.spawn({json.dumps(command)}); 0")
    p.until(lambda: p.state()["title"] == title and p.state()["im"], title, 15)
    windows = "global.get_window_actors().map(a => a.meta_window)"
    try:
        yield lambda: p.s.js(f"{windows}.find(w => w.title === {json.dumps(first)}).activate(0); 0")
    finally:
        p.s.js(f"{windows}.find(w => w.title === '{title}')?.delete(0); 0")
        p.until(lambda: p.state()["title"] != title, "the window to close")
        time.sleep(0.3)


@test
def shift_released_elsewhere(p):
    """Shift goes down here and up where we cannot see it."""
    p.reset()
    p.s.js("global.q.key(42, true); 0")
    path = f"{p.s.root}/other.json"
    with other_window(p, f"/usr/bin/python3 {HERE}/fields.py {path}", "other.json") as back:
        p.s.js(f"{{ const h = {STATE}._hook, f = h._filter;"
               "h._filter = e => e.get_key_code() === 50 ? false : f.call(h, e);"
               "global.q.key(42, false);"
               "imports.gi.GLib.timeout_add(0, 100, () => { delete h._filter; return false; }); } 0")
        time.sleep(0.3)
        back()
        p.until(lambda: p.state()["title"] != "other.json" and p.state()["im"], "back")
        fixes(p)


@test
def then_a_terminal(p):
    """A program that reports nothing, after one that does."""
    p.reset()
    p.type("hello")
    equal(p.result("hello"), "hello")
    out = pathlib.Path(p.s.root, "term.txt")
    with other_window(p, f"/usr/bin/python3 {HERE}/term.py {out}", "qallap-term"):
        time.sleep(1)
        p.source("us")
        time.sleep(0.1)
        p.type(WORD)
        p.double_shift()
        time.sleep(0.6)
        p.keys([28])
        time.sleep(0.2)
        equal(out.read_text(), FIXED + "\n")


def fixes(p):
    p.reset()
    p.type(WORD)
    p.double_shift()
    equal(p.result(FIXED), FIXED)


def recover(p):
    """Ends a pause or a stop, which turning off and on keeps on purpose."""
    p.s.js(f"if ({BUTTON}._restart.visible) {BUTTON}._restart.activate(null);"
           f"if ({BUTTON}._switch.state) {BUTTON}._switch.toggle(); 0")
    restart(p)


def restart(p, between=""):
    """Turns the extension off and on, as from GNOME's Extensions program."""
    manager = "Main.extensionManager"
    p.s.js(f"{manager}.disableExtension('{UUID}'); 0")
    p.s.wait(f"{manager}.lookup('{UUID}').state === 2")
    p.s.js(f"{between}; 0")
    p.s.js(f"{manager}.enableExtension('{UUID}'); 0")
    p.s.wait(f"{manager}.lookup('{UUID}').state === 1")


BUTTON = f"Main.panel.statusArea['{UUID}']"


def icon(p):
    """The letter shown, and whether it is dimmed."""
    letter, opacity = p.s.js(f"[{BUTTON}._letter.text, {BUTTON}._letter.opacity]")
    assert opacity in (100, 255), opacity
    return letter, opacity == 100


@test
def shows_language(p):
    p.reset("us")
    equal(icon(p), ("Q", False))
    p.source("ara")
    time.sleep(0.1)
    equal(icon(p), ("ق", False))
    p.source("us")
    time.sleep(0.1)
    equal(icon(p), ("Q", False))


def paused_and_back(p, toggle):
    p.reset()
    toggle()
    time.sleep(0.1)
    equal(icon(p), ("Q", True))
    equal(p.s.js(f"{BUTTON}._switch.state"), True)
    p.type(WORD)
    p.double_shift()
    unchanged(p, WORD)
    toggle()
    time.sleep(0.1)
    equal(icon(p), ("Q", False))
    equal(p.s.js(f"{BUTTON}._switch.state"), False)
    fixes(p)


@test
def pause_menu(p):
    paused_and_back(p, lambda: p.s.js(f"{BUTTON}._switch.toggle(); 0"))


@test
def pause_hotkey(p):
    paused_and_back(p, lambda: p.keys([88], hold=[CTRL, SHIFT]))


def stops(p, breakage, expected):
    """After an error in the middle of a fix the keyboard is as without Qallap."""
    restart(p)
    p.reset()
    log = open(f"{p.s.root}/shell.log")
    log.seek(0, 2)
    p.s.js(breakage)
    p.type(WORD)
    p.double_shift(" asd")
    equal(p.result(expected), expected)
    equal(icon(p), ("Q", True))
    equal(p.s.js(f"{STATE}._hook"), None)
    assert p.s.js(f"{BUTTON}._status.visible"), "no reason in the menu"
    p.type(" x")
    equal(p.result(expected + " x"), expected + " x")
    logged = log.read()
    assert "Qallap stopped" in logged, "nothing in the log"
    for text in (WORD, FIXED, "asd", "secret"):
        assert text not in logged, "typed text in the log"
    recover(p)
    fixes(p)


@test
def error_js(p):
    stops(p, f"{STATE}._hook._switchLayout = () => {{ throw new Error('secret') }}; 0",
          FIXED + " asd")


@test
def error_core(p):
    # Without a session every call into the WebAssembly is a trap.
    stops(p, f"""const h = {STATE}._hook, replace = h._replace;
          h._replace = function (job) {{ const r = replace.call(this, job);
          this._core._wasm.qallap_new(9, 9); return r; }}; 0""", WORD + " asd")


@test
def stays_stopped_after_lock(p):
    p.reset()
    p.s.js(f"{STATE}._hook._fail(new Error('secret')); 0")
    lock(p)
    unlock(p)
    equal(p.s.js(f"{STATE}._hook"), None)
    restart(p)
    equal(p.s.js(f"{STATE}._hook"), None)  # still stopped
    recover(p)
    fixes(p)


@test
def missing_function(p):
    p.reset()
    restart(p, "Main.inputMethod.getSurroundingText = undefined")
    try:
        equal(p.s.js(f"{STATE}._hook"), None)
        equal(icon(p)[1], True)
        equal(p.s.js(f"{BUTTON}._status.label.text"), "This version of GNOME is not supported.")
        p.type(WORD)
        equal(p.result(WORD), WORD)
    finally:
        p.s.js("delete Main.inputMethod.getSurroundingText; 0")
    # Not an error to keep: the next start looks again.
    restart(p)
    fixes(p)


def lock(p):
    p.s.js("Main.sessionMode.pushMode('unlock-dialog'); 0")
    p.s.wait(f"!{BUTTON}")


def unlock(p):
    p.s.js("Main.sessionMode.popMode('unlock-dialog'); 0")
    p.s.wait(BUTTON)


@test
def locked(p):
    p.reset()
    p.s.js("global.q.key(42, true); 0")
    lock(p)
    p.s.js("global.q.key(42, false); 0")
    equal(p.s.js("Object.hasOwn(Main.inputMethod, 'notify_key_event')"), False)
    unlock(p)
    fixes(p)
    p.s.js(f"{BUTTON}._switch.toggle(); 0")
    lock(p)
    unlock(p)
    equal(icon(p)[1], True)  # still paused
    p.s.js(f"{BUTTON}._switch.toggle(); 0")
    fixes(p)


@test
def ten_times(p):
    for _ in range(10):
        restart(p)
    equal(p.s.js("Object.keys(Main.panel.statusArea).filter(k => /qallap/i.test(k)).length"), 1)
    fixes(p)
    equal(p.s.js(f"{STATE}._hook.stats.confirmed"), 1)


def main():
    program = PROGRAMS[sys.argv[2]](Shell(sys.argv[1]))
    failed = 0
    for name in sys.argv[3:] or TESTS:
        start = time.monotonic()
        try:
            TESTS[name](program)
            print(f"PASS {name} ({time.monotonic() - start:.1f} s)", flush=True)
        except Exception as error:
            failed += 1
            where = [f.lineno for f in traceback.extract_tb(error.__traceback__)
                     if f.name == name][-1]
            print(f"FAIL {name}: {type(error).__name__} line {where}: {error}", flush=True)
    sys.exit(failed > 0)


if __name__ == "__main__":
    main()
