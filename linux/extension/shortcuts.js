// Reads the user's shortcuts file for core to understand. Nothing is written.
import GLib from 'gi://GLib';

const MAX_BYTES = 1024 * 1024;

/**
 * The text of a file: null if there is nothing there, and '' if what is there
 * cannot be used (not a regular file, too long, unreadable or not UTF-8).
 */
export function readFile(path) {
    if (!GLib.file_test(path, GLib.FileTest.EXISTS))
        return null;
    // Anything else, a pipe above all, could hold the desktop up.
    if (!GLib.file_test(path, GLib.FileTest.IS_REGULAR))
        return '';
    try {
        // Says how long the file is before any of it is read. The mapping is
        // never looked into: a file cut short under it would end GNOME Shell.
        const length = GLib.MappedFile.new(path, false).get_length();
        if (length === 0 || length > MAX_BYTES)
            return '';
        const [, bytes] = GLib.file_get_contents(path);
        return new TextDecoder('utf-8', {fatal: true}).decode(bytes);
    } catch {
        return '';
    }
}

/** What core asks for when `=name` may have been typed. */
export function lookUp() {
    const path = GLib.build_filenamev([GLib.get_user_config_dir(), 'qallap', 'shortcuts.txt']);
    const now = GLib.DateTime.new_now_local();
    return {
        text: readFile(path),
        time: {
            year: now.get_year(),
            month: now.get_month(),
            day: now.get_day_of_month(),
            hour: now.get_hour(),
            minute: now.get_minute(),
        },
    };
}
