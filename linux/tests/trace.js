// Keeps a timeline of one fix, for finding out why a test fails. Test text only.
(() => {
    const {GLib} = imports.gi;
    const im = Main.inputMethod, proto = Object.getPrototypeOf(im);
    const hook = Main.extensionManager.lookup('qallap@ahmadramaddann.github.io').stateObj._hook;
    const t = global.trace = [];
    const add = (...what) => { t.push([Math.round(GLib.get_monotonic_time() / 100) / 10, ...what]); if (t.length > 400) t.shift(); };
    im.connect('surrounding-text-set', () => { const [a, c, n] = im.getSurroundingText(); add('set', a?.slice(-40) ?? null, c, n, a?.length ?? 0); });
    for (const name of ['vfunc_reset', 'vfunc_focus_in', 'vfunc_focus_out', 'commit']) {
        const o = proto[name]; proto[name] = function (...a) { add(name, typeof a[0] === 'string' ? a[0] : ''); return o.apply(this, a); };
    }
    const notify = im.notify_key_event;
    im.notify_key_event = function (e, h) { add('notify', e.get_key_code() - 8, e.type(), h); return notify.call(this, e, h); };
    for (const name of ['_replace', '_interrupt', '_startReplay', '_switchLayout']) {
        const o = hook[name]; hook[name] = function (...a) { add(name, a[0]?.was ?? '', a[0]?.text ?? ''); return o.apply(this, a); };
    }
    for (const why of ['refused', 'abandoned']) {
        let n = hook.stats[why]; Object.defineProperty(hook.stats, why, {enumerable: true, get: () => n, set: v => { n = v; add(why, 'own', hook._own, 'pending', hook._pending); }});
    }
    return 'tracing';
})()
