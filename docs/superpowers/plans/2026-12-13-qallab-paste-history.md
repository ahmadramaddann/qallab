# Qallab paste history Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Ctrl+Alt+V pastes recent copies by cycling; Ctrl+Alt+Shift+V and Ctrl+Alt+Shift+Enter add them after what is pasted; history in memory only.

**Architecture:** `core` gains a history list (`Clips`) and a paste-sequence state inside `Engine` that answers hotkeys with the existing `Action::Replace`. `win` feeds clipboard text to the engine, swallows the hotkeys, types line breaks as Shift+Enter, and adds a tray item.

**Tech Stack:** as v1 (Rust stable, `windows` 0.62.2 in `win` only).

**Spec:** `docs/superpowers/specs/2026-12-13-qallab-paste-history-design.md`, an addition to `docs/superpowers/specs/2026-12-12-qallab-windows-design.md`. Builds on `docs/superpowers/plans/2026-12-12-qallab-v1.md`.

**Where it fits in v1:** Tasks P1 and P2 after v1 Task 7; Tasks P2b and P3 after v1 Task 13; v1 Task 14 Step 6 README adds the paste keys and their limits. P1 and P2 are built. P2b was added on 2026-12-13, after reading the v1 code, which this plan was first written without. Until P3 lands, a build from this branch swallows the paste keys and types nothing.

## Global Constraints

- All v1 Global Constraints apply.
- Copied text lives in memory only: never on disk, in logs, or in `Debug` output (counts only).
- History: text only, 20 items by default, 5,000 characters per item; a repeat copy moves to the top.
- Emptied only on exit or by the tray item "Clear paste history" / «مسح سجل اللصق»; it survives pause, lock and sleep.
- On by default; `paste-history-size = 0` turns the feature off.
- Default keys: Ctrl+Alt+V cycle, Ctrl+Alt+Shift+V add, Ctrl+Alt+Shift+Enter add on a new line; all changeable.
- A line break is typed as Shift+Enter and counts as one character when erasing; in `Terminal` fields, items containing a line break are skipped.
- The clipboard's contents are never changed by pasting.
- One paste sequence puts at most 10,000 characters on screen; a press that would pass that does nothing.
- One exception to v1's "keys held at most 500 ms": while a pasted item is being typed, keys wait until it is finished, for at most 500 ms + 3 ms per character erased or typed. A click or change of window stops the typing and releases them.

## Review Focus

1. AltGr+V (fake Ctrl `0x21D` + right Alt) types the layout's character and is not the paste key (P2 `altgr_v_is_typing`).
2. With the feature off or paused, Ctrl+Alt+V reaches the program, so Word's Paste Special still works (P2 `off_and_paused_let_key_through`).
3. A new copy during a sequence ends the sequence, so the next press does not erase the wrong text (P2 `copy_ends_sequence`).
4. Text copied with Windows line endings (`\r\n`) erases exactly when cycled (P1 `crlf_becomes_one_char`, P2 `cycles_over_multiline_exactly`).
5. Holding V down (auto-repeat) does not race through the history (P2 `held_v_repeats_do_nothing`).
6. Nothing is typed or erased while the program believes Ctrl, Alt or Shift is down (P2b `a_paste_lifts_the_modifiers_first`).
7. A paste key pressed again while a long item is being typed replaces that item once it is finished; it never appears twice (P2b `a_press_during_a_long_item_replaces_it`).
8. A copy made with a mouse button or menu, before the focus is classified, is recorded; one that turns out to be from a password field or ignored program is not (P2b `a_copy_waits_for_the_field`).

---

### Task P1: History list

**Files:** Create `crates/core/src/clips.rs`; Test `crates/core/tests/clips.rs`.

**Interfaces (Produces):**
```rust
pub struct Clips;   // Debug prints only the item count
impl Clips {
    pub const MAX_CHARS: usize = 5_000;
    pub const MAX_ITEMS: usize = 100;          // cap for the setting
    pub fn new(max: usize) -> Self;            // max clamped to MAX_ITEMS; 0 = off
    pub fn add(&mut self, text: &str) -> bool; // false when ignored
    pub fn get(&self, i: usize) -> Option<&str>; // 0 = newest
    pub fn len(&self) -> usize;
    pub fn clear(&mut self);
    pub fn set_max(&mut self, max: usize);     // drops oldest items beyond it
}
```
`add` turns `\r\n` and lone `\r` into `\n`, then ignores empty text, text over `MAX_CHARS` Unicode scalar values, and everything when max is 0. An equal item moves to the front.

- [ ] **Step 1: Failing tests:** `newest_first` (add a, b → `get(0) == "b"`); `repeat_moves_to_top` (a, b, a → len 2, `get(0) == "a"`); `drops_oldest_past_max` (`new(20)`, 21 adds → len 20, oldest gone); `too_long_is_ignored` (5,001 chars → `false`; 5,000 → `true`); `empty_is_ignored`; `zero_means_off`; `crlf_becomes_one_char` (`"a\r\nb"` → `"a\nb"`); `arabic_counts_scalars` (`"لا"` repeated 2,500 times is accepted); `debug_hides_text` (`format!("{:?}")` contains no item text); `set_max_trims`.
- [ ] **Step 2:** `cargo test -p qallab-core --test clips` — FAIL.
- [ ] **Step 3: Implement** `clips.rs`; export from `lib.rs`.
- [ ] **Step 4:** Same command — PASS. Commit: `feat(core): paste history list`.

### Task P2: Paste sequence in the engine, settings, longer gate

**Files:** Modify `crates/core/src/{engine,settings,gate}.rs`, `crates/core/tests/common/mod.rs`; Test `crates/core/tests/paste.rs`, add cases to `tests/settings.rs`, `tests/gate.rs`.

**Interfaces (Consumes `Clips`, v1 `Engine`, `Hotkey`, `Options`, `Replacement`, `Gate`; Produces):**
```rust
// engine.rs
pub struct PasteKeys { pub cycle: Hotkey, pub add: Hotkey, pub add_line: Hotkey }
// Options gains: pub paste: PasteKeys, pub clips_max: usize
//   defaults: cycle Ctrl+Alt+0x2F, add Ctrl+Alt+Shift+0x2F, add_line Ctrl+Alt+Shift+0x1C, clips_max 20
impl Engine {
    pub fn copied(&mut self, text: &str);   // records unless paused or field is not Normal/Terminal; ends any sequence
    pub fn clear_clips(&mut self);
    pub fn consumed(&self) -> bool;         // last key event was a paste-key press or its release: hook must swallow it
}
// gate.rs
impl Gate { pub fn close_for(&mut self, now_ms: u64, limit_ms: u64); } // close(now) == close_for(now, LIMIT_MS)
```
Sequence rules (all answers are `Action::Replace(Replacement { erase, text, layout: None })`):
- A sequence starts at the first paste key and holds a position `i` (next item to use, starting at 0), the length in characters of the last piece typed, and the total typed.
- **Cycle:** erase the last piece (0 at the start), type `get(i)`. **Add:** type `get(i)`. **Add line:** type `"\n"` + `get(i)` (a later Cycle erases the item only, so the line break stays; Esc erases it too). Each advances `i`.
- Past the oldest item, or with an empty history: no action, still consumed.
- In `Terminal`, items containing `\n` are skipped (`i` moves past them); add-line does nothing there.
- **Esc** while the sequence is active and Ctrl and Alt are held: erase the total, consumed, sequence ends.
- The sequence ends on release of Ctrl or Alt, any other key (pressing or releasing Shift does not end it), `reset`, `focus`, pause, or `copied`.
- Paste keys need a real Ctrl (`0x1D` or `0x11D`); the AltGr fake Ctrl `0x21D` never matches. Modifiers must match exactly (Shift held does not match cycle).
- A press of the paste key while that key is already down (auto-repeat) does nothing and is consumed.
- Off (`clips_max == 0`), paused, or field `Password`/`Ignored`/`Pending`: no action and not consumed.
- Any paste key also forgets the current word (it is a Ctrl/Alt combination).

Settings keys: `paste-cycle`, `paste-add`, `paste-add-line` (hotkey syntax extended to `alt`, letters `a`–`z`, digits, `enter`, `f1`–`f12`), `paste-history-size` (0–100).

Harness additions in `tests/common/mod.rs`: `Desk::copy(&str)` (calls `engine.copied`), `hold(&[u16])`, `tap(u16)`, `release(&[u16])`, and `Desk::swallowed: Vec<u16>` (codes for which `consumed()` was true). Constants `CTRL = 0x1D`, `ALT = 0x38`, `SHIFT = 0x2A`, `V = 0x2F`, `ENTER = 0x1C`, `ESC = 0x01`.

- [ ] **Step 1: Failing tests** in `tests/paste.rs`:
```rust
#[test] fn cycles_back_and_stops() {
    let mut d = Desk::new();
    d.copy("A"); d.copy("B"); d.copy("C");
    d.type_keys("x ");
    d.hold(&[CTRL, ALT]); d.tap(V);
    assert_eq!(d.text, "x C");
    d.tap(V); assert_eq!(d.text, "x B");
    d.tap(V); assert_eq!(d.text, "x A");
    d.tap(V); assert_eq!(d.text, "x A");          // past the oldest
    d.release(&[CTRL, ALT]);
    d.hold(&[CTRL, ALT]); d.tap(V);
    assert_eq!(d.text, "x AC");                    // new sequence starts at newest
}
#[test] fn add_and_add_line() {
    let mut d = Desk::new();
    d.copy("A"); d.copy("B"); d.copy("C");
    d.hold(&[CTRL, ALT, SHIFT]); d.tap(V); d.tap(V);
    assert_eq!(d.text, "CB");
    d.tap(ENTER);
    assert_eq!(d.text, "CB\nA");
}
#[test] fn esc_removes_the_whole_sequence() {
    let mut d = Desk::new();
    d.copy("A"); d.copy("مرحبا"); d.type_keys("x");
    d.hold(&[CTRL, ALT, SHIFT]); d.tap(V); d.tap(V); d.tap(ESC);
    assert_eq!(d.text, "x");
}
```
Plus: `cycles_over_multiline_exactly` (copy `"a\r\nb"`, then `"c"`; type `x`; cycle → `"xc"`, cycle → `"xa\nb"`, Esc → `"x"`); `mixed_cycle_after_add` (copies A, B, C; hold Ctrl+Alt+Shift, V, V → `"CB"`; release Shift only, V → `"CA"`); `altgr_v_is_typing` (`hold(&[0x21D, 0x138]); tap(V)` → no `Replace`, `swallowed` empty); `off_and_paused_let_key_through` (`clips_max = 0`, and paused: `swallowed` empty, text unchanged); `password_field_does_nothing`; `copy_in_password_field_is_not_recorded`; `terminal_skips_multiline` (copies `"ls"`, `"a\nb"`, `"pwd"`; field `Terminal`; cycle, cycle → `"ls"`); `copy_ends_sequence` (cycle to `B`, `copy("D")`, tap V → no erase of `B`; text ends `"BD"`); `held_v_repeats_do_nothing` (two V presses without release → one item); `release_alt_ends_sequence`; `empty_history_is_consumed_and_silent`; `paste_key_forgets_word` (type `lvpfh`, paste, double Shift → no conversion); `debug_hides_history`.
In `tests/settings.rs`: `paste_keys_and_size_parse` (`paste-cycle = ctrl+alt+b`, `paste-history-size = 0`); `size_over_100_is_bad_line`. In `tests/gate.rs`: `close_for_holds_longer` (`close_for(0, 3_000)`: `Hold` at 2,999, `Pass` at 3,001).
- [ ] **Step 2:** `cargo test -p qallab-core` — the new tests FAIL.
- [ ] **Step 3: Implement** the rules above in `engine.rs`, `settings.rs`, `gate.rs`; `Desk` routes `consumed()` into `swallowed`.
- [ ] **Step 4:** `cargo test -p qallab-core && cargo clippy --all-targets -- -D warnings` — PASS. Commit: `feat(core): paste history keys`.

### Task P2b: What Windows needs from core

Three gaps between this plan and the v1 code. Each is a decision, so it lives in `core` and is tested on Linux.

**Files:** Modify `crates/core/src/{engine,session,gate}.rs`, `crates/core/tests/common/mod.rs`; Test `tests/session.rs`, `tests/gate.rs`, `tests/paste.rs`.

#### 1. Keys still held while Qallab types

The word fix starts after Shift is let go. A paste starts while Ctrl and Alt are down, so Backspace and the text would reach the program as shortcuts (delete a whole word, undo, open a menu). The held modifiers are lifted first, and **not** pressed again afterwards: the paste keys are swallowed, so the program does not need them. They are pressed again only if some other key is about to reach the program. This avoids guessing, after typing, whether the user has let go in the meantime.

**Interfaces (Produces):**
```rust
// engine.rs: the paste keys and Esc answer with this instead of Action::Replace
Action::Paste(Replacement)
// gate.rs
/// Ctrl, Alt and Shift keys held on the keyboard: those the program believes
/// are down, and those lifted before (a cancelled job may not have released
/// them). They now count as up for the program and are remembered as lifted.
pub fn lift(&mut self) -> Vec<KeyInput>;          // releases, Alt first
/// The lifted keys that are still held, as presses, and forgets them.
pub fn restore_lifted(&mut self) -> Vec<KeyInput>;
pub fn has_lifted(&self) -> bool;
// session.rs
Work::Paste { replacement: Replacement, lift: Vec<KeyInput> }
```
Rules:
- A physical release of a lifted key removes it from the lifted keys and passes.
- Before a press that is not a modifier and not consumed reaches the program (typed or replayed), hold it and answer `Work::Replay` with the restored modifiers followed by that key. The gate is closed for that job, so replayed keys behind it stay behind it.
- `release_all` forgets the lifted keys. `interrupt` does not: they are still up for the program.

#### 2. Long items

Today a job with keys waiting is given up after `GIVE_UP_MS` (350 ms), and `close_for` does not lengthen a wait already running. So a second Ctrl+Alt+V pressed during a long item would abandon it, reset the sequence and type again after the partial or finished text.

**Interfaces (Produces):**
```rust
// gate.rs
/// Restarts the limit even when keys are already waiting.
pub fn extend_for(&mut self, now_ms: u64, limit_ms: u64);
```
Rules:
- A `Work::Paste` job closes the gate with `extend_for(now, 500 + 3 * (erase + characters))`; its `deadline_ms` follows.
- While a paste job runs, `tick` does not give it up at `GIVE_UP_MS`; it gives up 150 ms before the job's own limit.
- A paste press or Esc held by the gate runs, in order, after the item is finished. Esc then erases the whole sequence.

#### 3. Copies that arrive before the field is known

A click sets the field to `Pending` until the worker has classified it. A copy made by a button or menu item can arrive in between, and `copied` drops it.

**Interfaces (Produces):**
```rust
// engine.rs
pub fn drop_waiting_copy(&mut self);
```
Rules:
- `copied` while `Pending` (and not paused) holds the text, one only, newest wins. It is not yet in the history.
- `focus` with `Normal`, `Terminal` or `Spreadsheet` records it; `Password` or `Ignored` discards it; `Pending` keeps it.
- `drop_waiting_copy` and pause discard it. `reset` alone does not: a closing menu raises focus events between the copy and the answer.
- `Debug` never shows it.

- [ ] **Step 1: Failing tests.** `tests/session.rs`: `a_paste_lifts_the_modifiers_first` (hold Ctrl+Alt, V; the job is `Work::Paste` and `lift` holds both, Alt first; the rig asserts no modifier is down in the program while it types); `cycling_goes_on_with_the_keys_held` (V, V, V replaces each time); `another_key_gets_the_modifiers_back_first` (keep Ctrl after a paste, press `0x2E`: the program receives Ctrl down, then C); `keys_behind_it_stay_in_order`; `letting_go_of_a_lifted_key_leaves_nothing_down`; `a_long_item_is_not_given_up_early` (advance 3,000 ms before running the job: it still types); `a_press_during_a_long_item_replaces_it`; `a_click_during_a_long_item_releases_the_keys`. `tests/gate.rs`: `lift_returns_alt_first`, `extend_for_restarts_the_wait_with_keys_held`. `tests/paste.rs`: `a_copy_waits_for_the_field` (`Pending`, copy, `Normal` → pasted; `Pending`, copy, `Password` → not), `a_dropped_waiting_copy_is_not_recorded`, and `debug_hides_history` also covers a waiting copy. `Desk::apply` treats `Action::Paste` like `Action::Replace`; the rig abandons a paste job run after its deadline, as the typist does.
- [ ] **Step 2:** `cargo test -p qallab-core` — the new tests FAIL.
- [ ] **Step 3: Implement** the rules above.
- [ ] **Step 4:** `cargo test -p qallab-core && cargo clippy --all-targets -- -D warnings` — PASS. Commit: `feat(core): paste under held keys, long items, late copies`.

### Task P3: Paste history on Windows

**Files:** Modify `crates/win/src/{clipboard,hook,worker,send,tray,strings,paths}.rs`; Modify `docs/testing.md`, `README.md`, `CHANGELOG.md`.

**Interfaces (Consumes P2 and P2b; Produces):**
```rust
// send.rs
pub fn plan_paste(lift: &[KeyInput], replacement: &Replacement) -> Vec<Out>;
// clipboard.rs
pub fn listen(window: isize);                  // AddClipboardFormatListener on the tray's message window
pub fn read_copied() -> Option<String>;       // on WM_CLIPBOARDUPDATE
```
- `read_copied` returns `None` when any of these formats is present: `ExcludeClipboardContentFromMonitorProcessing`, `Clipboard Viewer Ignore`, `CanIncludeInClipboardHistory` holding 0; when there is no `CF_UNICODETEXT`; when the data is over 5,000 characters (check size before copying the text); or while Qallab's own snapshot/restore from v1 Task 12 is in progress (an atomic flag set by `snapshot` and cleared after `restore`).
- The text goes to the hook thread (thread message carrying a boxed `String`), which calls `engine.copied`.
- Hook: swallowing consumed keys already works (`Session::key` returns `Hold`). Add: call `drop_waiting_copy` on a mouse button press and on `EVENT_SYSTEM_FOREGROUND`. While keys are lifted, `GetAsyncKeyState` reports them as up, so the foreground handler must not call `release_all` then. An administrator window, though, hides releases from the hook: when the new foreground window is elevated, forget the lifted keys (add `Session::forget_lifted`), or the next key would press Ctrl and Alt again and leave them stuck.
- Typist, `Work::Paste`: if `lift` is not empty, first send the unassigned key `0xE8` down and up, so that letting go of Alt or Alt+Shift opens no menu and switches no layout, then the releases in `lift`. Then type in pieces of at most 100 characters. Before each piece, stop if `live` has moved on, the window has changed or the deadline has passed, and report `Abandon` (the sequence ends).
- A swallowed paste key with nothing to type also needs `0xE8` once, for the same reason.
- `\n` is already sent as Shift+Enter by `send::plan_replace`, and every other character as `KEYEVENTF_UNICODE`; `plan_paste` reuses it.
- `paths.rs`: the settings example lists `paste-cycle`, `paste-add`, `paste-add-line` and `paste-history-size`.
- Tray: item «مسح سجل اللصق» / "Clear paste history" posts `clear_clips` to the hook thread; hidden when `paste-history-size = 0`.

- [ ] **Step 1: Failing tests:** `plan_paste` puts `0xE8`, then the releases, then the text, and presses nothing back; in `strings.rs`, the existing "every menu item has Arabic and English text" test covers the new item; add a Windows test that `read_copied` returns `None` after setting `CF_UNICODETEXT` together with a registered `ExcludeClipboardContentFromMonitorProcessing` format, and `Some` without it.
- [ ] **Step 2:** `cargo check --target x86_64-pc-windows-gnu` and CI — the new test FAILS on Windows.
- [ ] **Step 3: Implement** the above.
- [ ] **Step 4:** CI passes.
- [ ] **Step 5: Author's manual test** on Windows 10 and 11, recorded in `docs/testing.md`: copy three lines, then cycle, add and add-line in Notepad, Word (with `paste-cycle` remapped; then confirm Ctrl+Alt+V Paste Special works with `paste-history-size = 0`), Excel cell, Edge and Chrome forms; a two-line item in WhatsApp does not send; a two-line item in Windows Terminal is skipped; a copy from a password manager (e.g. KeePassXC, Bitwarden) never appears; lock and unlock, history still there; Win+V shows nothing new from Qallab; the clipboard holds the same item before and after a paste. Also: cycling with Ctrl+Alt held deletes no extra words, undoes nothing and opens no menu; after a paste, keep Ctrl held and press C: it copies; with Alt+Shift as the layout hotkey, add mode does not switch layout; a 5,000-character item with V pressed again is replaced once; a click while it is typing stops it; a copy made from a right-click menu, a toolbar button and a web page "copy" button appears; Arabic with tashkeel cycles without erasing too much or too little.
- [ ] **Step 6:** Commit: `feat(win): paste history`.
