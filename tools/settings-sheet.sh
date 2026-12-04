#!/usr/bin/env bash
# Capturas de la ventana de ajustes del diseño en cada página del artboard «Configuración»
# (shell/settings/settings-sheet.qml) con qml6 offscreen: no necesita niri, food ni la sesión, y nunca
# ejecuta una acción.
#
#   tools/settings-sheet.sh <carpeta> [idioma] [páginas…]
set -euo pipefail

root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
out="${1:?uso: tools/settings-sheet.sh <carpeta> [idioma] [páginas…]}"
lang="${2:-es}"
shift $(( $# >= 2 ? 2 : 1 ))
pages=("$@")
[ ${#pages[@]} -gt 0 ] || pages=(bar display theme wallpaper dock network bluetooth sound notifications launcher power lock keys about)
mkdir -p "$out"
out="$(cd "$out" && pwd)"
qml="$(command -v qml6 || echo /usr/lib/qt6/bin/qml)"

for page in "${pages[@]}"; do
    QT_QPA_PLATFORM=offscreen QT_FORCE_STDERR_LOGGING=1 timeout 60 "$qml" "$root/shell/settings/settings-sheet.qml" -- "--STYLE=${FOO_STYLE:-material}" \
        "--SETTINGS_OUT=$out/settings-$page.png" "--SETTINGS_PAGE=$page" "--SETTINGS_LANG=$lang" \
        "--SETTINGS_HEIGHT=${SETTINGS_HEIGHT:-800}" 2>&1 | grep -E 'SETTINGS_DONE|rror|arning' || true
done
