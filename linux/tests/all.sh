#!/bin/bash
# Builds the extension and tests it in several programs, each in a hidden
# session of its own, one after another: several at once slow each other down
# and change the timing. TOGETHER=1 does run them at once, for tests of the
# rules or of a busy computer.
#   all.sh DIR PROGRAM[,PROGRAM...] [TEST...]
set -euo pipefail
here=$(dirname "$(readlink -f "$0")")
mkdir -p "$1"
dir=$(cd "$1" && pwd)
IFS=, read -ra programs <<<"$2"
shift 2
"$here/../build.sh" >/dev/null 2>"$dir/build.log" || { cat "$dir/build.log"; exit 1; }

one() {
    local program=$1 root=$dir/$1 result=0
    shift
    rm -f "$root/bus" "$root/stop"
    "$here/session.sh" "$root" >"$root.log" 2>&1 &
    local session=$!
    for _ in $(seq 200); do
        [[ -s $root/bus ]] && gdbus call --address "$(cat "$root/bus")" -d org.gnome.Shell \
            -o /org/gnome/Shell -m org.gnome.Shell.Eval 'Main.layoutManager._startingUp' \
            2>/dev/null | grep -q false && break
        sleep 0.1
    done
    "${RUN:-$here/run.py}" "$root" "$program" "$@" >"$dir/$program.out" 2>&1 || result=1
    touch "$root/stop"
    wait "$session" || true
    return $result
}

jobs=()
for program in "${programs[@]}"; do
    one "$program" "$@" &
    jobs+=($!)
    [[ ${TOGETHER:-} ]] || wait $! || true
done
failed=0
for i in "${!jobs[@]}"; do
    wait "${jobs[$i]}" || failed=1
    echo "== ${programs[$i]}"
    cat "$dir/${programs[$i]}.out"
done
exit $failed
