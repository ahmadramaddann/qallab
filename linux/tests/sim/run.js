// Fast tests of hook.js with the real core, no GNOME session needed:
//   gjs -m linux/tests/sim/run.js [CASE...]
import GLib from 'gi://GLib';
import System from 'system';

import {Field, World, WORD, BACKSPACE} from './world.js';

const here = GLib.path_get_dirname(import.meta.url.replace('file://', ''));
const root = GLib.build_filenamev([here, '../../..']);
const target = GLib.getenv('CARGO_TARGET_DIR') ?? `${root}/target`;
const wasm = `${target}/wasm32-unknown-unknown/release/qallap_wasm.wasm`;

// hook.js and extension.js as they are, but for what they import from GNOME.
const staging = GLib.dir_make_tmp('qallap-sim-XXXXXX');
const read = path => new TextDecoder().decode(GLib.file_get_contents(path)[1]);
for (const name of ['core.js', 'hook.js', 'extension.js', 'shortcuts.js']) {
    let source = read(`${root}/linux/extension/${name}`);
    if (name === 'hook.js' || name === 'extension.js') {
        source = source.replace(
            /^import (.+?) from '(?:gi:\/\/|resource:\/\/\/)[^']+';$/gm,
            (_, what) => {
                const names = what.replace(/^\* as /, '').replace(/[{}]/g, '');
                return `const {${names}} = globalThis.stubs;`;
            }).replace("'./icon.js'", "'./icon-stub.js'");
    }
    GLib.file_set_contents(`${staging}/${name}`, source);
}
GLib.file_set_contents(`${staging}/icon-stub.js`,
    'export const Icon = globalThis.stubs.Icon;\n');

let world;
// The modules take their imports once, so these look up the world of the case.
let current;
const lazy = name => new Proxy(function () {}, {
    get: (_, key) => current[name][key],
    apply: (_, __, args) => current[name](...args),
    construct: (_, args) => new current[name](...args),
});
globalThis.stubs = Object.fromEntries(['Clutter', 'GLib', 'St', 'InjectionManager', 'Main',
    'getInputSourceManager', 'getKeyboardManager', 'Icon', 'Extension']
    .map(name => [name, lazy(name)]));
globalThis.stubs.Extension = class {
    path = staging;
};

class Icon {
    constructor(onPause, onRestart) {
        Object.assign(this, {onPause, onRestart});
        world.icon = this;
    }
    showLayout() {}
    showState(paused, stopped) {
        Object.assign(this, {paused, stopped});
    }
    destroy() {}
}

function newWorld() {
    world = new World();
    current = {...world.stubs(), Icon};
    globalThis.global = world.global;
    Object.defineProperty(globalThis, 'global', {value: world.global, configurable: true, writable: true});
    return world;
}

newWorld();
const {Core} = await import(`file://${staging}/core.js`);
const {Hook} = await import(`file://${staging}/hook.js`);
const {default: Qallap} = await import(`file://${staging}/extension.js`);

let hook = null;
/** The shortcuts file the hook is given, and how often it asked. */
let shortcuts = {text: null, asked: 0};
function lookUp() {
    shortcuts.asked++;
    return {text: shortcuts.text, time: {year: 2026, month: 12, day: 25, hour: 9, minute: 5}};
}
const NAME = [13, 32, 57]; // =d and Space
function start(field = new Field()) {
    newWorld();
    shortcuts = {text: null, asked: 0};
    hook = new Hook(new Core(wasm, 'us', 'ara'), {
        lookUp,
        onPaused() {},
        onError() {
            throw new Error('the hook stopped');
        },
    });
    hook.enable();
    world.focus(field);
    return field;
}

function equal(got, expected, what = 'text') {
    if (got !== expected)
        throw new Error(`${what}: ${JSON.stringify(got)}, not ${JSON.stringify(expected)}`);
}

async function typed(field, codes = WORD) {
    await world.run(50);
    await world.tap(...codes);
    await world.run(100);
}

async function fixed(field) {
    await world.gesture();
    await world.run();
}

/** A program that has not yet said that the word is gone. */
async function gestureThenFreeze(field) {
    await typed(field);
    field.delay = 100000;
    await world.gesture();
    await world.run(100);
    equal(field.text, '', 'the word was not erased yet');
}

const cases = {
    async fix() {
        const field = start();
        await typed(field);
        await fixed(field);
        equal(field.text, 'مرحبا');
    },
    async fix_blind() {
        const field = start(new Field({reports: false}));
        await typed(field);
        await fixed(field);
        equal(field.text, 'مرحبا');
    },

    async selection_while_ctrl_is_held() {
        const field = start();
        await typed(field, [...WORD, 57, ...WORD]);
        world.select(0, 5);
        await world.run(50);
        world.key(29, true);
        await world.gesture();
        await world.run();
        equal(field.text, 'مرحبا lvpfh');
        equal(world.sources.currentSource.id, 'ara', 'the layout');
        world.key(29, false);
        await world.run();
        equal([...world.stuck].join(), '', 'no key left down');
    },
    async selection_made_backwards() {
        const field = start();
        await typed(field);
        world.select(5, 0);
        await world.run(50);
        world.key(29, true);
        await world.gesture();
        world.key(29, false);
        await world.run();
        equal(field.text, 'مرحبا');
    },
    async nothing_selected() {
        const field = start();
        await typed(field);
        world.key(29, true);
        await world.gesture();
        world.key(29, false);
        await world.run();
        equal(field.text, 'lvpfh');
        // The keyboard is free again.
        await typed(field, [30]);
        equal(field.text, 'lvpfha');
    },
    async selection_in_a_terminal() {
        const field = start(new Field({purpose: 12}));
        await typed(field);
        world.select(0, 5);
        await world.run(50);
        world.key(29, true);
        await world.gesture();
        world.key(29, false);
        await world.run();
        equal(field.text, 'lvpfh');
    },
    async typing_during_a_selection_fix() {
        const field = start();
        await typed(field);
        world.select(0, 5);
        await world.run(50);
        world.key(29, true);
        await world.gesture();
        world.key(29, false);
        world.key(30, true);
        world.key(30, false);
        await world.run();
        // The new letter comes after the converted text, never before it.
        equal(field.text, 'مرحباش');
    },
    async selection_in_a_long_text() {
        const field = start();
        await typed(field);
        field.insert('a'.repeat(4000));
        world.select(0, 100);
        await world.run(50);
        const before = field.text;
        world.key(29, true);
        await world.gesture();
        world.key(29, false);
        await world.run();
        // A cut report is not trusted: PRIMARY holds the whole selection.
        equal(field.text.slice(0, 6), 'مرحباش', 'the start');
        equal(field.text.length, before.length, 'nothing lost');
    },

    async selection_the_program_does_not_report() {
        const field = start(new Field({selections: false}));
        await typed(field);
        world.select(0, 5);
        await world.run(50);
        world.key(29, true);
        await world.gesture();
        await world.run();
        world.key(29, false);
        equal(field.text, 'مرحبا');
    },
    async old_primary_is_left_alone() {
        const field = start(new Field({selections: false}));
        await typed(field);
        world.select(0, 5);
        await world.run(50);
        field.anchor = null;
        await typed(field, [30]); // typing drops the selection
        const before = field.text;
        world.key(29, true);
        await world.gesture();
        world.key(29, false);
        await world.run();
        equal(field.text, before);
    },
    async primary_after_a_click_is_left_alone() {
        const field = start(new Field({selections: false}));
        await typed(field);
        world.select(0, 5);
        await world.run(50);
        field.anchor = null;
        world.click(5);
        await world.run(50);
        world.key(29, true);
        await world.gesture();
        world.key(29, false);
        await world.run();
        equal(field.text, 'lvpfh');
    },

    // LIN-1
    async other_field_during_a_fix() {
        const field = start();
        const other = new Field();
        await gestureThenFreeze(field);
        world.focus(other);
        await world.run();
        equal(other.text, '', 'the other field');
        equal(world.sources.currentSource.id, 'us', 'the layout');
    },
    async no_field_during_a_fix() {
        const field = start();
        await gestureThenFreeze(field);
        world.focus(null);
        await world.run(20);
        world.focus(field);
        await world.run();
        equal(field.text, '');
    },

    // LIN-2
    async marks_in_gtk() {
        const field = start(new Field({erase: 'gtk'}));
        await typed(field, [24, 49, 18, 57]); // "one "
        world.language('ara');
        await world.run(20);
        await world.shifted(17);
        await typed(field, [35, 30, 20]);
        await fixed(field);
        equal(field.text, 'one What');
    },
    async marks_elsewhere() {
        const field = start();
        await typed(field, [24, 49, 18, 57]);
        world.language('ara');
        await world.run(20);
        await world.shifted(17);
        await typed(field, [35, 30, 20]);
        await fixed(field);
        equal(field.text, 'one What');
    },
    async marks_in_a_terminal() {
        const field = start(new Field({erase: 'cluster', reports: false, purpose: 12}));
        await typed(field, [24, 49, 18, 57]);
        world.language('ara');
        await world.run(20);
        await typed(field, [35]);
        await world.shifted(30);
        await typed(field, [20]);
        const before = field.text;
        await fixed(field);
        equal(field.text, before);
    },

    // LIN-3
    async click_without_reports() {
        const field = start(new Field({reports: false}));
        field.insert('rm -r old ');
        await typed(field);
        const before = field.text;
        world.click(3);
        await world.run(50);
        await fixed(field);
        equal(field.text, before);
    },
    async fix_after_a_click() {
        const field = start();
        await typed(field, [57]);
        world.click(1);
        await typed(field);
        await fixed(field);
        equal(field.text, ' مرحبا');
    },
    async click_while_erasing() {
        const field = start();
        await typed(field);
        field.delay = 200;
        await world.gesture();
        await world.run(250);
        world.click(0);
        await world.run();
        equal(field.text, 'مرحبا');
    },

    // LIN-4
    async backspace_just_after_the_gesture() {
        const field = start();
        await world.run(50);
        await world.tap(...WORD.slice(0, 4));
        await world.run(100);
        field.delay = 100;
        await world.tap(WORD[4]);
        await world.gesture();
        await world.run(3);
        world.key(BACKSPACE, true);
        await world.run(80);
        world.key(BACKSPACE, false);
        await world.run();
        equal(world.stuck.has(BACKSPACE), false, 'Backspace stuck down');
        equal(field.text, 'lvpf');
    },
    async fix_after_backspace_left_elsewhere() {
        const field = start();
        await typed(field);
        world.key(BACKSPACE, true);
        await world.run(20);
        world.focus(null);
        world.key(BACKSPACE, false);
        await world.run(20);
        world.focus(field);
        await typed(field, [57, ...WORD]);
        await fixed(field);
        equal(field.text, 'lvpf مرحبا');
    },

    // LIN-6
    async password_after_ibus_restarts() {
        const field = start(new Field({purpose: 8, reports: false}));
        // GNOME clears its own copy, and Mutter does not send it again.
        world.im._purpose = world.im._hints = 0;
        await typed(field);
        await fixed(field);
        equal(field.text, 'lvpfh');
    },
    async hidden_text() {
        const field = start(new Field({hints: 64, reports: false}));
        await typed(field);
        await fixed(field);
        equal(field.text, 'lvpfh');
    },

    async shortcut() {
        const field = start();
        await typed(field, NAME);
        await world.run();
        equal(field.text, '25/12/2026 ');
    },
    async shortcut_blind() {
        const field = start(new Field({reports: false}));
        await typed(field, NAME);
        await world.run();
        equal(field.text, '25/12/2026 ');
    },
    async shortcut_slow_report() {
        const field = start(new Field({delay: 100}));
        await typed(field, NAME);
        await world.run();
        equal(field.text, '25/12/2026 ');
    },
    async shortcut_then_typing() {
        const field = start();
        await world.run(50);
        for (const code of [...NAME, 30]) {
            world.key(code, true);
            world.key(code, false);
        }
        await world.run();
        equal(field.text, '25/12/2026 a');
    },
    async shortcut_arabic_layout() {
        const field = start();
        world.language('ara');
        await typed(field, NAME);
        await world.run();
        equal(field.text, '25/12/2026 ');
    },
    async shortcut_undo() {
        const field = start();
        await typed(field, NAME);
        await world.run();
        equal(field.text, '25/12/2026 ', 'before the undo');
        await fixed(field);
        equal(field.text, '=d ');
    },
    async shortcut_in_a_password() {
        const field = start(new Field({purpose: 8}));
        await typed(field, NAME);
        await world.run();
        equal(field.text, '=d ');
        equal(shortcuts.asked, 0, 'files read');
    },
    async shortcut_unreadable() {
        const field = start();
        shortcuts.text = '';
        await typed(field, NAME);
        await world.run();
        equal(field.text, '=d ');
        equal(shortcuts.asked, 1, 'files read');
        await typed(field, [30]);
        equal(field.text, '=d a');
    },
    async shortcut_space_unreported() {
        const field = start(new Field({app: 'libreoffice-writer', hidesSpace: true}));
        await typed(field, [30, 57, ...NAME]);
        await world.run();
        equal(field.text, 'a 25/12/2026 ');
        await fixed(field);
        equal(field.text, 'a =d ', 'undone');
    },
    // Elsewhere a missing space may mean the program kept the key for itself.
    async shortcut_space_missing_elsewhere() {
        const field = start(new Field({hidesSpace: true}));
        await typed(field, [30, 57, ...NAME]);
        await world.run();
        equal(field.text, 'a =d ');
    },
    async shortcut_long_undo() {
        const field = start();
        shortcuts.text = `d = ${'x'.repeat(400)}`;
        await typed(field, NAME);
        await world.run(2000);
        equal(field.text.length, 401, 'the expansion');
        world.serial = 1;
        await fixed(field);
        await world.run(3000);
        equal(field.text, '=d ');
    },
    async shortcut_long_undo_then_click() {
        const field = start();
        shortcuts.text = `d = ${'x'.repeat(400)}`;
        const before = 'a'.repeat(30);
        await typed(field, [...Array(30).fill(30), 57, ...NAME]);
        await world.run(2000);
        world.serial = 1;
        await world.gesture();
        await world.run(60);
        world.click(31);
        await world.run(3000);
        const kept = [...field.text].filter(c => c === 'a').length;
        if (kept < before.length - 20)
            throw new Error(`only ${kept} of the letters before the click are left`);
    },
    async shortcut_hard_space() {
        const field = start(new Field({hardSpace: true}));
        await typed(field, [30, 57, ...NAME]);
        await world.run();
        equal(field.text, 'a 25/12/2026 ');
        await fixed(field);
        equal(field.text, 'a =d ', 'undone');
    },
    // LibreOffice can keep the second of two spaces for itself.
    async second_space_kept_by_libreoffice() {
        const field = start(new Field({app: 'libreoffice-writer', oneSpace: true}));
        await typed(field, [30, 57, ...WORD, 57, 57]);
        await fixed(field);
        equal(field.text, 'a lvpfh ');
    },
    async shortcut_files() {
        const {readFile} = await import(`file://${staging}/shortcuts.js`);
        const at = name => `${staging}/${name}`;
        equal(readFile(at('missing')), null, 'missing');
        GLib.file_set_contents(at('good'), 'a = b');
        equal(readFile(at('good')), 'a = b', 'a file');
        GLib.file_set_contents(at('empty'), '');
        equal(readFile(at('empty')), '', 'an empty file');
        GLib.file_set_contents(at('binary'), new Uint8Array([0x61, 0xff]));
        equal(readFile(at('binary')), '', 'not UTF-8');
        GLib.file_set_contents(at('huge'), 'a'.repeat(1048577));
        equal(readFile(at('huge')), '', 'over 1 MB');
        GLib.mkdir_with_parents(at('folder'), 0o700);
        equal(readFile(at('folder')), '', 'a folder');
        GLib.spawn_sync(null, ['mkfifo', at('pipe')], null, GLib.SpawnFlags.SEARCH_PATH, null);
        equal(readFile(at('pipe')), '', 'a pipe');
        for (const name of ['good', 'empty', 'binary', 'huge', 'pipe'])
            GLib.unlink(at(name));
        GLib.rmdir(at('folder'));
    },

    // LIN-5
    async pause_survives_off_and_on() {
        newWorld();
        const extension = new Qallap();
        extension.newCore = (a, b) => new Core(wasm, a, b);
        extension.enable();
        world.icon.onPause();
        equal(world.icon.paused, true, 'paused');
        // GNOME does this when another extension is turned off.
        extension.disable();
        extension.enable();
        equal(world.icon.paused, true, 'paused after');
        extension.disable();
    },
    async unsupported_is_looked_for_again() {
        newWorld();
        const extension = new Qallap();
        extension.newCore = (a, b) => new Core(wasm, a, b);
        world.im.hasPreedit = undefined;
        extension.enable();
        equal(world.icon.stopped, 'unsupported', 'stopped');
        extension.disable();
        delete world.im.hasPreedit;
        extension.enable();
        equal(world.icon.stopped, null, 'stopped after');
        extension.disable();
    },
    async error_survives_off_and_on() {
        newWorld();
        const extension = new Qallap();
        let cores = 0;
        extension.newCore = (a, b) => {
            if (++cores === 1)
                throw new Error('broken');
            return new Core(wasm, a, b);
        };
        extension.enable();
        equal(world.icon.stopped, 'error', 'stopped');
        extension.disable();
        extension.enable();
        equal(cores, 1, 'tries');
        world.icon.onRestart();
        equal(world.icon.stopped, null, 'stopped after restarting');
        extension.disable();
    },
};

const wanted = ARGV.length ? ARGV : Object.keys(cases);
let failed = 0;
for (const name of wanted) {
    try {
        await cases[name]();
        print(`ok    ${name}`);
    } catch (error) {
        failed++;
        print(`FAIL  ${name}: ${error.message}`);
    }
}
for (const name of ['core.js', 'hook.js', 'extension.js', 'shortcuts.js', 'icon-stub.js'])
    GLib.unlink(`${staging}/${name}`);
GLib.rmdir(staging);
print(`${wanted.length - failed} of ${wanted.length} passed`);
System.exit(failed ? 1 : 0);
