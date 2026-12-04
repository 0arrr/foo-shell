#!/usr/bin/env bash
# Capturas del lanzador en cada estado de los artboards «Launcher» y «LauncherInstall»
# (shell/launcher/launcher-sheet.qml) con qml6 offscreen: no necesita niri, food ni la sesión, y nunca
# ejecuta una acción (ni instala nada: la instalación es de mentira).
#
#   tools/launcher-sheet.sh <carpeta> [idioma] [estados…]
#
# Estados: apps, search, emoji, packages (artboard «Launcher», 880×640); install, waiting, auth,
# auth-error, working, done, failed, clipboard («LauncherInstall», 880×760); extras (con
# launcher.extras). Deja launcher-<estado>.png.
set -euo pipefail

root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
out="${1:?uso: tools/launcher-sheet.sh <carpeta> [idioma] [estados…]}"
lang="${2:-es}"
shift $(( $# >= 2 ? 2 : 1 ))
states=("$@")
[ ${#states[@]} -gt 0 ] || states=(apps search emoji packages install waiting auth auth-error working done failed clipboard extras menu)
mkdir -p "$out"
out="$(cd "$out" && pwd)"
qml="$(command -v qml6 || echo /usr/lib/qt6/bin/qml)"

for state in "${states[@]}"; do
    QT_QPA_PLATFORM=offscreen QT_FORCE_STDERR_LOGGING=1 timeout 60 "$qml" "$root/shell/launcher/launcher-sheet.qml" -- "--STYLE=${FOO_STYLE:-material}" \
        "--LAUNCHER_OUT=$out/launcher-$state.png" "--LAUNCHER_STATE=$state" "--LAUNCHER_LANG=$lang" \
        2>&1 | grep -E 'LAUNCHER_DONE|rror|arning' || true
done
