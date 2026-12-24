#!/bin/bash
# Starts a hidden GNOME session with its own settings and D-Bus, so tests never
# touch the desktop in use, with the built extension installed.
#   session.sh DIR    DIR is a scratch directory; runs until DIR/stop appears.
# --unsafe-mode lets the tests run JavaScript inside this hidden shell only.
set -euo pipefail
uuid=qallap@ahmadramaddann.github.io
here=$(dirname "$(readlink -f "$0")")
root=$(mkdir -p "$1" && cd "$1" && pwd)

if [[ ${2:-} != inner ]]; then
    rm -f "$root/stop" "$root/bus"
    mkdir -p "$root"/{home,config,data,cache,state,run}
    chmod 700 "$root/run"
    target=$root/data/gnome-shell/extensions/$uuid
    mkdir -p "$target"
    unzip -qo "$here/../../dist/$uuid.zip" -d "$target"
    exec env -i PATH=/usr/bin:/bin:/snap/bin LANG=en_US.UTF-8 USER="$USER" \
        HOME="$root/home" XDG_CONFIG_HOME="$root/config" XDG_DATA_HOME="$root/data" \
        XDG_CACHE_HOME="$root/cache" XDG_STATE_HOME="$root/state" \
        XDG_RUNTIME_DIR="$root/run" XDG_CURRENT_DESKTOP=ubuntu:GNOME \
        XDG_SESSION_TYPE=wayland \
        dbus-run-session -- "$(readlink -f "$0")" "$root" inner
fi

gsettings set org.gnome.desktop.input-sources sources "[('xkb','us'),('xkb','ara')]"
gsettings set org.gnome.desktop.interface toolkit-accessibility true
gsettings set org.gnome.desktop.interface enable-animations false
gsettings set org.gnome.shell welcome-dialog-last-shown-version '99'
gsettings set org.gnome.shell enabled-extensions "['$uuid']"
printf '%s\n' "$DBUS_SESSION_BUS_ADDRESS" >"$root/bus"

gnome-shell --headless --no-x11 --unsafe-mode --virtual-monitor 1280x800 \
    --wayland-display qallap-test >"$root/shell.log" 2>&1 &
shell=$!
# Some programs outlive the session. Everything started in it, and nothing
# else, has its XDG_RUNTIME_DIR.
finish() {
    kill "$shell" 2>/dev/null
    # A shell caught in a loop does not answer that.
    timeout 5 tail --pid="$shell" -f /dev/null || kill -9 "$shell"
    local process pid
    for process in /proc/[0-9]*; do
        pid=${process#/proc/}
        [[ $pid != "$$" && $pid != "$PPID" && $pid != "$BASHPID" ]] || continue
        if tr '\0' '\n' <"$process/environ" 2>/dev/null | grep -qxF "XDG_RUNTIME_DIR=$root/run"; then
            kill "$pid" 2>/dev/null
        fi
    done
    return 0
}
trap 'set +e; finish 2>/dev/null' EXIT

while [[ ! -e $root/stop ]] && kill -0 "$shell" 2>/dev/null; do
    sleep 0.2
done
