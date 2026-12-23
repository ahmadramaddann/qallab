import {Extension} from 'resource:///org/gnome/shell/extensions/extension.js';
import {getInputSourceManager} from 'resource:///org/gnome/shell/ui/status/keyboard.js';

import {Core} from './core.js';
import {Hook} from './hook.js';

export default class Qallap extends Extension {
    newCore(a, b) {
        return new Core(`${this.path}/qallap.wasm`, a, b);
    }

    enable() {
        this._hook = null;
        this._pair = '';
        this._sources = getInputSourceManager();
        this._sourcesId = this._sources.connect('sources-changed', () => this._start());
        this._start();
    }

    disable() {
        this._sources.disconnect(this._sourcesId);
        this._sources = null;
        this._stop();
    }

    /** Runs with Arabic and the first English layout the user has. */
    _start() {
        const ids = Object.values(this._sources.inputSources)
            .filter(source => source.type === 'xkb').map(source => source.id);
        const latin = ids.find(id => id === 'us' || id === 'gb');
        const pair = latin && ids.includes('ara') ? latin : '';
        if (pair === this._pair)
            return;
        this._stop();
        this._pair = pair;
        if (!pair)
            return;
        this._hook = new Hook(this.newCore(pair, 'ara'), {
            onPaused: () => {},
            onError: () => {},
        });
        this._hook.enable();
    }

    _stop() {
        this._hook?.disable();
        this._hook = null;
        this._pair = '';
    }
}
