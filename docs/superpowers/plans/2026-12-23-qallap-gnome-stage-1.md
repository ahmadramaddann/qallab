# Qallap for GNOME, Stage 1 Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** On Ubuntu 26.04 with GNOME 50 on Wayland, two taps of Shift fix the last word, two more undo it, and Qallap can be paused from the top bar.

**Architecture:** `crates/wasm` wraps `core`'s `Session` in a few functions that take and return numbers. `linux/extension` overrides GNOME's input method, gives each key to those functions and carries out the jobs they return. Tests drive a hidden GNOME session.

**Tech Stack:** Rust stable (`wasm32-unknown-unknown`), GNOME Shell 50 extension (GJS), Python 3 for tests and table generation.

**Spec:** `docs/superpowers/specs/2026-12-23-qallap-gnome-design.md`

## Global Constraints

- No root, no service, no access to the keyboard device, no network, no other program started.
- `core` keeps no dependencies and no unsafe code. `crates/wasm` depends on `qallap-core` only; no binding library.
- Every decision is in Rust; the JavaScript holds GNOME calls only.
- Typed text never reaches a log, an error message or a file.
- Any error removes the hook, sends on held keys and shows the paused icon. No automatic retry.
- Keys are held at most 500 ms.
- Built-in layouts: `us`, `gb`, `ara`. With any other pair Qallap stays off and says so.
- `metadata.json`: uuid `qallap@ahmadramaddann.github.io`, `"shell-version": ["50"]`, no `session-modes` (so it is off on the lock and login screens).
- Never run on the author's desktop: hidden session only. Never stop `gswitch` or the author's `gnome-shell`.
- Out of this stage: shortcuts, selection, paste history, settings file, lists of program names, window.

**Checks ("all checks") before every commit:**

```bash
cargo fmt --all --check
cargo test --locked
cargo clippy --locked --all-targets -- -D warnings
cargo clippy --locked --target x86_64-pc-windows-gnu --all-targets -- -D warnings
```

Commits: `type(scope): summary`, ending with the session's attribution lines.

## Review Focus

1. Keys typed during a fix arrive after GNOME has switched layout, so ` asd` becomes ` شسي`. GNOME switches asynchronously; the prototype never switched. (Task 3)
2. The لا key pressed during a fix gives two characters, not the single character U+FEFB, or the next fix erases too much. (Tasks 1, 3)
3. Super+Space or Alt+Tab, whose release GNOME may keep: the next word can still be fixed. (Task 3)
4. A click elsewhere, or a changed selection, before the double Shift: nothing is erased. (Task 3)
5. A long document, where the program reports only part of its text: the fix still works. (Task 3)

## Files

```
crates/wasm/Cargo.toml         cdylib + rlib, named qallap-wasm
crates/wasm/src/lib.rs         the exported functions
crates/wasm/src/door.rs        Door: Session + output buffer, tested natively
crates/wasm/src/keymap.rs      Linux key code <-> scan code
crates/wasm/src/tables.rs      generated, committed
linux/gen_tables.py            writes tables.rs from libxkbcommon
linux/build.sh                 builds wasm, writes dist/qallap@….zip
linux/check-modules.sh         the no-network check
linux/extension/metadata.json
linux/extension/extension.js   enable, disable, icon, menu
linux/extension/hook.js        input method override, held keys, jobs
linux/extension/core.js        loads the wasm, decodes jobs
linux/tests/                   session.sh, shell.py, helpers.js, programs/, run.py
```

---

### Task 1: The door to `core`

**Files:**
- Create: `crates/wasm/*`, `linux/gen_tables.py`
- Modify: `Cargo.toml` (members), `crates/core/src/engine.rs`, `crates/core/tests/engine.rs`, `crates/win/src/send.rs` (test helper only)

**Interfaces:**
- Produces, in `core`: `Replacement` gains `pub was: String`, the text expected before the cursor, empty when unknown. Only `fix_word`'s conversion fills it, with `self.word.typed()` taken before the word is replaced. `Debug` still leaves it out.
- Produces, exported as `extern "C"` with `#[unsafe(no_mangle)]`; state in a `thread_local!`; times are `f64` milliseconds, everything else `u32`:

| Function | Returns |
|---|---|
| `qallap_new(a, b)` | 1, or 0 if either is not a known layout or they are equal |
| `qallap_key(code, down, caps, ms, origin, layout)` | 0 pass, 1 hold, 2 commit the text in the buffer instead |
| `qallap_field(kind)` | 0 normal, 1 password, 2 terminal; returns nothing |
| `qallap_interrupt(ms)`, `qallap_tick(ms)`, `qallap_done(ticket, ms)`, `qallap_abandon(ticket, ms)`, `qallap_release_all()` | nothing |
| `qallap_toggle_pause(ms)` | 1 if now paused |
| `qallap_live()`, `qallap_busy()` | ticket; 0 or 1 |
| `qallap_out()`, `qallap_out_len()` | address and byte length of the output buffer |

Layout numbers, also the `LayoutId`s: 1 `us`, 2 `gb`, 3 `ara`, 0 anything else. `code` is the Linux key code. `origin`: 0 keyboard, 1 replay.

Every call first empties the buffer. It then holds at most one job, as little-endian `u32` words followed by UTF-8 bytes:

| Job | Words, then bytes |
|---|---|
| Replace | `1, ticket, erase, layout (0 = keep), was_len, text_len`; `was`, `text` |
| Replay | `2, ticket, count`, then `count` words `code \| down << 16` |
| Paused | `3, ticket, paused` |
| Commit | `4, ticket, text_len`; `text` |

- `Options::default()` with `clips_max: 0`. `Lookup` and `ReadSelection` jobs are answered inside the door at once, with an empty list and empty text; JavaScript never sees them.
- Commit is returned for a replayed press that passes, outside password fields, when the layout's table gives that key more than one character.

- [ ] **Step 1: Prepare.** `rustup target add wasm32-unknown-unknown`

- [ ] **Step 2: Generate the tables.** `linux/gen_tables.py` starts from `spikes/linux/xkb_tables.py`. For each layout, each code in `TYPING_SCANS` and each of the four Shift/Caps states, it uses `xkb_state_update_mask` and `xkb_state_key_get_utf8`, and writes `pub fn table(layout: u32) -> Option<KeyTable>` to `tables.rs`. Control characters are left out. U+FEFB, U+FEF7, U+FEF9 and U+FEF5 become `لا`, `لأ`, `لإ`, `لآ` (NFKC). Keysyms `0xfe50`–`0xfe93` use `set_dead`. AltGr is not generated: words typed with it are not remembered. `--check` exits 1 if the committed file differs.

- [ ] **Step 3: Failing tests.** In `core/tests/engine.rs`, typing `lvpfh` then double Shift gives a `Replacement` with `was == "lvpfh"`, and its undo has `was == "مرحبا"`. In `keymap.rs`:

```rust
#[test]
fn typing_keys_are_unchanged_and_the_rest_are_mapped() {
    for &scan in TYPING_SCANS {
        assert_eq!(to_scan(u32::from(scan)), (scan, false));
    }
    assert_eq!(to_scan(97), (0x1D, true)); // right Ctrl
    assert_eq!(to_scan(100), (0x38, true)); // right Alt
    assert_eq!(to_scan(125), (0x5B, true)); // Super
    assert_eq!(to_scan(105), (0x4B, true)); // Left
    assert_eq!(to_scan(69), (0x45, true)); // Num Lock
    assert_eq!(to_scan(119), (0x45, false)); // Pause
}

#[test]
fn every_code_comes_back_as_itself() {
    for code in 1..=255 {
        let (scan, extended) = to_scan(code);
        assert_eq!(to_code(scan, extended), code);
    }
}
```

In `door.rs`, with a helper that taps codes 10 ms apart and decodes the buffer:

```rust
#[test] fn tables_match_ubuntu()
// ara: 0x30 → "لا", Shift+0x14 → "لإ", 0x23 → "ا"; us: 0x2B → "\\"; gb: Shift+0x04 → "£"
#[test] fn double_shift_asks_for_the_word()
// new(1, 3), layout 1, taps 38 47 25 33 35 42 42 → Replace { erase: 5, layout: 3, was: "lvpfh", text: "مرحبا" }
#[test] fn keys_during_a_job_are_held_then_replayed_in_order()
// 57 and 30 → verdict 1 each; done(ticket) → Replay [57 down, 57 up, 30 down, 30 up]
#[test] fn a_replayed_lam_alef_is_committed()
// origin 1, layout 3, code 48 down → verdict 2, Commit "لا"; code 48 up → 0
#[test] fn nothing_is_remembered_in_a_password_field()
// field(1), type, field(0), double Shift → empty buffer
#[test] fn pausing_during_a_job_sends_on_held_keys()
#[test] fn unknown_pairs_are_refused() // new(1, 1) == 0, new(1, 9) == 0
#[test] fn selection_and_lookup_never_leave_the_door()
```

- [ ] **Step 4: Run** `cargo test --locked`. Expected: does not compile, `was` and `Door` missing.
- [ ] **Step 5: Implement** `was`, `keymap.rs`, `door.rs`, `lib.rs`. Codes with no PC scan code map to `(0x100 + code, true)`, which makes `core` forget the word. Existing `Replacement` constructors get `was: String::new()`.
- [ ] **Step 6: Run** all checks, `python3 linux/gen_tables.py --check`, and `cargo build --locked --release -p qallap-wasm --target wasm32-unknown-unknown`. Expected: all pass, and `target/wasm32-unknown-unknown/release/qallap_wasm.wasm` has no imports (`WebAssembly.Module.imports` in `gjs` gives an empty list).
- [ ] **Step 7: Commit** `feat(wasm): core's session behind a few plain functions`

---

### Task 2: `core` running inside GNOME

**Files:**
- Create: `linux/build.sh`, `linux/check-modules.sh`, `linux/extension/{metadata.json,extension.js,core.js}`, `linux/tests/{session.sh,shell.py,helpers.js,run.py}`

**Interfaces:**
- Consumes: the exports of Task 1.
- Produces: `core.js` exports `class Core` with `constructor(path, a, b)` (throws if `qallap_new` returns 0) and `key`, `field`, `interrupt`, `tick`, `done`, `abandon`, `releaseAll`, `togglePause`, `live`, `busy`. `key` returns `{verdict, job}`; the others that can produce a job return it or `null`. Jobs: `{kind: 'replace', ticket, erase, layout, was, text}`, `{kind: 'replay', ticket, keys: [{code, down}]}`, `{kind: 'paused', paused}`, `{kind: 'commit', text}`.
- Produces: `linux/build.sh` writes `dist/qallap@ahmadramaddann.github.io.zip`; `session.sh DIR` installs and enables that zip in the hidden session; `run.py DIR TEST…` prints one line per test and exits 1 on failure.

- [ ] **Step 1: The no-network check.** `check-modules.sh` fails unless every import in `linux/extension/*.js` is a file beside it or one of: `gi://Clutter`, `gi://GLib`, `gi://GObject`, `gi://St`, and under `resource:///org/gnome/shell/`: `extensions/extension.js`, `ui/main.js`, `ui/panelMenu.js`, `ui/popupMenu.js`, `ui/status/keyboard.js`, `misc/keyboardManager.js`. It also fails on the words `imports.`, `import(`, `spawn`, `Gio`, `Soup`, `Subprocess`, `eval`, `Function(`. The wasm is read with `GLib.file_get_contents`, so `Gio` is not needed. Check it by adding `import Gio from 'gi://Gio';` to a copy: exit 1.
- [ ] **Step 2: The hidden session.** Copy the harness from `spikes/linux`, with its own scratch directory and Wayland display name `qallap-test`, so it can run beside the session left from 15 December.
- [ ] **Step 3: Failing test** `core_runs`: through `Main.extensionManager.lookup(uuid)`, the extension's `stateObj` has a `Core` that turns the key sequence of `double_shift_asks_for_the_word` into the same job. Run it. Expected: FAIL, extension not found.
- [ ] **Step 4: Implement** `core.js` and an `extension.js` that only creates the `Core`. `new WebAssembly.Instance(new WebAssembly.Module(bytes), {})` works synchronously in GJS 1.88. Take a new view of `memory.buffer` for every read, since memory can grow.
- [ ] **Step 5: Run** `core_runs`. Expected: PASS. **If `core` cannot run inside GNOME Shell, stop and report.**
- [ ] **Step 6: Commit** `feat(linux): core running inside GNOME Shell`

---

### Task 3: Fixing a word in GTK and Firefox

**Files:**
- Create: `linux/extension/hook.js`, `linux/tests/programs/{fields.py,page.html}`
- Modify: `linux/extension/extension.js`, `linux/tests/run.py`

**Interfaces:**
- Consumes: `Core` and its jobs.
- Produces: `class Hook` with `constructor(core, {onPaused, onLayout, onError})`, `enable()`, `disable()`, `togglePause()`, and `stats` (`{confirmed, blind, refused, abandoned}`, counts only).

**Rules the code must follow** (from the prototype `hook_confirm.js` and GNOME's `inputMethod.js`):

1. Override `vfunc_filter_key_event` on the input method's prototype with `InjectionManager`; wrap `notify_key_event` on the instance. `pending` counts events the original filter accepted and that have not reached `notify_key_event`.
2. Events carrying `IBus.ModifierType.IGNORED_MASK` (`1 << 25`) go straight to the original.
3. Time is `GLib.get_monotonic_time() / 1000`. Before each key, send the field if `_purpose` or `_hints` changed: password when the purpose is 8 or the hints have `PRIVATE` or `HIDDEN_TEXT`; terminal when the purpose is 10; otherwise normal.
4. If Ctrl, Alt or Super are down according to our own record but absent from the event's state, call `releaseAll()` first: GNOME kept the release. If the state has one we do not know of (a remapped key), call `interrupt` after the key.
5. On verdict 1, keep `event.copy()` in a queue and return `true`. A replay takes each key from the front of the queue, dropping entries that do not match (`core` consumed them), gives it to `core` with origin 1, and passes it to the original filter so that it goes through IBus. When all are sent, call `done(ticket)`. Empty the queue whenever `busy()` is 0.
6. A replace job, checking before every step that `live()` is still its ticket:
   - Wait for `pending === 0`. With no `currentFocus`, or with `hasPreedit()`, abandon.
   - If the program reports text: wait up to 150 ms for the text before the cursor to end with `was`, with cursor and anchor equal; else abandon. An empty `was` skips the comparison only.
   - Send `erase` Backspaces from a virtual keyboard. Our own are recognised by counting. If a real Backspace slips in between, the count exchanges the two and the result is the same.
   - Wait for them to leave IBus, then up to 200 ms for the program to report the word gone. Compare the last 200 characters before the cursor, since long texts are reported in part. Not gone in time: abandon. No report at all (`null`): wait 50 ms.
   - `commit(text)`. If the layout changes, call `activate(true)` on the input source and wait for `keymap-changed` from `getKeyboardManager()`, at most 100 ms. Then `done(ticket)`.
7. While `busy()`, call `tick` every 20 ms. When a job is abandoned for time, set `pending` to 0, since a cancelled IBus call never reports back.
8. `interrupt` on: a mouse button or touch (`Clutter.Event.add_filter`), `notify::focus-window`, the input method losing focus, `current-source-changed` not caused by us.
9. The layout pair is `ara` and the first of `us` or `gb` in the user's input sources, re-read on `sources-changed`. Without such a pair the hook is not installed.
10. Every callback runs inside one `guard(fn)`. On an exception it calls `disable()` and `onError`, and logs the error's class and line only, never its message.
11. `disable()` sends on every held key in order, and removes every override, signal, timer and the virtual keyboard.

- [ ] **Step 1: Failing tests** in `run.py`, each for GTK and Firefox:

| Test | Expected |
|---|---|
| `fix`: `lvpfh`, double Shift, 40 times | `مرحبا` 40 of 40; source is `ara` |
| `fix_typing`: the same, with ` asd` typed at once after it, 40 times | `مرحبا شسي` 40 of 40 |
| `fix_lam_alef`: ` b` typed at once after it, 20 times | ends in U+0644 U+0627, never U+FEFB |
| `undo`: two double Shifts | `lvpfh`; source is `us` |
| `after_arabic`: `مرحبا ` already in the field, then the fix | `مرحبا مرحبا` |
| `password` | unchanged, and no fix after moving to the next field |
| `clicked`: click before the first letter, double Shift | unchanged |
| `selected`: Shift+Left twice, double Shift | unchanged |
| `long`: 20,000 characters already in the text area | only the last word changes |
| `super_space`: Super+Space twice, type, double Shift | fixed |
| `alt_tab`: to another window and back, type, double Shift | fixed |
| `other_layouts`: sources `us` and `fr` | hook not installed, keys normal |

- [ ] **Step 2: Run them.** Expected: the fixing tests FAIL with the text unchanged.
- [ ] **Step 3: Implement** `hook.js`; `extension.js` creates it in `enable()` and drops it in `disable()`.
- [ ] **Step 4: Run them.** Expected: all PASS. A single wrong result in 40 is a failure to be understood, not run again.
- [ ] **Step 5: Commit** `feat(linux): fix and undo the last word`

---

### Task 4: The four programs (stop here if one fails)

**Files:**
- Create: `linux/tests/programs/term.py`
- Modify: `linux/tests/run.py`, the spec's "What the tests showed"

- [ ] **Step 1: Chromium.** It is not installed. The author installs it (`sudo snap install chromium`) or says to leave it for later. VS Code is built on Chromium but does not replace this test.
- [ ] **Step 2: Add the programs.** VS Code, LibreOffice Writer and Chromium run with throwaway profiles inside the session's directory. Their text is read with Ctrl+A, Ctrl+C and the hidden session's clipboard. The terminal is VTE running `cat`, read from its file.
- [ ] **Step 3: Run** `fix`, `fix_typing` and `undo` in each, 40 times each, with `stats`. Record, for each program, whether it reports its text and how often the result was right, unchanged, or damaged.
- [ ] **Step 4: Decide.**
  - All right: go on.
  - Unchanged now and then, never damaged: report the figures and let the author choose.
  - Any damaged text: **stop and report**, with the cause as far as it is known. Do not lengthen waits until it passes.
- [ ] **Step 5: Write the figures** in the spec, and commit `docs: results in VS Code, LibreOffice, a terminal and Chromium`

---

### Task 5: Icon, Pause, and safe failure

**Files:**
- Modify: `linux/extension/extension.js`, `linux/tests/run.py`

**Interfaces:**
- Consumes: `Hook` and its three callbacks.

- [ ] **Step 1: Failing tests:**

| Test | Expected |
|---|---|
| `icon` | `Q` with `us`, `ق` with `ara`; the last letter stays with any other source |
| `pause_menu`, `pause_hotkey` (Ctrl+Shift+F12) | icon at opacity 100 of 255, double Shift does nothing; again → works |
| `error_js`: a function of the hook replaced by one that throws, during a fix with ` asd` typed | ` asd` arrives in order, paused icon, later keys normal, log holds none of the typed text |
| `error_core`: a trap from the wasm | the same |
| `missing_function`: `notify_key_event` absent at start | hook not installed, paused icon, reason in the menu |
| `lock`: lock and unlock the hidden session | off while locked, works after, no key stuck |
| `ten_times`: disable and enable ten times | one icon, one override, one fix per gesture |

- [ ] **Step 2: Run them.** Expected: FAIL.
- [ ] **Step 3: Implement.** A `PanelMenu.Button` holding an `St.Label`, a switch, and one line of status when Qallap is off. Copy, with Arabic when `GLib.get_language_names()[0]` starts with `ar`:

| Arabic | English |
|---|---|
| إيقاف مؤقت | Pause |
| يعمل قلّاب مع العربية والإنجليزية (الأمريكية أو البريطانية) فقط. أضفهما من إعدادات لوحة المفاتيح. | Qallap needs Arabic and English (US or UK). Add them in Keyboard settings. |
| توقف قلّاب بسبب خطأ. أوقف الإضافة ثم شغّلها لإعادته. | Qallap stopped after an error. Turn the extension off and on to restart it. |
| هذا الإصدار من GNOME غير مدعوم. | This version of GNOME is not supported. |

- [ ] **Step 4: Run** every test of Tasks 2, 3 and 5. Expected: PASS.
- [ ] **Step 5: Commit** `feat(linux): top-bar icon, pause, and stopping safely on any error`

---

### Task 6: A zip the author can try

**Files:**
- Modify: `.github/workflows/ci.yml`, `deny.toml` (add the wasm target), `README.md`, `CHANGELOG.md`, `docs/ARCHITECTURE.md`, `docs/testing.md`
- Delete: `spikes/linux` (untracked), once every test that came from it passes

- [ ] **Step 1: CI.** In the `core` job: add the wasm target, run `linux/build.sh` and `linux/check-modules.sh`, and upload the zip. `gen_tables.py --check` stays on the author's machine, since the keyboard data differs between Ubuntu versions.
- [ ] **Step 2: Documents.** `README.md`: installing, logging out and in once, pausing `gswitch`, what is not in this stage, programs that do not mark password fields, and that no firewall rule can be made for an extension alone. `docs/testing.md`: a table for the real desktop, with Text Editor, Firefox, VS Code and its terminal, LibreOffice Writer and Calc, Ptyxis, Chromium, a password field, the lock screen, and pausing.
- [ ] **Step 3: Check the zip** in a new hidden session, using only the README's steps.
- [ ] **Step 4: Run** all checks and the whole of `run.py`. Commit `docs: installing and testing Qallap on Ubuntu`.
- [ ] **Step 5: Review** the branch, then hand the zip and the short manual list to the author. Pushing, a pull request and a pre-release each wait for the author's word.
