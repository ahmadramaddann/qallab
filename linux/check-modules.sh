#!/bin/bash
# Fails if the extension could reach a network, start another program or write a
# file.
#   check-modules.sh [DIRECTORY]
set -euo pipefail
dir=${1:-$(dirname "$0")/extension}
allowed='^(\./[a-z]+\.js|gi://(Clutter|GLib|GObject|St)|resource:///org/gnome/shell/(extensions/extension|ui/main|ui/panelMenu|ui/popupMenu|ui/status/keyboard|misc/keyboardManager)\.js)$'
bad=0
compgen -G "$dir/*.js" >/dev/null || { echo "no extension in $dir" >&2; exit 1; }

# Every module named after `from` or a bare `import`, wherever the line breaks.
while read -r module; do
    if [[ ! $module =~ $allowed ]]; then
        echo "module not allowed: $module" >&2
        bad=1
    fi
done < <(cat "$dir"/*.js | tr '\n' ' ' | grep -oP "\b(from|import)\s*['\"]\K[^'\"]+")

if grep -nE '\bimports\b|\bimport *\(|[Ss]pawn|[Ll]aunch|\bGio\b|Soup|Subprocess|file_set_contents|\beval\b|Function *\(' "$dir"/*.js; then
    echo "the lines above use something the extension must not" >&2
    bad=1
fi
exit $bad
