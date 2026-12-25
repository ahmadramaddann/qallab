import {Extension} from 'resource:///org/gnome/shell/extensions/extension.js';
import * as Main from 'resource:///org/gnome/shell/ui/main.js';
import {getInputSourceManager} from 'resource:///org/gnome/shell/ui/status/keyboard.js';

import {Core} from './core.js';
import {Hook} from './hook.js';
import {Icon} from './icon.js';
import {lookUp} from './shortcuts.js';

export default class Qallap extends Extension {
    newCore(a, b) {
        return new Core(`${this.path}/qallap.wasm`, a, b);
    }

    enable() {
        // Turning off and on must neither end a pause nor try again after an
        // error.
        this._paused ??= false;
        this._stopped ??= null;
        this._hook = null;
        this._pair = '';

        this._icon = new Icon(() => this._hook?.togglePause(), () => this._restart());
        Main.panel.addToStatusArea(this.uuid, this._icon);
        this._sources = getInputSourceManager();
        this._signals = [
            this._sources.connect('sources-changed', () => this._start()),
            this._sources.connect('current-source-changed', () => this._showLayout()),
        ];
        this._showLayout();
        this._start();
    }

    disable() {
        for (const id of this._signals)
            this._sources.disconnect(id);
        this._signals = null;
        this._sources = null;
        this._stop();
        this._icon.destroy();
        this._icon = null;
        // _paused and _stopped are kept: GNOME turns extensions off and on by
        // itself, at the lock screen and when another one is turned off.
    }

    /** Tries again after an error, when asked to from the menu. */
    _restart() {
        this._stopped = null;
        this._start();
    }

    _showLayout() {
        this._icon.showLayout(this._sources.currentSource?.id);
    }

    _showState() {
        this._icon.showState(this._paused, this._stopped);
    }

    /** Runs with Arabic and the first English layout the user has. */
    _start() {
        if (this._stopped !== 'error')
            this._startWith(this._findPair());
        this._showState();
    }

    _findPair() {
        const ids = Object.values(this._sources.inputSources)
            .filter(source => source.type === 'xkb').map(source => source.id);
        const latin = ids.find(id => id === 'us' || id === 'gb');
        return latin && ids.includes('ara') ? latin : null;
    }

    _startWith(latin) {
        if (latin && latin === this._pair)
            return;
        this._stop();
        this._stopped = latin ? null : 'layouts';
        if (!latin)
            return;
        if (!Hook.supported()) {
            this._stopped = 'unsupported';
            return;
        }
        try {
            const hook = new Hook(this.newCore(latin, 'ara'), {
                lookUp,
                onPaused: paused => {
                    this._paused = paused;
                    this._showState();
                },
                onError: () => {
                    this._hook = null;
                    this._stopped = 'error';
                    this._showState();
                },
            });
            this._hook = hook;
            hook.enable();
            this._pair = latin;
            if (this._paused)
                hook.togglePause();
        } catch (error) {
            console.warn(`Qallap did not start: ${error?.name} at ${error?.lineNumber}`);
            this._stop();
            this._stopped = 'error';
        }
    }

    _stop() {
        this._hook?.disable();
        this._hook = null;
        this._pair = '';
    }
}
