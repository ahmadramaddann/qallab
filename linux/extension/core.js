// Loads core's WebAssembly and turns its answers into objects. The form of a
// job is described in crates/wasm/src/door.rs.
import GLib from 'gi://GLib';

const LAYOUTS = {us: 1, gb: 2, ara: 3};

/** The number core knows a layout by, or 0. */
export function layoutNumber(id) {
    return LAYOUTS[id] ?? 0;
}

export class Core {
    constructor(path, a, b) {
        const [, bytes] = GLib.file_get_contents(path);
        const module = new WebAssembly.Module(bytes);
        this._wasm = new WebAssembly.Instance(module, {}).exports;
        this._decoder = new TextDecoder();
        this._encoder = new TextEncoder();
        if (!this._wasm.qallap_new(layoutNumber(a), layoutNumber(b)))
            throw new Error('unknown layouts');
    }

    /** verdict: 0 pass the key on, 1 hold it, 2 type the job's text instead. */
    key(code, down, caps, ms, origin, layout) {
        const verdict = this._wasm.qallap_key(code, down, caps, ms, origin, layout);
        return {verdict, job: this._job()};
    }

    /** kind: 0 ordinary, 1 password, 2 terminal. */
    field(kind) {
        this._wasm.qallap_field(kind);
    }

    interrupt(ms) {
        this._wasm.qallap_interrupt(ms);
        return this._job();
    }

    tick(ms) {
        this._wasm.qallap_tick(ms);
        return this._job();
    }

    done(ticket, ms) {
        this._wasm.qallap_done(ticket, ms);
        return this._job();
    }

    abandon(ticket, ms) {
        this._wasm.qallap_abandon(ticket, ms);
        return this._job();
    }

    /** The text selected when job `ticket` asked for it, or nothing. */
    selection(ticket, text, ms) {
        this._give(text);
        this._wasm.qallap_selection(ticket, ms);
        return this._job();
    }

    /** The shortcuts file, or null if there is none, asked for by job `ticket`. */
    lookup(ticket, text, {year, month, day, hour, minute}, ms) {
        this._give(text ?? '');
        this._wasm.qallap_lookup(ticket, text === null ? 0 : 1,
            year, month, day, hour, minute, ms);
        return this._job();
    }

    /** Hands text to the next call that reads it. */
    _give(text) {
        const bytes = this._encoder.encode(text);
        const at = this._wasm.qallap_text(bytes.length);
        // A new view each time: the memory moves when it grows.
        new Uint8Array(this._wasm.memory.buffer, at, bytes.length).set(bytes);
    }

    releaseAll() {
        this._wasm.qallap_release_all();
    }

    /** Returns whether Qallap is now paused, and the held keys to send on. */
    togglePause(ms) {
        const paused = this._wasm.qallap_toggle_pause(ms) !== 0;
        return {paused, job: this._job()};
    }

    live() {
        return this._wasm.qallap_live();
    }

    busy() {
        return this._wasm.qallap_busy() !== 0;
    }

    _job() {
        const length = this._wasm.qallap_out_len();
        if (length === 0)
            return null;
        // A new view each time: the memory moves when it grows.
        const view = new DataView(this._wasm.memory.buffer, this._wasm.qallap_out(), length);
        const word = i => view.getUint32(i * 4, true);
        const text = (from, bytes) => this._decoder.decode(
            new Uint8Array(view.buffer, view.byteOffset + from, bytes));
        const ticket = word(1);
        switch (word(0)) {
        case 1:
            return {
                kind: 'replace', ticket, erase: word(2), layout: word(3),
                was: text(24, word(4)), text: text(24 + word(4), word(5)),
            };
        case 2: {
            const keys = [];
            for (let i = 0; i < word(2); i++)
                keys.push({code: word(3 + i) & 0xffff, down: word(3 + i) >>> 16 === 1});
            return {kind: 'replay', ticket, keys};
        }
        case 3:
            return {kind: 'paused', paused: word(2) === 1};
        case 4:
            return {kind: 'commit', text: text(12, word(2))};
        case 5:
            return {kind: 'select', ticket};
        case 6:
            return {kind: 'lookup', ticket};
        default:
            throw new Error('unknown job');
        }
    }
}
