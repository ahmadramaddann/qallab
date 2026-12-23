# Qallap 0.2.0 Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Rename Qallab to Qallap, show the current language on the tray icon, and add a bilingual window for shortcuts and help.

**Architecture:** File editing and name rules live in `crates/core` and are tested on Linux. `crates/win` adds `window.rs` (native Win32 controls on the tray thread, sharing its message loop) and a current-layout timer. Nothing new runs in the keyboard hook.

**Tech Stack:** Rust stable, `windows` 0.62.2, Inno Setup 6.

**Spec:** `docs/superpowers/specs/2026-12-23-qallap-window-design.md`

## Global Constraints

- No networking crate or Windows networking feature. No new crate at all.
- Typed text, including the try box, is never written to disk or logs.
- The window never loses or rewrites anything the user put in `shortcuts.txt`.
- Name: Qallap. Arabic name: قلّاب. Version `0.2.0`. Installer application id unchanged.
- Minimum Windows 10 version 1607.
- Every user-visible string exists in Arabic and English, in `crates/win/src/strings.rs`.
- Historical documents under `docs/superpowers/` keep the old name.
- Code that needs no Windows call is outside `#[cfg(windows)]` and has tests that run on Linux.

**Checks ("all checks") before every commit:**

```bash
cargo fmt --all --check
cargo test --locked
cargo clippy --locked --all-targets -- -D warnings
cargo clippy --locked --target x86_64-pc-windows-gnu --all-targets -- -D warnings
```

Commits: `type(scope): summary`, ending with the session's attribution lines.

## Review Focus

1. `shortcuts.txt` unreadable (not text, over 1 MiB): the window says so and disables editing; it never saves over it. (Task 4)
2. The file is changed in Notepad while the window is open: saving does not overwrite that change. (Task 4)
3. Two names typed with the same keys (`d` and `ي`, `D` and `d`): the second is refused. (Task 3)
4. A file with CRLF endings, a BOM, comments and unknown lines: after one edit every other line is unchanged. (Task 3)
5. A name with a space, or a text over 1000 characters: refused, since it could never expand. (Task 3)

---

### Task 1: The rename

**Files:**
- Modify: `Cargo.toml`, both crate `Cargo.toml` files, `Cargo.lock`, every `use qallab_core`, `crates/win/src/{main,tray,paths,strings}.rs`, `crates/win/qallab.manifest` → `qallap.manifest`, `crates/win/build.rs`
- Modify: `installer/qallab.iss` → `installer/qallap.iss`, `scripts/*.ps1`, `.github/workflows/*.yml`, `.github/ISSUE_TEMPLATE/bug.yml`, `README.md`, `CONTRIBUTING.md`, `SECURITY.md`, `LICENSE`, `CHANGELOG.md`, `deny.toml`, `docs/ARCHITECTURE.md`, `docs/testing.md`, `suggestions/common.txt`
- Test: `crates/win/src/paths.rs`

**Interfaces:**
- Produces: crates `qallap-core` and `qallap`; `paths::data_dir()` returns `%APPDATA%\qallap`; `paths::migrate_data(old: &Path, new: &Path) -> io::Result<()>`

- [ ] **Step 1: Failing tests** in `paths.rs`:

```rust
#[test]
fn old_files_are_copied_once_and_left_in_place() {
    let folder = Folder::new("migrate");
    let (old, new) = (folder.0.join("qallab"), folder.0.join("qallap"));
    fs::create_dir_all(&old).unwrap();
    fs::write(old.join(SHORTCUTS_FILE), "mine = kept").unwrap();
    migrate_data(&old, &new).unwrap();
    assert_eq!(fs::read_to_string(new.join(SHORTCUTS_FILE)).unwrap(), "mine = kept");
    assert!(old.join(SHORTCUTS_FILE).exists());
    fs::write(old.join(SHORTCUTS_FILE), "later = no").unwrap();
    migrate_data(&old, &new).unwrap();
    assert_eq!(fs::read_to_string(new.join(SHORTCUTS_FILE)).unwrap(), "mine = kept");
}

#[test]
fn nothing_to_migrate_creates_nothing() {
    let folder = Folder::new("nothing");
    migrate_data(&folder.0.join("qallab"), &folder.0.join("qallap")).unwrap();
    assert!(!folder.0.join("qallap").exists());
}
```

- [ ] **Step 2:** `cargo test -p qallab paths` — FAIL, `migrate_data` not found.
- [ ] **Step 3:** Implement `migrate_data`: only when `new` is absent and `old` exists; copies the two named files. Rename crates, program, strings, window class, mutex (`Local\Qallap`); version `0.2.0`. The repository URL stays.
- [ ] **Step 4:** In `main`, before anything else: if the mutex `Local\Qallab` exists, show a bilingual "close Qallab first" box and exit; then `migrate_data`. In `tray.rs`, at start: if the `Run` value `Qallab` exists, delete it and set `Qallap`.
- [ ] **Step 5:** `git grep -n -i 'qallab' -- . ':!docs/superpowers'` shows only: the migration code and its tests, the installer's upgrade lines, the repository URL, and the changelog's history.
- [ ] **Step 6:** All checks, then commit `feat!: rename Qallab to Qallap`.

### Task 2: A window with a try box (gate)

**Files:**
- Create: `crates/win/src/window.rs`
- Modify: `crates/win/src/{main,tray,strings}.rs`, `crates/win/Cargo.toml` (features `Win32_UI_Controls`, `Win32_UI_HiDpi`), `crates/win/qallap.manifest` (common controls 6 dependency)

**Interfaces:**
- Produces: `window::show(tab: Tab, lang: Lang)` (creates the window or brings it forward); `enum window::Tab { Shortcuts, HowTo }`; `window::handle_message(&MSG) -> bool` for the tray loop (`IsDialogMessageW`); strings `Item::Shortcuts`, `Item::HowTo` replacing `Item::EditShortcuts`

- [ ] **Step 1:** Update the strings tests: `ITEMS` holds `Shortcuts` ("اختصاراتي", "Shortcuts") and `HowTo` ("كيف أستعمله", "How to use"); run, FAIL.
- [ ] **Step 2:** Implement the items. Left click or keyboard select opens the window; right click or the menu key opens the menu.
- [ ] **Step 3:** Window: a multi-line edit box labelled «جرّب هنا / Try here», sizes scaled by the window's DPI (handle `WM_DPICHANGED`), `WS_EX_LAYOUTRTL` in Arabic, `Tab` and `Esc` work, closing destroys it and leaves the program running.
- [ ] **Step 4:** All checks, commit `feat(win): window with a try box`.
- [ ] **Step 5: Gate (manual, on Windows).** With the author's permission, push the branch, download the CI artifact and in the try box: `lvpfh` + double Shift → `مرحبا`; `=d ` with `d = {date}` → today's date; double Shift → restored; no stall. **Do not start Task 5 until this passes.** If it fails, use superpowers:systematic-debugging. Tasks 3 and 4 may proceed meanwhile.

### Task 3: Editing the shortcuts file (core)

**Files:**
- Create: `crates/core/src/shortcuts_doc.rs`, `crates/core/tests/shortcuts_doc.rs`
- Modify: `crates/core/src/{lib,engine,shortcuts}.rs`

**Interfaces:**
- Produces:

```rust
pub struct Entry { pub line: usize, pub names: Vec<String>, pub text: String }
pub enum Refusal { EmptyName, BadName(String), Taken(String), EmptyText, LineBreak, TooLong, NoSuchLine }
impl ShortcutsDoc {
    pub fn parse(src: &str) -> Self;
    pub fn entries(&self) -> Vec<Entry>;
    pub fn add(&mut self, names: &str, text: &str, layouts: Option<&Layouts>) -> Result<(), Refusal>;
    pub fn change(&mut self, line: usize, names: &str, text: &str, layouts: Option<&Layouts>) -> Result<(), Refusal>;
    pub fn remove(&mut self, line: usize) -> Result<(), Refusal>;
    pub fn to_text(&self) -> String;
}
// engine.rs
pub fn names_collide(a: &str, b: &str, layouts: &Layouts) -> bool;
```

`names` is split on `,` and `،` as in the file. `engine::MAX_EXPANSION_CHARS` becomes `pub`.

- [ ] **Step 1: Failing tests** (use `common::layouts()`):

```rust
const FILE: &str = "\u{feff}# mine\r\n\r\nnot a shortcut\r\nسلام = السلام عليكم\r\nd, date = {date}\r\n";

#[test]
fn reading_and_writing_changes_nothing() {
    assert_eq!(ShortcutsDoc::parse(FILE).to_text(), FILE);
}

#[test]
fn an_edit_touches_only_its_line() {
    let mut doc = ShortcutsDoc::parse(FILE);
    let line = doc.entries()[0].line;
    doc.change(line, "سلام", "وعليكم السلام", None).unwrap();
    assert_eq!(doc.to_text(), FILE.replace("السلام عليكم", "وعليكم السلام"));
    doc.remove(line).unwrap();
    assert_eq!(doc.to_text(), FILE.replace("سلام = السلام عليكم\r\n", ""));
}

#[test]
fn a_new_shortcut_goes_at_the_end() {
    let mut doc = ShortcutsDoc::parse("# x");
    doc.add("ج", "جزاك الله خيرًا", None).unwrap();
    assert_eq!(doc.to_text(), "# x\nج = جزاك الله خيرًا\n");
}

#[test]
fn what_could_never_expand_is_refused() {
    let mut doc = ShortcutsDoc::parse(FILE);
    let l = layouts();
    assert_eq!(doc.add(" ", "x", Some(&l)), Err(Refusal::EmptyName));
    assert_eq!(doc.add("a b", "x", Some(&l)), Err(Refusal::BadName("a b".into())));
    assert_eq!(doc.add("a=b", "x", Some(&l)), Err(Refusal::BadName("a=b".into())));
    assert_eq!(doc.add("#a", "x", Some(&l)), Err(Refusal::BadName("#a".into())));
    assert_eq!(doc.add("n", "  ", Some(&l)), Err(Refusal::EmptyText));
    assert_eq!(doc.add("n", "a\nb", Some(&l)), Err(Refusal::LineBreak));
    assert_eq!(doc.add("n", &"a".repeat(1001), Some(&l)), Err(Refusal::TooLong));
    assert_eq!(doc.add("date", "x", None), Err(Refusal::Taken("date".into())));
    assert_eq!(doc.add("ي", "x", Some(&l)), Err(Refusal::Taken("ي".into())));
    assert_eq!(doc.add("D", "x", Some(&l)), Err(Refusal::Taken("D".into())));
    assert_eq!(doc.to_text(), FILE);
}

#[test]
fn a_shortcut_may_keep_its_own_name() {
    let mut doc = ShortcutsDoc::parse(FILE);
    let line = doc.entries()[1].line;
    assert_eq!(doc.change(line, "d, date", "{date}.", Some(&layouts())), Ok(()));
}
```

- [ ] **Step 2:** `cargo test -p qallap-core --test shortcuts_doc` — FAIL, module not found.
- [ ] **Step 3:** Implement. Keep each line with its own ending; make `parse_line` `pub(crate)` and reuse it so both readers agree. `names_collide`: turn `a` into strokes with each table's `stroke_for`, then `spells(&strokes, b, table)` against both tables.
- [ ] **Step 4:** Tests pass; all checks; commit `feat(core): edit the shortcuts file line by line`.

### Task 4: Loading, saving and examples that work

**Files:**
- Modify: `crates/win/src/paths.rs`

**Interfaces:**
- Produces:

```rust
pub enum SaveError { Changed, Unreadable, Io }
pub fn load_shortcuts(path: &Path) -> Option<String>;            // missing: Some(""); unreadable: None
pub fn save_shortcuts(path: &Path, loaded: &str, new: &str) -> Result<(), SaveError>;
```

- [ ] **Step 1: Failing tests:**
  - `a_save_refuses_to_overwrite_a_newer_file`: file holds `b = 2`, `save_shortcuts(p, "a = 1", "a = 3")` is `Err(Changed)` and the file still holds `b = 2`.
  - `an_unreadable_file_is_never_replaced`: file holds bytes `[0xC3, 0x28]`; `load_shortcuts` is `None`; save is `Err(Unreadable)`; bytes unchanged.
  - `a_save_replaces_the_file_whole`: saving over the loaded text gives exactly `new`, and the folder holds no other file afterwards.
  - `a_new_file_has_working_examples`: names from `parse_shortcuts(SHORTCUTS_EXAMPLE)` are `سلام`, `جزاك`, `بسم`, `d`/`date`, `t`/`time`.
  - `the_untouched_old_example_is_replaced`: a file equal to `SHORTCUTS_EXAMPLE_0_1` (also with CRLF) becomes `SHORTCUTS_EXAMPLE` after `ensure_files_in`; the same file with one added line is unchanged.
  - Change `the_examples_change_nothing_until_edited` to check settings only.
- [ ] **Step 2:** `cargo test -p qallap paths` — FAIL.
- [ ] **Step 3:** Implement. `SHORTCUTS_EXAMPLE_0_1` is today's text, byte for byte. Save writes `shortcuts.tmp` beside the file, then renames over it. The new example is the old header without the "Remove the #" line, followed by:

```
سلام = السلام عليكم ورحمة الله وبركاته
جزاك = جزاك الله خيرًا
بسم = بسم الله الرحمن الرحيم
d, date = {date}
t, time = {time}
```

- [ ] **Step 4:** Tests pass; all checks; commit `feat(win): safe saving and working examples`.

### Task 5: The shortcuts tab

**Files:**
- Modify: `crates/win/src/{window,strings,tray}.rs`

**Interfaces:**
- Consumes: `ShortcutsDoc`, `Refusal`, `load_shortcuts`, `save_shortcuts`
- Produces: `strings::refusal(&Refusal, Lang) -> String`; `window::rows(entries: &[Entry], now: LocalTime) -> Vec<(String, String)>`; `window::set_layouts(Option<Layouts>)` called by the tray on reload

- [ ] **Step 1: Failing tests:** `rows` gives `("=d, date", "23/12/2026")` for `d, date = {date}` at 23 December 2026; every `Refusal` has non-empty, different Arabic and English text, and `Taken("x")` contains `x`.
- [ ] **Step 2:** Run, FAIL. Implement both, run, PASS.
- [ ] **Step 3:** Controls: tab control; list view with columns «تكتب / You type», «فيظهر / You get»; a fixed `=` label beside the name box; text box; buttons Insert date, Insert time, Add, Save change, Delete (asks first, default No). Selecting a row fills the boxes. A refusal or save error shows under the boxes and keeps what was typed. `Changed` reloads the list. An unreadable file disables the buttons and says why. The window reloads when the file's modified time changes (the tray's existing timer).
- [ ] **Step 4:** All checks, commit `feat(win): shortcuts in the window`.

### Task 6: How to use, language button, first start

**Files:**
- Modify: `crates/win/src/{window,strings,tray,paths}.rs`

**Interfaces:**
- Produces: `strings::how_to(options: &Options, lang: Lang) -> Vec<String>`; `paths::first_start(dir: &Path) -> bool`; `paths::set_language(text: &str, lang: Lang) -> String`

- [ ] **Step 1: Failing tests:**
  - `how_to` with default options: line 1 contains `lvpfh` and `Shift`; later lines in order contain `=`, `Ctrl`, `Ctrl + Shift + F12`, `Ctrl + Alt + V`. With `trigger = f5` the first line contains `F5` and no `Shift`. With `paste-history-size = 0` no line contains `Ctrl + Alt + V`. Both languages.
  - `first_start` is true once, then false (marker file `welcomed`).
  - `set_language("# c\n# language = auto\n", Lang::Arabic)` adds `language = ar` and keeps both comments; an existing `language = en` line is replaced; `parse_settings` of the result reports no bad line.
- [ ] **Step 2:** Run, FAIL. Implement, run, PASS.
- [ ] **Step 3:** How to use tab (the same try box stays visible on both tabs); language button rebuilds the window mirrored and saves the setting; on `first_start` the tray opens `Tab::HowTo` after adding the icon.
- [ ] **Step 4:** All checks, commit `feat(win): intro and help in both languages`.

### Task 7: The language icon

**Files:**
- Modify: `crates/win/src/{tray,strings,layouts}.rs`

**Interfaces:**
- Produces: `layouts::glyph(layout: Option<LayoutId>, last: char) -> char`

- [ ] **Step 1: Failing test:** `glyph(Some(LayoutId(0x0401_0401)), 'Q') == 'ق'`, `glyph(Some(LayoutId(0x0409_0409)), 'ق') == 'Q'`, `glyph(None, 'ق') == 'ق'`.
- [ ] **Step 2:** Run, FAIL. Implement (Arabic when `layout.0 & 0x3FF == 0x01`), run, PASS.
- [ ] **Step 3:** Draw four icons (two letters, teal and grey) as a filled circle with transparent corners. A 400 ms timer of its own reads `layouts::current()` and calls `NIM_MODIFY` only when the letter changes. A foreground window that is our own menu keeps the last letter.
- [ ] **Step 4:** All checks, commit `feat(win): icon shows the typing language`.

### Task 8: Installer, documents and manual tests

**Files:**
- Modify: `installer/qallap.iss`, `README.md`, `CHANGELOG.md`, `docs/{ARCHITECTURE,testing}.md`, `docs/superpowers/specs/2026-12-12-qallab-windows-design.md` (one line pointing to the new spec)

- [ ] **Step 1:** Installer: same `AppId`; `AppName=Qallap`; `AppMutex=Local\Qallap,Local\Qallab`; `[InstallDelete]` removes `{app}\qallab.exe` and `{autoprograms}\Qallab.lnk`; `[Run]` also deletes the firewall rule `Qallab block`. It leaves the old `Run` value for the program to move.
- [ ] **Step 2:** README: the window and intro in both languages; editing the file by hand becomes the second way. CHANGELOG `[0.2.0]`.
- [ ] **Step 3:** `docs/testing.md`: rows for the window in both languages at 100% and 150%, keyboard only, the try box, the icon in Notepad, Word, Edge and Windows Terminal, and upgrading from 0.1.0 (one program left, shortcuts kept, start with Windows kept, firewall rule replaced).
- [ ] **Step 4:** All checks, commit `docs: Qallap 0.2.0`. Release, tag and renaming the repository wait for the author.
