#!/usr/bin/env bash
# Capturas y videos de los foodies con qml6 en modo offscreen: no necesita niri, food ni la sesión.
#
#   tools/foodie-capture.sh sheet  <carpeta>                 una imagen con las 8 especies × 13 estados
#   tools/foodie-capture.sh video  <carpeta> [estado|cycle] [segundos]
#                                                            un video (mp4 y gif) con las 8 especies
#   tools/foodie-capture.sh demo   <carpeta> [es|en|en-XA] [segundos]
#                                                            la demo de la barra, el panel y el dock
#   tools/foodie-capture.sh demo-shot <carpeta> [es|en|en-XA] <segundo>
#                                                            una captura de la demo en ese momento
#   tools/foodie-capture.sh pets <carpeta> [estados…]       el artboard «m3-pets» rehecho con los
#                                                            componentes (pets-<estado>.png, más
#                                                            pets-panel.png y pets-sub.png)
#
# Los cuadros salen de shell/foodies/sheet.qml; el video lo arma ffmpeg a 12 cuadros por segundo.
set -euo pipefail

root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
mode="${1:-}"
out="${2:-}"
[ -n "$mode" ] && [ -n "$out" ] || { sed -n '2,11p' "$0"; exit 2; }
mkdir -p "$out"
out="$(cd "$out" && pwd)"
qml="$(command -v qml6 || echo /usr/lib/qt6/bin/qml)"

run_file() {
    local file="$1"; shift
    QT_QPA_PLATFORM=offscreen QT_QUICK_BACKEND=software QT_FORCE_STDERR_LOGGING=1 \
        timeout 900 "$qml" "$root/shell/foodies/$file" -- "$@" 2>&1 | grep -E 'FOODIE_DONE|rror|arning' || true
}
run() { run_file sheet.qml "$@"; }

encode() { # encode <carpeta de cuadros> <nombre>
    ffmpeg -loglevel error -y -framerate 12 -i "$1/frame-%04d.png" \
        -vf "scale=trunc(iw/2)*2:trunc(ih/2)*2" -c:v libx264 -pix_fmt yuv420p "$out/$2.mp4"
    echo "$out/$2.mp4"
}

case "$mode" in
    sheet)
        run "--FOODIE_OUT=$out" "--FOODIE_MODE=sheet"
        echo "$out/foodies-sheet.png"
        ;;
    video)
        state="${3:-cycle}"
        seconds="${4:-}"
        if [ -z "$seconds" ]; then
            if [ "$state" = cycle ]; then seconds=22; else seconds=4; fi
        fi
        frames=$((seconds * 12))
        tmp="$(mktemp -d)"
        trap 'rm -rf "$tmp"' EXIT
        run "--FOODIE_OUT=$tmp" "--FOODIE_MODE=frames" "--FOODIE_STATE=$state" "--FOODIE_FRAMES=$frames"
        name="foodies-$state"
        encode "$tmp" "$name"
        ffmpeg -loglevel error -y -framerate 12 -i "$tmp/frame-%04d.png" \
            -vf "split[a][b];[a]palettegen=reserve_transparent=0[p];[b][p]paletteuse" "$out/$name.gif"
        echo "$out/$name.gif"
        ;;
    demo)
        lang="${3:-es}"
        seconds="${4:-24}"
        tmp="$(mktemp -d)"
        trap 'rm -rf "$tmp"' EXIT
        run_file demo.qml "--FOODIE_OUT=$tmp" "--FOODIE_FRAMES=$((seconds * 12))" "--FOODIE_LANG=$lang"
        encode "$tmp" "foodies-demo-$lang"
        ;;
    demo-shot)
        lang="${3:-es}"
        at="${4:?falta el segundo}"
        run_file demo.qml "--FOODIE_OUT=$out" "--FOODIE_AT=$at" "--FOODIE_LANG=$lang"
        ;;
    pets)
        shift 2
        states=("$@")
        [ ${#states[@]} -gt 0 ] || states=(hello idle thinking reading building running browsing delegating waiting done error sleeping bye)
        for state in "${states[@]}"; do
            run_file pets-sheet.qml "--PETS_OUT=$out/pets-$state.png" "--PETS_STATE=$state" "--PETS_LANG=${PETS_LANG:-es}"
        done
        run_file pets-sheet.qml "--PETS_OUT=$out/pets-panel.png" "--PETS_STATE=building" "--PETS_PANEL=true" "--PETS_LANG=${PETS_LANG:-es}"
        run_file pets-sheet.qml "--PETS_OUT=$out/pets-sub.png" "--PETS_STATE=delegating" "--PETS_SUB=true" "--PETS_PANEL=true" "--PETS_LANG=${PETS_LANG:-es}"
        ;;
    *)
        sed -n '2,11p' "$0"
        exit 2
        ;;
esac
