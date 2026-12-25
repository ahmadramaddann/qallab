# Ubuntu Shortcuts (stage 1) Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** `=name` then Space types the shortcut's text on Ubuntu, with the file format and rules of Windows.

**Architecture:** `core` already asks for a lookup; the Rust door passes that job to JavaScript instead of answering it empty. JavaScript hands back the file's text and the local time; Rust parses and decides. Erasing and typing go the same way as a word fix.

**Tech Stack:** Rust (`core`, `wasm`), GJS (GNOME 50), the existing simulated and hidden-session tests.

**Spec:** `docs/superpowers/specs/2026-12-25-qallap-gnome-window-design.md`, stage 1 only. Stages 2 and 3 get their own plans.

## Global Constraints

- File: `~/.config/qallap/shortcuts.txt` (`GLib.get_user_config_dir()`).
- Only a regular file of at most 1 MB (1048576 bytes) is used.
- With no file, the examples Windows starts with apply. The extension writes nothing.
- A file that cannot be read gives no shortcuts, and nothing is erased.
- JavaScript decides nothing. `linux/check-modules.sh` must still pass.
- Nothing typed is logged. Error messages carry no typed or file text.
- Branch `linux-stage-2`, worktree `.claude/worktrees/linux`.
- Commit messages end with the session's two attribution lines.

## Review Focus

- A file copied from Windows (BOM, CRLF): shortcuts work. Test in Task 2.
- The person types on right after the Space: the text comes first, then their keys, in order. Test in Task 3.
- A file that is not UTF-8, is over 1 MB, or is a folder or pipe: nothing is erased, the desktop does not stall. Test in Task 3.
- Undo where the program's report is stale (Firefox): the right amount is erased or nothing. Tests in Tasks 1 and 4.
- `=name` in a password field: nothing happens and the file is not read. Test in Task 3.

---

### Task 1: `core` says what should be on screen, and owns the example file

**Files:**
- Modify: `crates/core/src/engine.rs` (`expand`, the undo replacement, `Restore`)
- Modify: `crates/core/src/shortcuts.rs`, `crates/win/src/paths.rs`
- Test: `crates/core/tests/engine.rs`

**Interfaces:**
- Produces: `qallap_core::shortcuts::EXAMPLE: &str`, the text now in `paths::SHORTCUTS_EXAMPLE` (which becomes a re-export of it). `Replacement::was` is filled for an expansion (the `=name ` as on screen) and for an undo (the text being replaced).

- [ ] **Step 1: Write failing tests** `an_expansion_says_what_it_replaces` and `an_undo_says_what_it_replaces`, using the file's existing helpers. For `=d ` typed on the English layout: `was == "=d "` and `erase == 3`. For the undo that follows: `was` equals the expansion's `text`. Repeat the undo assertion for a word fix.
- [ ] **Step 2:** `cargo test -p qallap-core says_what` → FAIL, `was` is empty.
- [ ] **Step 3:** Fill `was`; `Restore` keeps the replaced text. It is typed text: `Debug` must keep showing none of it. Move the example constant.
- [ ] **Step 4:** `cargo test --workspace` and `cargo clippy --all-targets -- -D warnings` (also `--target x86_64-pc-windows-gnu`) → pass.
- [ ] **Step 5:** Commit `feat(core): say what an expansion and an undo replace`.

### Task 2: The door passes the lookup on

**Files:**
- Modify: `crates/wasm/src/door.rs`, `crates/wasm/src/lib.rs`, `linux/extension/core.js`

**Interfaces:**
- Consumes: `shortcuts::{EXAMPLE, parse_shortcuts, LocalTime}`.
- Produces:
  - Job `6, ticket` (no text).
  - `Door::lookup(&mut self, id: u32, file: Option<&str>, time: LocalTime, ms: f64)`; `None` means there is no file, so `EXAMPLE` applies. A stale `id` does nothing.
  - Export `qallap_lookup(ticket: u32, found: u32, year: u32, month: u32, day: u32, hour: u32, minute: u32, ms: f64)`; with `found != 0` the text is the one written at `qallap_text`.
  - In `core.js`: job `{kind: 'lookup', ticket}` and `lookup(ticket, text, time, ms)`, where `text` is a string or `null` and `time` is `{year, month, day, hour, minute}`; returns the next job.

- [ ] **Step 1: Write failing door tests** (replacing `a_shortcut_lookup_never_leaves_the_door`), with time 2026-12-25 09:05 and `=d ` as codes `[13, 32, 57]`:
  - `a_shortcut_asks_for_the_file`: the job seen is `Seen::Lookup(ticket)`.
  - `no_file_gives_the_examples`: answer `None` → `Replace` with `erase == 3`, `was == "=d "`, `text == "25/12/2026 "`, `layout == 0`.
  - `a_windows_file_is_understood`: answer `"\u{feff}d = يوم\r\n"` → `text == "يوم "`.
  - `an_empty_file_gives_nothing`: answer `Some("")` → no job, `busy()` false.
  - `a_late_lookup_is_ignored`: `interrupt`, then answer → no job.
- [ ] **Step 2:** `cargo test -p qallap-wasm` → FAIL.
- [ ] **Step 3:** Implement. The loop in `answer` goes away; `Work::Lookup` is written by `write`.
- [ ] **Step 4:** `cargo test --workspace`, clippy, and `linux/build.sh` → pass.
- [ ] **Step 5:** Commit `feat(wasm): ask JavaScript for the shortcuts file`.

### Task 3: Reading the file and typing the text

**Files:**
- Create: `linux/extension/shortcuts.js`
- Modify: `linux/extension/hook.js`, `linux/extension/extension.js`
- Test: `linux/tests/sim/run.js`, `linux/tests/sim/world.js`

**Interfaces:**
- Consumes: `core.lookup` and job `'lookup'` from Task 2.
- Produces:
  - `shortcuts.js`: `readFile(path): string | null` (`null` = nothing there; `''` = there but unusable); `lookUp(): {text, time}` using `<config dir>/qallap/shortcuts.txt` and `GLib.DateTime.new_now_local()`. Size is checked with `GLib.MappedFile` before the bytes are copied; decoding is `TextDecoder` with `fatal: true`.
  - `new Hook(core, {onPaused, onError, lookUp})`; `_run` answers a lookup job at once.

- [ ] **Step 1: Add the keys to the simulator:** code 13 (`=`, `+`; same on `ara`) and 32 (`d`, `D`; `ara` `ي`, `]`). `start()` passes a `lookUp` whose `text` each case can set (default `null`) and whose time is 2026-12-25 09:05, and counts its calls.
- [ ] **Step 2: Write failing cases:**
  - `shortcut`: type `[13, 32, 57]` → `'25/12/2026 '`.
  - `shortcut_blind` (field with `reports: false`): same result.
  - `shortcut_slow_report` (`delay: 100`): same result.
  - `shortcut_then_typing`: the three keys then `[30]` with no wait → `'25/12/2026 a'`.
  - `shortcut_arabic_layout`: after `world.language('ara')` → `'25/12/2026 '`.
  - `shortcut_undo`: then `gesture()` → `'=d '`.
  - `shortcut_in_a_password`: `purpose: 8` → `'=d '`, zero calls of `lookUp`.
  - `shortcut_unreadable`: `text: ''` → `'=d '`, and a later key is typed.
  - `shortcut_files` (imports the real `shortcuts.js` with real GLib, on files in the staging folder): missing → `null`; `a = b` → that text; bytes `0xff` → `''`; 1048577 bytes → `''`; a folder → `''`; a pipe made with `mkfifo` → `''`.
- [ ] **Step 3:** `linux/build.sh && gjs -m linux/tests/sim/run.js` → the new cases FAIL, the 17 old ones pass.
- [ ] **Step 4:** Implement. Add `shortcuts.js` to the files `run.js` stages (unmodified for `shortcut_files`).
- [ ] **Step 5:** Run again → all pass; `linux/check-modules.sh` passes.
- [ ] **Step 6:** Commit `feat(linux): =name shortcuts`.

### Task 4: Real programs, and telling people

**Files:**
- Modify: `linux/tests/run.py`, `docs/testing.md`, `README.md`, `CHANGELOG.md`

**Interfaces:**
- Consumes: the built zip. Under `session.sh` the file is `<root>/config/qallap/shortcuts.txt`.

- [ ] **Step 1: Add tests to `run.py`** in the style of `fix` and `undo_trials`: `shortcut` (40 runs of `=d ` → today's date and a space), `shortcut_undo` (40 runs, back to `=d `), `shortcut_own` (writes `me = أنا` to the file, types `=me ` → `أنا `, then removes the file).
- [ ] **Step 2:** `linux/tests/all.sh <scratch>/t gtk,firefox shortcut shortcut_undo shortcut_own`, then `terminal,chromium,code,writer` with the same tests. Expected: all right. Unchanged text on a busy computer may be retried; wrong text is a fault to fix before going on.
- [ ] **Step 3:** Run the full set from `docs/testing.md` (both lines) again, since the undo now checks the text first. Expected: as before.
- [ ] **Step 4:** Document, in Arabic and English where the README is: the path, the format, that a `gswitch` file can be copied in, and first of all "ابدأ الاختصار دائمًا بعلامة =، فدونها لا يظهر شيء." / "Start a shortcut with = every time: without it nothing appears." Add the manual rows (Text Editor, Firefox, Writer, terminal: `=سلام`, `=d`, undo, a copied `gswitch` file) and a CHANGELOG line under Unreleased.
- [ ] **Step 5:** Commit `test(linux): shortcuts in real programs; docs`.
