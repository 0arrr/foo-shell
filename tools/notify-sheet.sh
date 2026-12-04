#!/usr/bin/env bash
# Capturas de las notificaciones y el OSD del diseño en cada estado del artboard «NotifyOSD»
# (shell/notifications/notify-sheet.qml) con qml6 offscreen: no necesita niri, food ni la sesión, y
# nunca ejecuta una acción.
#
#   tools/notify-sheet.sh <carpeta> [idioma] [estados…]
#   NOTIFY_IMAGE=<png> cambia la imagen del estado «image».
set -euo pipefail

root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
out="${1:?uso: tools/notify-sheet.sh <carpeta> [idioma] [estados…]}"
lang="${2:-es}"
shift $(( $# >= 2 ? 2 : 1 ))
states=("$@")
[ ${#states[@]} -gt 0 ] || states=(default normal actions progress image critical grouped top-center \
    center center-empty dnd osd-volume osd-bright osd-mic osd-layout osd-caps)
mkdir -p "$out"
out="$(cd "$out" && pwd)"
qml="$(command -v qml6 || echo /usr/lib/qt6/bin/qml)"

for state in "${states[@]}"; do
    QT_QPA_PLATFORM=offscreen QT_FORCE_STDERR_LOGGING=1 timeout 60 "$qml" "$root/shell/notifications/notify-sheet.qml" -- "--STYLE=${FOO_STYLE:-material}" \
        "--NOTIFY_OUT=$out/notify-$state.png" "--NOTIFY_STATE=$state" "--NOTIFY_LANG=$lang" "--NOTIFY_ROOT=$root" "--NOTIFY_IMAGE=${NOTIFY_IMAGE:-}" \
        2>&1 | grep -E 'NOTIFY_DONE|rror|arning' || true
done
