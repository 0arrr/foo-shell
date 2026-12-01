#!/usr/bin/env bash
# La hoja de pruebas de los íconos de trazo (shell/icons-sheet.qml) con qml6 en modo offscreen: no
# necesita niri, food ni la sesión.
#
#   tools/icon-sheet.sh <carpeta>      deja <carpeta>/icons-sheet.png
set -euo pipefail

root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
out="${1:?uso: tools/icon-sheet.sh <carpeta>}"
mkdir -p "$out"
out="$(cd "$out" && pwd)"
qml="$(command -v qml6 || echo /usr/lib/qt6/bin/qml)"
QT_QPA_PLATFORM=offscreen QT_FORCE_STDERR_LOGGING=1 timeout 120 "$qml" "$root/shell/icons-sheet.qml" \
    -- "--ICONS_OUT=$out/icons-sheet.png" 2>&1 | grep -E 'ICONS_DONE|rror|arning' || true
