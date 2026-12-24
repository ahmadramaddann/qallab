// The letter in the top bar and its menu.
import Clutter from 'gi://Clutter';
import GLib from 'gi://GLib';
import GObject from 'gi://GObject';
import St from 'gi://St';

import * as PanelMenu from 'resource:///org/gnome/shell/ui/panelMenu.js';
import * as PopupMenu from 'resource:///org/gnome/shell/ui/popupMenu.js';

// Arabic, then English.
const TEXT = {
    pause: ['إيقاف مؤقت', 'Pause'],
    layouts: [
        'يعمل قلّاب مع العربية والإنجليزية (الأمريكية أو البريطانية) فقط. أضفهما من إعدادات لوحة المفاتيح.',
        'Qallap needs Arabic and English (US or UK). Add them in Keyboard settings.',
    ],
    error: [
        'توقف قلّاب بسبب خطأ.',
        'Qallap stopped after an error.',
    ],
    restart: ['أعد التشغيل', 'Restart'],
    unsupported: [
        'هذا الإصدار من GNOME غير مدعوم.',
        'This version of GNOME is not supported.',
    ],
};

function text(name) {
    return TEXT[name][GLib.get_language_names()[0].startsWith('ar') ? 0 : 1];
}

export const Icon = GObject.registerClass(
class QallapIcon extends PanelMenu.Button {
    _init(onPause, onRestart) {
        super._init(0.5, 'Qallap');
        this._letter = new St.Label({text: 'Q', y_align: Clutter.ActorAlign.CENTER});
        this.add_child(this._letter);

        this._switch = new PopupMenu.PopupSwitchMenuItem(text('pause'), false);
        this._paused = false;
        // Also said when showState moves the switch, which asks for nothing.
        this._switch.connect('toggled', (_, state) => {
            if (state !== this._paused)
                onPause();
        });
        this.menu.addMenuItem(this._switch);

        this._status = new PopupMenu.PopupMenuItem('', {reactive: false});
        this._status.visible = false;
        this.menu.addMenuItem(this._status);

        this._restart = new PopupMenu.PopupMenuItem(text('restart'));
        this._restart.visible = false;
        this._restart.connect('activate', () => onRestart());
        this.menu.addMenuItem(this._restart);
    }

    /** The language being typed; any other layout leaves the letter as it is. */
    showLayout(id) {
        if (id === 'ara')
            this._letter.text = 'ق';
        else if (id === 'us' || id === 'gb')
            this._letter.text = 'Q';
    }

    /** stopped: why Qallap is not running, one of the names above, or null. */
    showState(paused, stopped) {
        this._letter.opacity = paused || stopped ? 100 : 255;
        this._paused = paused;
        this._switch.setToggleState(paused);
        this._switch.visible = !stopped;
        this._status.visible = !!stopped;
        this._status.label.text = stopped ? text(stopped) : '';
        this._restart.visible = stopped === 'error';
    }
});
