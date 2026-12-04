#!/usr/bin/env bash
# Capturas del dock, la barra de capturas y la pantalla de bloqueo en cada estado del artboard «Dock,
# capturas y bloqueo» (shell/dock/dock-sheet.qml, shell/screenshot/screenshot-sheet.qml y
# shell/lock/lock-sheet.qml) con qml6 offscreen: no necesita niri, food ni la sesión, nunca captura,
# nunca bloquea y nunca comprueba una contraseña.
#
#   tools/dock-lock-sheet.sh <carpeta> [es|en|en-XA]
#
# Todas en el lienzo del artboard (1440 × 800) y en el mismo lugar que en el artboard, para recortar
# las dos imágenes igual al compararlas. lock-full.png es la pantalla de bloqueo a 1920 × 1080.
set -euo pipefail

root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
out="${1:?uso: tools/dock-lock-sheet.sh <carpeta> [idioma]}"
lang="${2:-es}"
mkdir -p "$out"
out="$(cd "$out" && pwd)"
qml="$(command -v qml6 || echo /usr/lib/qt6/bin/qml)"

shot() { # shot <hoja> <nombre> [--SHEET_…=…]
    local sheet="$1" name="$2"
    shift 2
    QT_QPA_PLATFORM=offscreen QT_FORCE_STDERR_LOGGING=1 timeout 60 "$qml" "$root/shell/$sheet" -- "--STYLE=${FOO_STYLE:-material}" \
        "--SHEET_OUT=$out/$name.png" "--SHEET_LANG=$lang" "$@" 2>&1 | grep -E 'SHEET_DONE|rror|arning' || true
}

shot dock/dock-sheet.qml dock-normal --SHEET_STATE=normal
shot dock/dock-sheet.qml dock-hover --SHEET_STATE=hover
shot dock/dock-sheet.qml dock-hidden --SHEET_STATE=hidden
shot dock/dock-sheet.qml dock-size-64 --SHEET_STATE=normal --SHEET_SIZE=64
shot dock/dock-sheet.qml dock-menu --SHEET_STATE=menu

shot screenshot/screenshot-sheet.qml shot-selector
shot screenshot/screenshot-sheet.qml shot-selector-window --SHEET_MODE=window --SHEET_DELAY=3 --SHEET_OUTPUT=copy
shot screenshot/screenshot-sheet.qml shot-hover --SHEET_HOVER=shoot
shot screenshot/screenshot-sheet.qml shot-focus --SHEET_FOCUS=yes
shot screenshot/screenshot-sheet.qml shot-done --SHEET_TOAST=yes
shot screenshot/screenshot-sheet.qml shot-done-delay --SHEET_TOAST=yes --SHEET_DELAY=3 --SHEET_MODE=screen

shot lock/lock-sheet.qml lock-clock --SHEET_STATE=clock
shot lock/lock-sheet.qml lock-typing --SHEET_STATE=typing
shot lock/lock-sheet.qml lock-wrong --SHEET_STATE=wrong
shot lock/lock-sheet.qml lock-full --SHEET_STATE=clock --SHEET_FULL=yes
