# Help Tabs, Animations and Sticky Keys Warning Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** "How to use" becomes one tab per feature, each with a small animation, opens after install and update, and warns about the Sticky Keys shortcut.

**Architecture:** What is shown is decided in portable modules of `crates/win` (features, lines, animation frames, the welcome mark, when to warn), tested on Linux. Thin Windows code draws the frames with GDI and reads and writes the Sticky Keys setting.

**Tech Stack:** Rust, the `windows` crate already in use (no new feature flag beyond what GDI and `SystemParametersInfoW` need).

**Spec:** `docs/superpowers/specs/2026-12-24-qallap-help-tabs-design.md`

## Global Constraints

- No new dependency, no picture files, no networking.
- Every text exists in Arabic and English. At most three lines under an animation.
- Keys shown are those in the person's settings.
- The Windows setting changes only when the button is pressed; only `SKF_HOTKEYACTIVE`.
- With Windows' animation effects off, a still picture of before and after.
- Made-up example text only.
- Each task: `cargo test`, `cargo clippy --all-targets -- -D warnings`, the same clippy with `--target x86_64-pc-windows-gnu`, `cargo fmt --all --check`, then commit.

## Review Focus

- Trigger set to double Ctrl or a single key: that key is animated, and no Sticky Keys warning appears (Tasks 2, 4).
- `welcomed` empty (0.2.3 and earlier), from another version, or in a folder that cannot be written: opens once, opens once, never (Task 3).
- Copies turned off while the paste tab is chosen: the first tab is shown instead (Task 1).
- Arabic window (mirrored): key names keep the order "Ctrl + Shift", text is not drawn backwards (Task 5, by hand).
- Window minimized or on the shortcuts page: no timer runs (Task 5, by hand).

---

### Task 1: Features and their lines

**Files:** Create `crates/win/src/help.rs`; modify `main.rs` (mod), `strings.rs` (replace `how_to` with `help_lines`, move its tests).

**Interfaces — produces:**
- `help::Feature { FixWord, Selection, Shortcuts, Paste, Pause }`
- `help::features(options: &Options) -> Vec<Feature>` (that order; `Paste` only if `clips_max > 0`)
- `help::keep(chosen: Feature, options: &Options) -> Feature` (`FixWord` if no longer offered)
- `strings::feature_title(Feature, Lang) -> &'static str`: «إصلاح الكلمة»/"Fix a word", «النص المحدد»/"Selection", «الاختصارات»/"Shortcuts", «اللصق»/"Paste", «الإيقاف»/"Pause"
- `strings::help_lines(Feature, &Options, Lang) -> Vec<String>` (1 to 3)

- [ ] Tests: `features_leave_paste_out_when_copies_are_off`; `a_tab_that_is_gone_falls_back_to_the_first`; `each_feature_has_at_most_three_lines_in_both_languages`; `lines_name_the_keys_in_use` (with `trigger = f5`, `pause-hotkey = ctrl+alt+p`: contains F5 / Ctrl + Alt + P, never "Shift" for FixWord); `lines_keep_the_warnings` (Pause lines mention passwords; FixWord says a click forgets the word).
- [ ] See them fail (`cargo test -p qallap help`), implement, shortening the present `how_to` wording; see them pass; commit.

### Task 2: Animation frames

**Files:** Create `crates/win/src/help/scene.rs`.

**Interfaces — consumes** `Feature`; **produces:**
- `Cap { label: String, down: bool }`
- `Frame { text: String, selected: bool, caps: Vec<Cap>, letter: char, paused: bool }`
- `period_ms(Feature) -> u32`
- `frame(Feature, &Options, Lang, LocalTime, ms: u32) -> Frame` (`ms` taken modulo the period)
- `still(Feature, &Options, Lang, LocalTime) -> (Frame, Frame)`

Timelines (ms; a tap is down 150, up 150):

| Feature | Period | Before | Keys | After |
|---|---|---|---|---|
| FixWord | 4500 | `lvpfh`, Q | trigger twice from 1200 | 1800: `مرحبا`, ق |
| Selection | 5000 | `hgsghl ugd;l`, Q; selected from 800 | selection gesture from 1600 | 2400: `السلام عليكم`, ق, not selected |
| Shortcuts | 4500 | empty; `=` at 500, `=d` at 900 | Space 1400 | 1650: today's date and a space |
| Paste | 5000 | empty; Ctrl and Alt held from 600 | V at 1000 and 2400 | 1150: the address; 2550: the number (made up, per language) |
| Pause | 4500 | `lvpfh`, Q | pause hotkey at 1000 and 2800 | 1300 to 3100: `paused` true |

- [ ] Tests: `the_word_changes_only_after_the_second_tap` (ms 0, 1500, 2000 give `lvpfh`, `lvpfh`, `مرحبا`); `a_single_key_trigger_is_pressed_once` (F5); `double_ctrl_never_shows_shift_for_the_word`; `the_frame_repeats_after_its_period`; `paste_cycles_from_newest_to_older`; `pause_greys_and_returns`; `the_still_pair_is_the_first_and_the_finished_frame`.
- [ ] Fail, implement, pass, commit.

### Task 3: Show after install and after update

**Files:** Modify `crates/win/src/paths.rs`, `tray.rs:582`.

**Interfaces — produces:** `paths::welcome_due(dir: &Path, version: &str) -> bool`, replacing `first_start`: true when `welcomed` is missing or holds something else, and the version could be written there.

- [ ] Tests (replace `the_first_start_happens_once`): new folder → true, then false; an empty `welcomed` → true once; `"0.2.3"` with version `"0.2.4"` → true once; absent folder → false.
- [ ] Fail, implement, call with `env!("CARGO_PKG_VERSION")` and open on `Feature::FixWord`, pass, commit.

### Task 4: Sticky Keys

**Files:** Create `crates/win/src/sticky.rs`.

**Interfaces — produces:**
- `Offer { Nothing, TurnOff, TurnBackOn }`
- `offer(sticky_on: bool, shortcut_on: bool, trigger: Trigger, turned_off_here: bool) -> Offer`
- `#[cfg(windows)] read() -> Option<(bool, bool)>` (`SKF_STICKYKEYSON`, `SKF_HOTKEYACTIVE`)
- `#[cfg(windows)] set_shortcut(on: bool) -> bool` (get, change only that bit, `SPI_SETSTICKYKEYS` with `SPIF_UPDATEINIFILE | SPIF_SENDCHANGE`)

- [ ] Tests: warns only for `DoubleShift` with the shortcut on and Sticky Keys off; nothing for `DoubleCtrl` or a key; nothing when Sticky Keys is on; `TurnBackOn` after turning off here; nothing when it was already off.
- [ ] Fail, implement, pass, commit.

### Task 5: The page

**Files:** Modify `crates/win/src/window/sys.rs`, `window/mod.rs`; create `window/canvas.rs`; `strings.rs` (warning and two button texts).

**Interfaces — consumes** Tasks 1, 2, 4.

Controls, replacing `ID_HOW_TO`: `ID_SUBTABS` (tab control), `ID_CANVAS` (class `QallapCanvas`, not a tab stop, 150 px at 96 dpi), `ID_LINES` (static), `ID_STICKY_NOTE` (static), `ID_STICKY` (button). The try box stays below. Order for Tab: sub-tabs, button, try box.

Texts: «ضغط Shift خمس مرات يفتح نافذة «المفاتيح الثابتة» في ويندوز.» / "Pressing Shift five times opens the Sticky Keys question in Windows."; «أوقف اختصار Shift في Windows» / "Turn off the Shift shortcut in Windows"; «أعد اختصار Shift» / "Turn the Shift shortcut back on".

- `canvas::draw(window, frames)`: double buffered (`CreateCompatibleDC`), coordinates left to right whatever the window's mirroring (`SetLayout(dc, 0)`), text with `DT_RTLREADING` for Arabic text.
- A 40 ms timer only while the help page shows and the window is not minimized; none when `SPI_GETCLIENTAREAANIMATION` is off (draw `still`).
- Sticky state is read when the page is shown and after the button.
- [ ] Portable test in `window/mod.rs`: `the_timer_runs_only_when_it_can_be_seen` for `animates(tab, minimized, effects_on) -> bool`.
- [ ] Implement, pass all checks (the Windows clippy is the compile check), commit, push, confirm CI is green.

### Task 6: Documents

- [ ] `docs/testing.md`: rows for both languages at 100% and 150%, the five tabs, animation effects off, the button (five Shifts before and after), upgrade from 0.2.3 opens once, minimized window.
- [ ] `CHANGELOG.md` under Unreleased; README line about Sticky Keys in both languages.
- [ ] Commit, push.
