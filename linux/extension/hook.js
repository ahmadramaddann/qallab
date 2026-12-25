// Gives each key to core before the program sees it, and carries out what core
// asks for. Nothing is decided here. docs/ARCHITECTURE.md follows one fix.
import Clutter from 'gi://Clutter';
import GLib from 'gi://GLib';
import St from 'gi://St';

import {InjectionManager} from 'resource:///org/gnome/shell/extensions/extension.js';
import * as Main from 'resource:///org/gnome/shell/ui/main.js';
import {getInputSourceManager} from 'resource:///org/gnome/shell/ui/status/keyboard.js';
import {getKeyboardManager} from 'resource:///org/gnome/shell/misc/keyboardManager.js';

import {layoutNumber} from './core.js';

const PASS = 0;
const HOLD = 1;

const KEYBOARD = 0;
const REPLAY = 1;

const BACKSPACE = 14;

// IBus's mark on events it has already seen.
const IGNORED_MASK = 1 << 25;

const {CONTROL_MASK, MOD1_MASK, MOD4_MASK, SHIFT_MASK, SUPER_MASK} = Clutter.ModifierType;
const SHIFTS = [42, 54];
// Key codes of the modifiers, and what an event's state shows for them.
const MODIFIERS = [
    [SHIFTS, SHIFT_MASK],
    [[29, 97], CONTROL_MASK],
    [[56], MOD1_MASK],
    [[125, 126], MOD4_MASK | SUPER_MASK],
];
const RIGHT_ALT = 100;
const CAPS_LOCK = 58;
// Keys that leave a selection as it is.
const KEEPS_SELECTION = [CAPS_LOCK, RIGHT_ALT, ...MODIFIERS.flatMap(([codes]) => codes)];
// Meta.SelectionType.SELECTION_PRIMARY: what was last selected anywhere.
const PRIMARY = 0;

const {PASSWORD, TERMINAL} = Clutter.InputContentPurpose;
const SECRET = Clutter.InputContentHintFlags.HIDDEN_TEXT |
    Clutter.InputContentHintFlags.SENSITIVE_DATA;
// The vowel marks that GTK may remove together with a space before them.
const MARK = /^[\u064b-\u065f\u0670]/;

// How long to wait, in milliseconds.
const WORD_SHOWN = 150; // for IBus, and then the program to report the word
const WORD_GONE = 470; // and then to report it erased, counted from the start
const WORD_GONE_HOLDING = 320; // the same when keys are held: core gives up at 350
const NO_REPORT = 50; // in programs that report nothing
const PRIMARY_READ = 150; // for the program to hand over its selection
const LAYOUT = 100; // for GNOME to change layout
const KEYS_SHOWN = 300; // for held keys to appear before text typed for one

// Backspaces sent before waiting for IBus to take them: what a click or a
// change of window in the middle of a long text can send astray.
const PIECE = 20;
// As core gives a long replacement more time: session.rs.
const SHORT_CHARS = 100;
const MS_PER_CHAR = 3;

// Long texts are reported in part, so only this much is compared.
const COMPARED = 200;
// A report of this many bytes may have been cut to fit, at 4000.
const CUT = 3000;

const now = () => GLib.get_monotonic_time() / 1000;
// Firefox keeps the last space of a rich-text box as a no-break space.
const plain = text => text.replaceAll('\u00a0', ' ');

export class Hook {
    /** Whether this GNOME has everything used below. */
    static supported() {
        const im = Main.inputMethod;
        const has = (object, ...names) => names.every(n => typeof object?.[n] === 'function');
        return has(im, 'vfunc_filter_key_event', 'vfunc_focus_out', 'vfunc_reset',
            'notify_key_event', 'commit', 'getSurroundingText', 'hasPreedit') &&
            'contentPurpose' in im && 'contentHints' in im && 'currentFocus' in im &&
            has(getInputSourceManager(), 'connect') && has(getKeyboardManager(), 'connect') &&
            has(Clutter.get_default_backend().get_default_seat(), 'create_virtual_device');
    }

    /**
     * onPaused(paused) and onError() are called at most once per event.
     * lookUp() gives the shortcuts file and the local time.
     */
    constructor(core, {onPaused, onError, lookUp}) {
        this._core = core;
        this._lookUp = lookUp;
        this._onPaused = onPaused;
        this._onError = onError;
        this._on = false;
        this._held = []; // events core holds, oldest first
        this._after = []; // events that must wait for a replay to end
        this._owed = null; // the text still to be typed for an erased word
        this._moved = false; // a click or touch since erasing began
        this._layoutChange = null; // a change of layout GNOME has not finished
        this._down = new Set(); // modifiers we saw pressed
        this._pending = 0; // events IBus has not answered
        this._own = 0; // our Backspaces still to come through
        this._backspace = false; // the person holds Backspace down
        this._field = 0;
        this._waits = new Set();
        this._signals = [];
        this._tickId = 0;
        this._switching = false;
        this._keymapChanges = 0;
        this._replay = null; // the replay in progress
        this._reports = 0; // times a program has reported its text
        this._typed = null; // our last text and the report before it, until a key follows
        this._picked = null; // the selection core is converting, and from where
        this._fresh = false; // PRIMARY holds what is selected here and now
        this.stats = {confirmed: 0, late: 0, blind: 0, refused: 0, abandoned: 0};
    }

    enable() {
        const im = Main.inputMethod;
        const proto = Object.getPrototypeOf(im);
        const seat = Clutter.get_default_backend().get_default_seat();
        this._keyboard = seat.create_virtual_device(Clutter.InputDeviceType.KEYBOARD_DEVICE);
        this._sources = getInputSourceManager();
        this._on = true;

        const hook = this;
        this._injections = new InjectionManager();
        this._injections.overrideMethod(proto, 'vfunc_filter_key_event', original => {
            this._filterOriginal = original;
            return function (event) {
                return hook._filter(event);
            };
        });
        this._injections.overrideMethod(proto, 'vfunc_focus_out', original => function () {
            hook._guard(() => hook._leave());
            return original.call(this);
        });
        // Mutter calls this at a click or touch in the focused window, and
        // before the focus leaves it.
        this._injections.overrideMethod(proto, 'vfunc_reset', original => function () {
            hook._guard(() => hook._reset());
            return original.call(this);
        });
        im.notify_key_event = function (event, handled) {
            proto.notify_key_event.call(this, event, handled);
            hook._pending = Math.max(0, hook._pending - 1);
            hook._wake();
        };

        this._connect(im, 'surrounding-text-set', () => {
            this._reports++;
            this._wake();
        });
        this._connect(global.display.get_selection(), 'owner-changed', (_, type) => {
            if (type === PRIMARY)
                this._fresh = true;
        });
        this._connect(global.display, 'notify::focus-window', () => {
            this._fresh = false;
            this._forsake();
            this._interrupt();
        });
        this._connect(this._sources, 'current-source-changed', () => {
            if (!this._switching)
                this._interrupt();
        });
        this._connect(getKeyboardManager(), 'keymap-changed', () => {
            this._keymapChanges++;
            this._wake();
        });
    }

    /** Leaves GNOME as it was and sends on every held key. */
    disable() {
        if (!this._on)
            return;
        this._on = false;
        const owed = this._owed;
        this._owed = null;
        if (owed && Main.inputMethod.currentFocus)
            Main.inputMethod.commit(owed.text);
        this._injections.clear();
        delete Main.inputMethod.notify_key_event;
        for (const [object, id] of this._signals)
            object.disconnect(id);
        this._signals = [];
        if (this._tickId)
            GLib.source_remove(this._tickId);
        this._tickId = 0;
        this._wake();
        for (const event of [...this._held, ...this._after])
            this._resend(event);
        this._held = [];
        this._after = [];
        this._keyboard.run_dispose();
        this._keyboard = null;
    }

    togglePause() {
        this._guard(() => {
            this._pay();
            const {paused, job} = this._core.togglePause(now());
            this._run(job);
            this._onPaused(paused);
        });
    }

    _connect(object, signal, callback) {
        this._signals.push([object,
            object.connect(signal, (...args) => this._guard(() => callback(...args)))]);
    }

    /** Runs f. Any error at all stops Qallap, and the keyboard stays usable. */
    _guard(f) {
        if (!this._on)
            return;
        try {
            f();
        } catch (error) {
            this._fail(error);
        }
    }

    _fail(error) {
        if (!this._on)
            return;
        // Not the message, which could hold typed text.
        console.warn(`Qallap stopped: ${error?.name} at ${error?.lineNumber}`);
        this.disable();
        this._onError();
    }

    /** Sends an event on its way, through IBus as GNOME does. */
    _pass(event) {
        const im = Main.inputMethod;
        // The program gets the key, which may change or drop the selection.
        if (event.type() === Clutter.EventType.KEY_PRESS &&
            !KEEPS_SELECTION.includes(event.get_key_code() - 8))
            this._fresh = false;
        const waiting = this._filterOriginal.call(im, event);
        if (waiting)
            this._pending++;
        return waiting;
    }

    /** As _pass, for an event GNOME was told is dealt with: it must go on. */
    _resend(event) {
        if (!this._pass(event))
            Main.inputMethod.notify_key_event(event, false);
    }

    _filter(event) {
        if (!this._on || event.get_state() & IGNORED_MASK)
            return this._filterOriginal.call(Main.inputMethod, event);
        let answer = null;
        this._guard(() => {
            const code = event.get_key_code() - 8;
            const down = event.type() === Clutter.EventType.KEY_PRESS;
            if (code === BACKSPACE) {
                if (this._own > 0) {
                    this._own--;
                    answer = this._pass(event);
                    return;
                }
                this._backspace = down;
            }
            if (!SHIFTS.includes(code))
                this._typed = null;
            this._updateField();
            const unknown = this._checkModifiers(event, code, down);
            const {verdict, job} = this._giveToCore(event, KEYBOARD);
            if (verdict === HOLD) {
                this._held.push(event.copy());
                answer = true;
            } else if (this._replay) {
                // Older keys are still being sent on.
                this._after.push(event.copy());
                answer = true;
            } else {
                answer = this._pass(event);
            }
            this._run(job);
            if (unknown)
                this._interrupt();
            this._dropKept();
        });
        return answer ?? this._filterOriginal.call(Main.inputMethod, event);
    }

    /** Keys core kept for itself go no further. */
    _dropKept() {
        if (!this._core.busy() && !this._replay)
            this._held = [];
    }

    _giveToCore(event, origin) {
        return this._core.key(
            event.get_key_code() - 8,
            event.type() === Clutter.EventType.KEY_PRESS,
            (event.get_state() & Clutter.ModifierType.LOCK_MASK) !== 0,
            now(), origin, this._layout());
    }

    _layout() {
        const source = this._sources.currentSource;
        return source?.type === 'xkb' ? layoutNumber(source.id) : 0;
    }

    _updateField() {
        // Mutter's own values: GNOME's copies are cleared when IBus restarts.
        const {contentPurpose: purpose, contentHints: hints} = Main.inputMethod;
        let field = 0;
        if (purpose === PASSWORD || hints & SECRET)
            field = 1;
        else if (purpose === TERMINAL)
            field = 2;
        if (field !== this._field) {
            this._field = field;
            this._core.field(field);
        }
    }

    /**
     * GNOME keeps some releases for itself, as after Super+Space. Returns
     * whether a modifier is down that we did not see, as with a remapped key.
     */
    _checkModifiers(event, code, down) {
        const known = MODIFIERS.some(([codes]) => codes.includes(code));
        if (known) {
            if (down)
                this._down.add(code);
            else
                this._down.delete(code);
        }
        if (!down || known || code === RIGHT_ALT || code === CAPS_LOCK)
            return false;
        const state = event.get_state();
        let unknown = false;
        let missed = false;
        for (const [codes, mask] of MODIFIERS) {
            const seen = codes.some(c => this._down.has(c));
            const shown = (state & mask) !== 0;
            missed ||= seen && !shown;
            unknown ||= shown && !seen;
        }
        if (missed && !this._core.busy()) {
            this._down.clear();
            this._core.releaseAll();
        }
        return unknown;
    }

    /** A click or touch: the cursor may be anywhere now. */
    _reset() {
        this._moved = true;
        this._fresh = false;
        // A word being erased still gets its new text.
        if (!this._owed)
            this._interrupt();
    }

    /**
     * The focus is leaving. Text still owed is dropped: typed now it would
     * reach another field, or none.
     */
    _forsake() {
        this._owed = null;
    }

    /** The keyboard goes elsewhere, and releases may be made there. */
    _leave() {
        this._forsake();
        this._interrupt();
        this._own = 0;
        this._backspace = false;
        if (!this._core.busy()) {
            this._down.clear();
            this._core.releaseAll();
        }
    }

    _interrupt() {
        this._pay();
        this._typed = null;
        this._run(this._core.interrupt(now()));
        this._wake();
    }

    _run(job) {
        if (this._core.busy())
            this._startTicking();
        if (!job)
            return;
        if (job.kind === 'paused')
            this._onPaused(job.paused);
        else if (job.kind === 'replace')
            this._replace(job).catch(error => this._fail(error));
        else if (job.kind === 'lookup') {
            // Answered at once: nothing is erased before the answer.
            const {text, time} = this._lookUp();
            this._run(this._core.lookup(job.ticket, text, time, now()));
        } else if (job.kind === 'select')
            this._select(job).catch(error => this._fail(error));
        else if (job.kind === 'replay') {
            // Core may have given a fix up; its text goes before these keys.
            this._pay();
            this._startReplay(job);
        }
    }

    _startTicking() {
        if (this._tickId)
            return;
        this._tickId = GLib.timeout_add(GLib.PRIORITY_DEFAULT, 20, () => {
            this._guard(() => {
                this._run(this._core.tick(now()));
                this._wake();
            });
            if (this._on && this._core.busy())
                return GLib.SOURCE_CONTINUE;
            this._tickId = 0;
            return GLib.SOURCE_REMOVE;
        });
    }

    /** Replays never overlap: a second waits for the first. */
    _startReplay(job) {
        const replay = this._replay
            ? this._replay.then(() => this._sendOn(job))
            : this._sendOn(job);
        this._replay = replay;
        replay.then(() => {
            if (this._replay !== replay)
                return;
            this._replay = null;
            this._guard(() => {
                const after = this._after;
                this._after = [];
                for (const event of after)
                    this._resend(event);
                this._dropKept();
            });
        }).catch(error => this._fail(error));
    }

    async _sendOn(job) {
        if (this._layoutChange)
            await this._layoutChange;
        if (!this._on)
            return;
        const text = this._before();
        let typed = 0;
        for (const {code, down} of job.keys) {
            const at = this._held.findIndex(event => event.get_key_code() - 8 === code &&
                (event.type() === Clutter.EventType.KEY_PRESS) === down);
            if (at < 0)
                continue;
            // It stays in the list until it is dealt with, in case of an error.
            const event = this._held[at];
            const {verdict, job: next} = this._giveToCore(event, REPLAY);
            if (verdict === HOLD) {
                this._forget(event);
                this._held.push(event);
            } else if (verdict === PASS) {
                this._forget(event);
                this._resend(event);
                typed += down && !SHIFTS.includes(code) ? 1 : 0;
            } else {
                // Text would overtake the keys sent just before it.
                if (typed > 0) {
                    const shown = () => this._before()?.length >= text.length + typed;
                    await this._until(() => this._pending === 0 && (text === null || shown()),
                        text === null ? NO_REPORT : KEYS_SHOWN);
                    if (text === null)
                        await this._sleep(NO_REPORT);
                    if (!this._on)
                        return;
                }
                this._forget(event);
                Main.inputMethod.commit(next.text);
                typed += [...next.text].length;
                continue;
            }
            this._run(next);
        }
        this._run(this._core.done(job.ticket, now()));
    }

    _forget(event) {
        const at = this._held.indexOf(event);
        if (at >= 0)
            this._held.splice(at, 1);
    }

    /**
     * Types the text owed for an erased word. Called when the program has
     * erased it, and before anything else that ends the wait: from the first
     * Backspace on, giving up would lose the word.
     */
    _pay() {
        const owed = this._owed;
        this._owed = null;
        if (!owed || !Main.inputMethod.currentFocus)
            return;
        const report = this._report();
        Main.inputMethod.commit(this._lost(owed) + owed.text);
        this._typed = {text: owed.text, left: owed.left, report};
        if (owed.layout !== 0 && owed.layout !== this._layout())
            this._switchLayout(owed.layout);
    }

    /** Gives core the selected text. */
    async _select(job) {
        const live = () => this._on && this._core.live() === job.ticket;
        // Every key still in IBus reaches the program first.
        const ready = await this._until(() => this._pending === 0, WORD_SHOWN, live);
        if (!live())
            return;
        const im = Main.inputMethod;
        let picked = null;
        if (ready && im.currentFocus && !im.hasPreedit()) {
            const reported = this._selection();
            if (reported !== '')
                picked = {text: reported, reported: true};
            // Firefox reports no selection, and GTK not after Ctrl+A.
            else if (this._fresh)
                picked = {text: await this._primary(live), reported: false};
        }
        if (!live())
            return;
        this._picked = picked;
        this._run(this._core.selection(job.ticket, picked?.text ?? '', now()));
    }

    /**
     * The selected text as the program reports it, or nothing if there is none,
     * it does not say, or only a part of it may have been reported.
     */
    _selection() {
        const [text, cursor, anchor] = Main.inputMethod.getSurroundingText();
        if (text === null || cursor === anchor)
            return '';
        const chars = [...text];
        const from = Math.min(cursor, anchor);
        const to = Math.max(cursor, anchor);
        if ((from <= 0 || to >= chars.length) && new TextEncoder().encode(text).length > CUT)
            return '';
        return chars.slice(from, to).join('');
    }

    /** The text in PRIMARY, or nothing if it does not come in time. */
    async _primary(live) {
        let text = null;
        St.Clipboard.get_default().get_text(St.ClipboardType.PRIMARY, (_, got) => {
            text = got ?? '';
            this._wake();
        });
        await this._until(() => text !== null, PRIMARY_READ, live);
        return text ?? '';
    }

    /** Types over the selection. Nothing is erased, so held keys do no harm. */
    async _typeOver(job) {
        const im = Main.inputMethod;
        const picked = this._picked;
        this._picked = null;
        // It must still be what is selected.
        const same = picked?.reported ? this._selection() === picked.text : this._fresh;
        if (!im.currentFocus || im.hasPreedit() || !same) {
            this.stats.refused++;
            this._run(this._core.abandon(job.ticket, now()));
            return;
        }
        this._typed = null;
        this._fresh = false;
        im.commit(job.text);
        if (job.layout !== 0 && job.layout !== this._layout())
            this._switchLayout(job.layout);
        if (this._layoutChange)
            await this._layoutChange;
        if (this._on && this._core.live() === job.ticket)
            this._run(this._core.done(job.ticket, now()));
    }

    async _replace(job) {
        // Only a selection is replaced without erasing.
        if (job.erase === 0)
            return this._typeOver(job);
        const im = Main.inputMethod;
        const start = now();
        const live = () => this._on && this._core.live() === job.ticket;
        const abandon = why => {
            if (!live())
                return;
            this.stats[why]++;
            this._pending = 0;
            this._own = 0;
            this._run(this._core.abandon(job.ticket, now()));
        };

        // Backspaces must come after every key still in IBus.
        if (!await this._until(() => this._pending === 0, WORD_SHOWN, live) || !live())
            return abandon('abandoned');
        // With Ctrl held Backspace erases more than one letter, and while the
        // person holds Backspace ours are dropped.
        if (!im.currentFocus || im.hasPreedit() || this._chord() || this._backspace)
            return abandon('refused');
        let left = null;
        let kept = null; // all that should be left, if GTK may erase more
        let stale = false;
        if (this._before() !== null) {
            const word = [...job.was];
            // Firefox does not report text that we typed, so while nothing
            // has followed it, the very same report as before it will do.
            stale = () => this._typed?.text === job.was && this._report() === this._typed.report;
            const shown = () => !this._selecting() && (stale() ||
                this._before()?.slice(-word.length).join('') === plain(job.was) ||
                this._spaceUnshown(job.was));
            // One limit for both waits, so that time is left for erasing.
            const wait = Math.max(1, start + WORD_SHOWN - now());
            if (word.length > 0 && !await this._until(shown, wait, live))
                return abandon('refused');
            let text = this._before();
            if (text === null || this._chord() || this._backspace)
                return abandon('refused');
            stale = stale();
            if (!stale && this._spaceUnshown(job.was))
                text = [...text, ' '];
            left = stale ? this._typed.left
                : text.slice(0, text.length - job.erase).slice(-COMPARED).join('');
            if (!stale && MARK.test(job.was))
                kept = text.slice(0, text.length - job.erase).join('');
        }

        this._owed = {text: job.text, layout: job.layout, left, kept, reports: this._reports};
        this._own = 0;
        this._moved = false;
        const length = job.erase + [...job.text].length;
        const extra = length > SHORT_CHARS ? MS_PER_CHAR * length : 0;
        // The word is being erased, so from here the new text is always typed:
        // when the program reports the word gone or, if it is slow, just
        // before core would let the held keys through.
        const late = () =>
            now() - start > (this._held.length > 0 ? WORD_GONE_HOLDING : WORD_GONE) + extra;
        const sent = () => this._own === 0 && this._pending === 0;
        // In pieces, so that the new text never overtakes many Backspaces, and
        // a click or another window meets only a few.
        for (let rest = job.erase; rest > 0;) {
            const piece = Math.min(rest, PIECE);
            rest -= piece;
            this._own += piece * 2;
            for (let i = 0; i < piece; i++) {
                const time = GLib.get_monotonic_time();
                this._keyboard.notify_key(time, BACKSPACE, Clutter.KeyState.PRESSED);
                this._keyboard.notify_key(time, BACKSPACE, Clutter.KeyState.RELEASED);
            }
            await this._until(() => sent() || late(), WORD_GONE + extra, live);
            if (!live() || this._owed === null || this._moved || late())
                break;
        }
        if (!live())
            return;
        // A report that was already out of date must be a new one to count.
        const reports = this._reports;
        const short = () => this._owed !== null && this._lost(this._owed) !== '';
        // Where the word had a line to itself, Firefox then reports the line above.
        const above = () => left === '' && this._before()?.at(-1) === '\n';
        const gone = () => this._endsWith(left) && (!stale || this._reports !== reports) || !stale && above() || short();
        if (left === null)
            await this._until(late, NO_REPORT, live);
        else
            await this._until(() => gone() || late(), WORD_GONE + extra, live);
        if (!live())
            return;

        this.stats[left === null ? 'blind' : late() ? 'late' : 'confirmed']++;
        this._pay();
        if (this._layoutChange)
            await this._layoutChange;
        if (live())
            this._run(this._core.done(job.ticket, now()));
    }

    /**
     * The space that GTK removed together with a vowel mark, to be typed
     * again, or nothing.
     */
    _lost({kept, reports}) {
        if (kept === null || this._reports === reports)
            return '';
        const now = this._before()?.join('');
        if (now === undefined || !kept.startsWith(now))
            return '';
        const missing = kept.slice(now.length);
        return /^\s$/.test(missing) ? missing : '';
    }

    /**
     * Whether a modifier other than Shift is down, whether or not its key has
     * come to us yet.
     */
    _chord() {
        const [, , state] = global.get_pointer();
        return (state & (CONTROL_MASK | MOD1_MASK | MOD4_MASK | SUPER_MASK)) !== 0 ||
            [...this._down].some(code => !SHIFTS.includes(code));
    }

    /** GNOME changes the layout a moment after being asked. */
    _switchLayout(layout) {
        const source = Object.values(this._sources.inputSources)
            .find(s => s.type === 'xkb' && layoutNumber(s.id) === layout);
        if (!source)
            return;
        const before = this._keymapChanges;
        this._switching = true;
        source.activate(true);
        this._switching = false;
        const change = this._until(() => this._keymapChanges !== before, LAYOUT);
        this._layoutChange = change;
        change.then(() => {
            if (this._layoutChange === change)
                this._layoutChange = null;
        }).catch(error => this._fail(error));
    }

    /** The characters before the cursor, or null if the program does not say. */
    _before() {
        const [text, cursor] = Main.inputMethod.getSurroundingText();
        return text === null ? null : [...plain(text)].slice(0, cursor);
    }

    /**
     * Whether all of `was` is there but its last space, which LibreOffice
     * leaves out of its report. Elsewhere a missing space may mean the program
     * kept that key, and erasing would take a letter too many.
     */
    _spaceUnshown(was) {
        const shown = was.slice(0, -1);
        // Only one space may be missing: with two, one may really be gone.
        return was.endsWith(' ') && shown !== '' && !shown.endsWith(' ') &&
            /^libreoffice/i.test(global.display.focus_window?.get_wm_class() ?? '') &&
            this._before()?.slice(-[...shown].length).join('') === plain(shown);
    }

    /** All that the program last said, to compare with later. */
    _report() {
        return JSON.stringify(Main.inputMethod.getSurroundingText());
    }

    /** Whether all of the text before the cursor, as far as compared, is this. */
    _endsWith(text) {
        return this._before()?.slice(-COMPARED).join('') === text;
    }

    _selecting() {
        const [, cursor, anchor] = Main.inputMethod.getSurroundingText();
        return cursor !== anchor;
    }

    /** Waits for a condition; false if it took too long or `live` ended. */
    _until(condition, ms, live = () => this._on) {
        if (!live())
            return Promise.resolve(false);
        if (condition())
            return Promise.resolve(true);
        return new Promise((resolve, reject) => {
            const wait = {};
            const end = (settle, result) => {
                this._waits.delete(wait);
                GLib.source_remove(id);
                settle(result);
            };
            wait.check = () => {
                try {
                    if (!live())
                        end(resolve, false);
                    else if (condition())
                        end(resolve, true);
                } catch (error) {
                    end(reject, error);
                }
            };
            const id = GLib.timeout_add(GLib.PRIORITY_DEFAULT, ms, () => {
                this._waits.delete(wait);
                resolve(false);
                return GLib.SOURCE_REMOVE;
            });
            this._waits.add(wait);
        });
    }

    _sleep(ms) {
        return this._until(() => false, ms);
    }

    _wake() {
        for (const wait of [...this._waits])
            wait.check();
    }
}
