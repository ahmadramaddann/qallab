#!/bin/bash
# Builds the extension, starts a hidden session, runs the tests, ends the session.
#   all.sh DIR [TEST...]
set -euo pipefail
here=$(dirname "$(readlink -f "$0")")
root=$1
shift
"$here/../build.sh" >/dev/null
rm -f "$root/bus" "$root/stop"
"$here/session.sh" "$root" >"$root.log" 2>&1 &
session=$!
trap 'touch "$root/stop"; wait "$session" || true' EXIT
for _ in $(seq 100); do
    [[ -s $root/bus ]] && gdbus call --address "$(cat "$root/bus")" -d org.gnome.Shell \
        -o /org/gnome/Shell -m org.gnome.Shell.Eval 'Main.layoutManager._startingUp' \
        2>/dev/null | grep -q false && break
    sleep 0.1
done
"$here/run.py" "$root" "$@"
