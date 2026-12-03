#!/usr/bin/env bash
# Capturas del inicio de sesión de foo (tema de SDDM, sddm/foo/Main.qml) con qml6 offscreen y un SDDM
# de mentira (sddm/greeter-sheet.qml): no necesita SDDM, niri ni la sesión, y nunca inicia sesión ni
# apaga nada. El idioma sale del entorno, como en SDDM (LANGUAGE).
#
#   tools/greeter-sheet.sh <carpeta> [idioma] [estados…]
#   estados: chosen typing error ok busy users sessions confirm (todos si no se dice)
#   GREETER_BG=<imagen, GIF o video> usa ese fondo (GREETER_BG_KIND=image|animated|video, GREETER_BG_FIT=fill|fit|
#   stretch|center); GREETER_ANIMATIONS=false deja quietas las luces; GREETER_FOODIE=true prende a Robotín.
set -euo pipefail

root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
out="${1:?uso: tools/greeter-sheet.sh <carpeta> [idioma] [estados…]}"
lang="${2:-es}"
shift $(( $# >= 2 ? 2 : 1 ))
states=("$@")
[ ${#states[@]} -gt 0 ] || states=(chosen typing error ok busy users sessions confirm)
mkdir -p "$out"
out="$(cd "$out" && pwd)"
qml="$(command -v qml6 || echo /usr/lib/qt6/bin/qml)"
suffix=""
[ "$lang" = es ] || suffix="-$lang"

for state in "${states[@]}"; do
    LANGUAGE="$lang" LANG="${lang/-/_}.UTF-8" QT_QPA_PLATFORM=offscreen QT_FORCE_STDERR_LOGGING=1 \
        timeout 60 "$qml" "$root/sddm/greeter-sheet.qml" -- \
        "--GREETER_OUT=$out/greeter-$state$suffix.png" "--GREETER_STATE=$state" \
        "--GREETER_BG=${GREETER_BG:-}" "--GREETER_BG_KIND=${GREETER_BG_KIND:-image}" "--GREETER_BG_FIT=${GREETER_BG_FIT:-fill}" \
        "--GREETER_ANIMATIONS=${GREETER_ANIMATIONS:-true}" "--GREETER_FOODIE=${GREETER_FOODIE:-false}" 2>&1 \
        | grep -E 'GREETER_|rror|arning' || true
done
