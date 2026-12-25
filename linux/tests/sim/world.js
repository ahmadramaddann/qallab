// Stand-ins for GNOME, IBus and a program, on a clock of their own. They follow
// Mutter 50.1's order of events. Only hook.js and extension.js see them.

export const BACKSPACE = 14;
export const SHIFT = 42;
export const WORD = [38, 47, 25, 33, 35]; // lvpfh

const PRESS = 1, RELEASE = 2;
const MARKS = /[\u064b-\u0652]/;

// Only the keys the cases use: [plain, with Shift].
const TEXT = {
    'us': {13: ['=', '+'], 32: ['d', 'D'], 17: ['w', 'W'], 20: ['t', 'T'], 24: ['o', 'O'], 25: ['p', 'P'], 30: ['a', 'A'],
        33: ['f', 'F'], 35: ['h', 'H'], 38: ['l', 'L'], 47: ['v', 'V'], 49: ['n', 'N'],
        18: ['e', 'E'], 57: [' ', ' ']},
    'ara': {13: ['=', '+'], 32: ['ي', ']'], 17: ['ص', '\u064b'], 20: ['ف', 'لإ'], 24: ['خ', '×'], 25: ['ح', '؛'],
        30: ['ش', '\u0650'], 33: ['ب', ']'], 35: ['ا', 'أ'], 38: ['م', '/'], 47: ['ر', '}'],
        49: ['ى', 'آ'], 18: ['ث', '\u064f'], 57: [' ', ' ']},
};

export class Signals {
    handlers = new Map();
    ids = 0;
    connect(name, f) {
        this.handlers.set(++this.ids, [name, f]);
        return this.ids;
    }
    disconnect(id) {
        this.handlers.delete(id);
    }
    emit(name, ...args) {
        for (const [n, f] of [...this.handlers.values()]) {
            if (n === name)
                f(this, ...args);
        }
    }
}

export class Field {
    constructor({erase = 'char', reports = true, selections = true, delay = 5, purpose = 0, hints = 0,
        app = 'org.example.Editor', hidesSpace = false, hardSpace = false,
        oneSpace = false} = {}) {
        Object.assign(this, {erase, reports, selections, delay, purpose, hints, app, hidesSpace,
            hardSpace, oneSpace});
        this.chars = [];
        this.cursor = 0;
        this.anchor = null; // the other end of a selection
    }
    get text() {
        return this.chars.join('');
    }
    select(from, to) {
        this.anchor = from;
        this.cursor = to;
    }
    get selected() {
        const [from, to] = [this.anchor ?? this.cursor, this.cursor].sort((a, b) => a - b);
        return this.chars.slice(from, to).join('');
    }
    /** Typing or erasing with a selection removes it. Returns whether it did. */
    remove() {
        if (this.anchor === null || this.anchor === this.cursor)
            return false;
        const [from, to] = [this.anchor, this.cursor].sort((a, b) => a - b);
        this.chars.splice(from, to - from);
        this.cursor = from;
        this.anchor = null;
        return true;
    }
    insert(text) {
        // As LibreOffice may be set to do.
        if (this.oneSpace && text === ' ' && this.chars[this.cursor - 1] === ' ')
            return;
        this.remove();
        const chars = [...text];
        this.chars.splice(this.cursor, 0, ...chars);
        this.cursor += chars.length;
    }
    backspace() {
        if (this.cursor === 0)
            return;
        let n = 1;
        const at = i => this.chars[this.cursor - i] ?? '';
        if (this.erase === 'cluster') {
            // bash: a letter goes with its marks.
            while (MARKS.test(at(n)) && n < this.cursor)
                n++;
        } else if (this.erase === 'gtk' && MARKS.test(at(1)) && at(2) === ' ') {
            // GTK: a mark goes with a space before it.
            n = 2;
        }
        this.cursor -= n;
        this.chars.splice(this.cursor, n);
    }
}

export class World {
    now = 1000;
    ibus = 2;
    serial = 0; // the time each event takes when handled one at a time
    free = 0;
    queue = [];
    seq = 0;
    field = null;
    counts = new Map(); // presses of each key, across all devices
    stuck = new Set(); // keys the program believes are down
    primary = null;

    constructor() {
        const world = this;
        class InputMethod extends Signals {
            currentFocus = null;
            contentPurpose = 0;
            contentHints = 0;
            _purpose = 0;
            _hints = 0;
            around = [null, 0, 0];
            vfunc_filter_key_event(event) {
                let wait = world.ibus;
                if (world.serial) {
                    world.free = Math.max(world.free, world.now) + world.serial;
                    wait = world.free - world.now;
                }
                world.at(wait, () => this.notify_key_event(event, false));
                return true;
            }
            notify_key_event(event, handled) {
                if (!handled)
                    world.deliver(event);
            }
            vfunc_focus_out() {
                this.currentFocus = null;
                this.around = [null, 0, 0];
            }
            vfunc_reset() {
                this.around = [null, 0, 0];
            }
            commit(text) {
                // Only queued: whatever has the focus by then receives it.
                world.at(0, () => {
                    world.field?.insert(text);
                    world.report();
                });
            }
            getSurroundingText() {
                return this.around;
            }
            hasPreedit() {
                return false;
            }
        }
        this.im = new InputMethod();
        this.display = new Signals();
        this.selection = new Signals();
        this.display.get_selection = () => this.selection;
        Object.defineProperty(this.display, 'focus_window', {
            get: () => this.field && {get_wm_class: () => this.field.app},
        });
        this.keymap = new Signals();
        this.sources = new Signals();
        this.sources.inputSources = {};
        for (const [i, id] of ['us', 'ara'].entries()) {
            const source = {type: 'xkb', id, activate: () => {
                this.sources.currentSource = source;
                this.sources.emit('current-source-changed');
                this.at(5, () => this.keymap.emit('keymap-changed'));
            }};
            this.sources.inputSources[i] = source;
        }
        this.sources.currentSource = this.sources.inputSources[0];
    }

    at(ms, f) {
        const item = {time: this.now + ms, seq: ++this.seq, f};
        this.queue.push(item);
        return item.seq;
    }

    cancel(seq) {
        this.queue = this.queue.filter(item => item.seq !== seq);
    }

    /** Lets this much time pass. */
    async run(ms = 1000) {
        const end = this.now + ms;
        for (;;) {
            // Let every promise that can go on do so.
            for (let i = 0; i < 50; i++)
                await null;
            this.queue.sort((a, b) => a.time - b.time || a.seq - b.seq);
            if (!this.queue.length || this.queue[0].time > end)
                break;
            const item = this.queue.shift();
            this.now = item.time;
            item.f();
        }
        this.now = end;
    }

    /** A key from any keyboard. Mutter drops a second press of one key. */
    key(code, down) {
        this.at(0, () => {
            const before = this.counts.get(code) ?? 0;
            const after = Math.max(0, before + (down ? 1 : -1));
            this.counts.set(code, after);
            if (down ? after !== 1 : after !== 0 || before === 0)
                return;
            const shift = code !== SHIFT && (this.counts.get(SHIFT) ?? 0) > 0;
            const ctrl = code !== 29 && (this.counts.get(29) ?? 0) > 0;
            const event = {
                get_key_code: () => code + 8,
                type: () => down ? PRESS : RELEASE,
                get_state: () => (shift ? 1 : 0) | (ctrl ? 4 : 0),
                copy: () => event,
            };
            if (!this.field || !this.im.vfunc_filter_key_event(event))
                this.deliver(event);
        });
    }

    /** The program receives a key. */
    deliver(event) {
        const code = event.get_key_code() - 8;
        if (event.type() === RELEASE) {
            this.stuck.delete(code);
            return;
        }
        this.stuck.add(code);
        // Ctrl with a letter is a shortcut, not text.
        if (code === 29 || event.get_state() & 4)
            return;
        if (!this.field)
            return;
        if (code === BACKSPACE) {
            this.field.backspace();
        } else {
            const text = TEXT[this.sources.currentSource.id][code]?.[event.get_state() & 1];
            if (text === undefined)
                return;
            this.field.insert(text);
        }
        this.report();
    }

    /** The program says what is around its cursor, a moment later. */
    report() {
        const field = this.field;
        if (!field?.reports)
            return;
        this.at(field.delay, () => {
            if (this.field !== field)
                return;
            // As it is when the report is made.
            let {text, cursor} = field;
            // LibreOffice leaves out the space just typed at the end.
            if (field.hidesSpace && cursor === field.chars.length && text.endsWith(' ')) {
                text = text.slice(0, -1);
                cursor--;
            }
            // Firefox keeps a space at the end of a rich-text box as U+00A0.
            if (field.hardSpace)
                text = text.replace(/ $/, '\u00a0');
            this.im.around = [text, cursor, field.selections ? field.anchor ?? cursor : cursor];
            this.im.emit('surrounding-text-set');
        });
    }

    focus(field) {
        if (this.field) {
            this.im.vfunc_reset();
            this.field = null;
            // Mutter has let go; GNOME's own copy is cleared inside this call.
            this.im.vfunc_focus_out();
        }
        this.field = field;
        this.im.currentFocus = field ? {} : null;
        this.im.contentPurpose = field?.purpose ?? 0;
        this.im.contentHints = field?.hints ?? 0;
        // IBus's numbers, as GNOME keeps them.
        this.im._purpose = {8: 8, 12: 10}[field?.purpose] ?? 0;
        this.im._hints = field?.hints === 64 ? 1 << 12 : 0;
        this.display.emit('notify::focus-window');
        this.report();
    }

    /** The person selects text, and the program puts it in PRIMARY. */
    select(from, to) {
        this.field.select(from, to);
        this.primary = this.field.selected;
        this.selection.emit('owner-changed', 0);
        this.report();
    }

    /** A click inside the focused window. */
    click(cursor) {
        this.im.vfunc_reset();
        this.field.cursor = cursor;
        this.report();
    }

    async tap(...codes) {
        for (const code of codes) {
            this.key(code, true);
            this.key(code, false);
            await this.run(20);
        }
    }

    async shifted(code) {
        this.key(SHIFT, true);
        this.key(code, true);
        this.key(code, false);
        this.key(SHIFT, false);
        await this.run(20);
    }

    /** Double Shift. Nothing is waited for after the second. */
    async gesture() {
        await this.tap(SHIFT);
        this.key(SHIFT, true);
        this.key(SHIFT, false);
        await this.run(0);
    }

    language(id) {
        Object.values(this.sources.inputSources).find(s => s.id === id).activate();
    }

    /** What hook.js and extension.js import. */
    stubs() {
        const world = this;
        const {im} = this;
        return {
            Clutter: {
                EventType: {KEY_PRESS: PRESS, KEY_RELEASE: RELEASE},
                KeyState: {PRESSED: 1, RELEASED: 0},
                ModifierType: {SHIFT_MASK: 1, LOCK_MASK: 2, CONTROL_MASK: 4, MOD1_MASK: 8,
                    MOD4_MASK: 64, SUPER_MASK: 1 << 26},
                InputContentPurpose: {NORMAL: 0, PASSWORD: 8, TERMINAL: 12},
                InputContentHintFlags: {HIDDEN_TEXT: 64, SENSITIVE_DATA: 128},
                InputDeviceType: {KEYBOARD_DEVICE: 1},
                get_default_backend: () => ({get_default_seat: () => ({
                    create_virtual_device: () => ({
                        notify_key: (_time, code, state) => world.key(code, state === 1),
                        run_dispose() {},
                    }),
                })}),
            },
            GLib: {
                PRIORITY_DEFAULT: 0,
                SOURCE_REMOVE: false,
                SOURCE_CONTINUE: true,
                get_monotonic_time: () => world.now * 1000,
                timeout_add(_priority, ms, f) {
                    const timer = {};
                    const again = () => {
                        timer.seq = world.at(ms, () => {
                            if (f())
                                again();
                        });
                    };
                    again();
                    return timer;
                },
                source_remove: timer => world.cancel(timer.seq),
            },
            St: {
                ClipboardType: {PRIMARY: 0},
                Clipboard: {get_default: () => ({
                    get_text: (_type, done) => world.at(5, () => done(null, world.primary)),
                })},
            },
            InjectionManager: class {
                undo = [];
                overrideMethod(object, name, make) {
                    const original = object[name];
                    object[name] = make(original);
                    this.undo.push(() => (object[name] = original));
                }
                clear() {
                    this.undo.splice(0).forEach(f => f());
                }
            },
            Main: {
                inputMethod: im,
                panel: {addToStatusArea() {}},
                sessionMode: {isLocked: false},
            },
            getInputSourceManager: () => world.sources,
            getKeyboardManager: () => world.keymap,
        };
    }

    get global() {
        return {display: this.display, get_pointer: () =>
            [0, 0, ((this.counts.get(SHIFT) ?? 0) > 0 ? 1 : 0) |
                ((this.counts.get(29) ?? 0) > 0 ? 4 : 0)]};
    }
}
