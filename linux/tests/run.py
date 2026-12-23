#!/usr/bin/python3
"""Tests of the extension in a hidden session.

    run.py DIR PROGRAM [TEST...]    DIR as given to session.sh, PROGRAM from
                                    programs.py; all tests if none is named
"""
import sys
import time
import traceback
from collections import Counter

from programs import ALT, LEFT, PROGRAMS, SHIFT, SPACE, SUPER, TAB, end_of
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
