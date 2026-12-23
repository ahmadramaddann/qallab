#!/usr/bin/python3
"""Tests of the extension in a hidden session.

    run.py DIR [TEST...]    DIR as given to session.sh; all tests if none named
"""
import pathlib
import sys
import traceback

from shell import UUID, Shell

HERE = pathlib.Path(__file__).resolve().parent
TESTS = {}


def test(function):
    TESTS[function.__name__] = function
    return function


def equal(got, expected):
    assert got == expected, f"got {got!r}, expected {expected!r}"


STATE = f"Main.extensionManager.lookup('{UUID}').stateObj"


@test
def core_runs(s):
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


def main():
    shell = Shell(sys.argv[1])
    failed = 0
    for name in sys.argv[2:] or TESTS:
        try:
            TESTS[name](shell)
            print(f"PASS {name}", flush=True)
        except Exception as error:
            failed += 1
            where = traceback.extract_tb(error.__traceback__)[-1].lineno
            print(f"FAIL {name}: {type(error).__name__} line {where}: {error}", flush=True)
    sys.exit(failed > 0)


if __name__ == "__main__":
    main()
