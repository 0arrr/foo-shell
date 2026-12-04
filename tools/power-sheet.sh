#!/usr/bin/env bash
# Capturas del menú de energía en cada fase (shell/power/sheet.qml) con qml6 offscreen: no necesita
# niri, food ni la sesión, y nunca ejecuta una acción.
#
#   tools/power-sheet.sh <carpeta> [es|en|en-XA]
#
# Deja power-menu.png, power-menu-no-hibernate.png, power-confirm-reboot.png, power-confirm-off.png y
# power-running-off.png.
set -euo pipefail

root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
out="${1:?uso: tools/power-sheet.sh <carpeta> [idioma]}"
lang="${2:-es}"
mkdir -p "$out"
out="$(cd "$out" && pwd)"
qml="$(command -v qml6 || echo /usr/lib/qt6/bin/qml)"

shot() { # shot <nombre> <fase> <acción> [hibernar: yes|no]
    QT_QPA_PLATFORM=offscreen QT_FORCE_STDERR_LOGGING=1 timeout 60 "$qml" "$root/shell/power/sheet.qml" -- "--STYLE=${FOO_STYLE:-material}" \
        "--POWER_OUT=$out/$1.png" "--POWER_PHASE=$2" "--POWER_ACTION=$3" "--POWER_HIBERNATE=${4:-yes}" \
        "--POWER_LANG=$lang" 2>&1 | grep -E 'POWER_DONE|ACT|rror|arning' || true
}
shot power-menu menu -1
shot power-menu-no-hibernate menu -1 no
shot power-confirm-reboot confirm 4
shot power-confirm-off confirm 5
shot power-running-off running 5
