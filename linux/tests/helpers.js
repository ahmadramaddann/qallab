// Helpers evaluated inside the hidden test shell only.
(() => {
    const {Clutter, GLib} = imports.gi;
    const seat = Clutter.get_default_backend().get_default_seat();
    const kbd = seat.create_virtual_device(Clutter.InputDeviceType.KEYBOARD_DEVICE);
    const ptr = seat.create_virtual_device(Clutter.InputDeviceType.POINTER_DEVICE);
    const now = () => GLib.get_monotonic_time();
    const sources = () => Main.inputMethod._inputSourceManager;

    global.q = {
        key(code, down) {
            kbd.notify_key(now(), code,
                down ? Clutter.KeyState.PRESSED : Clutter.KeyState.RELEASED);
        },
        taps(codes) {
            for (const code of codes) {
                this.key(code, true);
                this.key(code, false);
            }
        },
        // The same two routes GNOME's on-screen keyboard uses.
        type(text) {
            if (Main.inputMethod.currentFocus) {
                Main.inputMethod.commit(text);
                return 'commit';
            }
            for (const ch of text) {
                const keyval = Clutter.unicode_to_keysym(ch.codePointAt(0));
                kbd.notify_keyval(now(), keyval, Clutter.KeyState.PRESSED);
                kbd.notify_keyval(now(), keyval, Clutter.KeyState.RELEASED);
            }
            return 'keyval';
        },
        source(id) {
            Object.values(sources().inputSources).find(s => s.id === id).activate(true);
        },
        click(x, y) {
            ptr.notify_absolute_motion(now(), x, y);
            ptr.notify_button(now(), Clutter.BUTTON_PRIMARY, Clutter.ButtonState.PRESSED);
            ptr.notify_button(now(), Clutter.BUTTON_PRIMARY, Clutter.ButtonState.RELEASED);
        },
        spawn(cmd) {
            GLib.spawn_command_line_async(`env WAYLAND_DISPLAY=qallap-test ${cmd}`);
        },
        state() {
            const im = Main.inputMethod;
            const w = global.display.focus_window;
            return {
                im: !!im.currentFocus,
                purpose: im._purpose,
                around: im.getSurroundingText?.() ?? [null, 0, 0],
                cursor: im._cursorRect ?? null,
                app: w ? w.get_wm_class() : null,
                title: w ? w.get_title() : null,
                source: sources().currentSource.id,
            };
        },
    };
    return 'ready';
})()
