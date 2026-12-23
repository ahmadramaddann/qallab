import {Extension} from 'resource:///org/gnome/shell/extensions/extension.js';

import {Core} from './core.js';

export default class Qallap extends Extension {
    newCore(a, b) {
        return new Core(`${this.path}/qallap.wasm`, a, b);
    }

    enable() {
        this._core = this.newCore('us', 'ara');
    }

    disable() {
        this._core = null;
    }
}
