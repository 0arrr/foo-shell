#!/usr/bin/env bash
# Saca una captura de cada pantalla de la UI real de foo (barra, launcher y sus pestañas, menú de
# energía, ajustes, notificaciones, visor de fondos, bienvenida) en un niri ANIDADO y aislado, para
# compararlas con los artboards del diseño.
#
#   tools/ui-screens.sh <carpeta de salida>
#   UI_SCREENS_ONLY=power tools/ui-screens.sh <carpeta>    solo el menú de energía (rápido)
#   UI_SCREENS_ONLY=settings tools/ui-screens.sh <carpeta> solo la barra y los ajustes
#   UI_SCREENS_ONLY=bar tools/ui-screens.sh <carpeta>      solo la barra (rápido)
#
# Aislamiento (más estricto que tools/nested-session.sh): el propio niri corre con HOME,
# XDG_RUNTIME_DIR y D-Bus propios (`dbus-run-session`), y food y quickshell arrancan desde su
# `spawn-at-startup`. Así todo lo que niri lance (la terminal, notify-send, los atajos de foo-binds)
# hereda el entorno aislado y no le habla a la sesión real. Lo único real que se usa es el socket
# Wayland de la sesión, para abrir la ventana del niri anidado.
#
# Qué NO hace: no toca volumen, brillo, red, Bluetooth ni energía; el menú de energía solo se abre y
# se cierra (nunca se elige una acción); nunca manda Enter. Por las dudas, en el entorno aislado
# `systemctl` y `loginctl` son de mentira (fallan y lo anotan): ni un error del guion puede apagar,
# suspender o cerrar la sesión real. La búsqueda de paquetes del launcher sí
# consulta los repos (solo lectura).
#
# Cosas del entorno anidado que este guion esquiva:
# - El output de winit sale en el tamaño de la ventana anfitriona (no en `mode`), así que las
#   capturas tienen el tamaño de esa ventana y los recortes están pensados para 1280 de ancho.
# - wtype tarda ~11 s por tecla en el niri anidado y se pierden los dos primeros eventos (la carga
#   del keymap): van dos ← de relleno primero y la repetición de teclas está apagada.
# - niri avisa cada captura con una notificación (food es el servidor): se borran antes de cada una.
set -euo pipefail

root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
out="${1:?uso: tools/ui-screens.sh <carpeta de salida>}"
mkdir -p "$out"
out="$(cd "$out" && pwd)"

real_rt="${XDG_RUNTIME_DIR:?falta XDG_RUNTIME_DIR}"
[ -n "${WAYLAND_DISPLAY:-}" ] || { echo "hace falta una sesión Wayland para abrir el niri anidado"; exit 1; }
for tool in niri quickshell ffmpeg dbus-run-session; do
    command -v "$tool" >/dev/null || { echo "falta $tool"; exit 1; }
done
has_wtype=0; command -v wtype >/dev/null && has_wtype=1
term="$(command -v foot || command -v kitty || true)"

cargo build --quiet --manifest-path "$root/Cargo.toml" -p foo-cli -p food
bin="$root/target/debug"

work="$(mktemp -d /tmp/foo-ui.XXXXXX)"
rt="/tmp/fui$$"   # corto: los sockets Unix no aceptan rutas largas
mkdir -m 700 "$rt"
home="$work/home"
mkdir -p "$home/.config/foo" "$home/.local/state/foo" "$work/niri" "$work/shots"
touch "$home/.local/state/foo/welcome.done"
fake="$work/fakebin"
mkdir -p "$fake"
for tool in systemctl loginctl; do
    printf '#!/bin/sh\necho "ui-screens: %s $* (no se hace)" >>"%s/fake.log"; exit 1\n' "$tool" "$work" >"$fake/$tool"
    chmod +x "$fake/$tool"
done
echo "{ \"language\": \"${FOO_LANG:-es}\" }" >"$home/.config/foo/config.json"

nsock=""
cleanup() {
    [ -n "$nsock" ] && NIRI_SOCKET="$nsock" niri msg action quit --skip-confirmation >/dev/null 2>&1 || true
    sleep 1
    [ -n "${niri_pid:-}" ] && kill "$niri_pid" 2>/dev/null || true
    cp "$work/shell.log" "$work/food.log" "$out/" 2>/dev/null || true
    rm -rf "$rt" "$work"
}
trap cleanup EXIT

cat >"$work/niri/config.kdl" <<EOF
include "$root/compositors/niri/foo-layout.kdl"
include "$root/compositors/niri/foo-rules.kdl"
include "$root/compositors/niri/foo-binds.kdl"
screenshot-path "$work/shots/%Y%m%d-%H%M%S-%f.png"
hotkey-overlay { skip-at-startup; }
input {
    keyboard {
        repeat-delay 60000
        repeat-rate 0
    }
}
spawn-sh-at-startup "food >'$work/food.log' 2>&1 & sleep 1.5; exec quickshell -p '$root/shell/shell.qml' >'$work/shell.log' 2>&1"
EOF
niri validate -c "$work/niri/config.kdl" >/dev/null 2>&1 || niri validate -c "$work/niri/config.kdl"

setsid env -i HOME="$home" XDG_CONFIG_HOME="$home/.config" XDG_RUNTIME_DIR="$rt" \
    WAYLAND_DISPLAY="$real_rt/$WAYLAND_DISPLAY" PATH="$fake:$bin:/usr/bin" LANG="${LANG:-C.UTF-8}" \
    QT_QPA_PLATFORM=wayland NO_COLOR=1 \
    dbus-run-session -- niri -c "$work/niri/config.kdl" >"$work/niri.log" 2>&1 </dev/null &
niri_pid=$!

disp=""
for _ in $(seq 1 50); do
    sleep 0.2
    s="$(ls "$rt" 2>/dev/null | grep '^niri\..*\.sock$' | head -1 || true)"
    disp="$(ls "$rt" 2>/dev/null | grep -E '^wayland-[0-9]+$' | head -1 || true)"
    [ -n "$s" ] && [ -n "$disp" ] && nsock="$rt/$s" && break
done
[ -n "$nsock" ] || { echo "no encontré el socket del niri anidado"; cat "$work/niri.log"; exit 1; }
echo "niri anidado: $disp ($nsock)"
sleep 5

iso() {
    env -i HOME="$home" XDG_CONFIG_HOME="$home/.config" XDG_RUNTIME_DIR="$rt" WAYLAND_DISPLAY="$disp" \
        NIRI_SOCKET="$nsock" PATH="$fake:$bin:/usr/bin" LANG="${LANG:-C.UTF-8}" "$@"
}
nmsg() { NIRI_SOCKET="$nsock" niri msg "$@"; }
capture() {
    local before after
    before="$(ls "$work/shots" | wc -l)"
    nmsg action screenshot-screen >/dev/null 2>&1 || return 1
    for _ in $(seq 1 100); do
        after="$(ls "$work/shots" | wc -l)"
        [ "$after" -gt "$before" ] && sleep 0.3 && ls -t "$work/shots" | head -1 && return 0
        sleep 0.1
    done
    return 1
}
# shot <nombre> [ancho alto x y]: captura (y recorta) en $out/<nombre>.png.
shot() {
    local name="$1" last
    shift
    # El aviso de niri de la captura anterior puede llegar tarde: se espera y se borra.
    [ "$name" = notifications-popups ] || { sleep 1; iso foo notify clear >/dev/null 2>&1 || true; sleep 0.6; }
    last="$(capture)" || { echo "no pude capturar $name"; return 0; }
    if [ $# -eq 4 ]; then
        ffmpeg -loglevel error -y -i "$work/shots/$last" -vf "crop=$1:$2:$3:$4" "$out/$name.png"
    else
        cp "$work/shots/$last" "$out/$name.png"
    fi
    echo "$out/$name.png"
}
# Espera a que exista la capa (namespace) y un poco más: la primera vez que se abre algo, quickshell
# tarda en cargarlo y la animación de entrada sigue.
wait_layer() {
    for _ in $(seq 1 50); do
        nmsg layers 2>/dev/null | grep -q "Namespace: \"$1\"" && break
        sleep 0.2
    done
    sleep "${2:-2.5}"
}
# Ancho y alto de la pantalla anidada, para los recortes.
read -r W H < <(nmsg outputs | sed -n 's/.*Logical size: \([0-9]*\)x\([0-9]*\).*/\1 \2/p' | head -1)

# 1. Escritorio con una terminal y la barra, y sus variantes.
[ -n "$term" ] && nmsg action spawn-sh -- "cd && exec $term" >/dev/null
sleep 4
iso foo config set notifications.sound false >/dev/null
shot desktop-full
# La barra del diseño (por defecto: modular, partida, arriba) y sus variantes.
shot bar-top "$W" 120 0 0
iso foo config set bar.island true >/dev/null; sleep 4
shot bar-island "$W" 120 0 0
iso foo config set bar.island false >/dev/null; iso foo config set bar.style solid >/dev/null; sleep 4
shot bar-solid "$W" 120 0 0
iso foo config set bar.style modular >/dev/null; sleep 4
[ "${UI_SCREENS_ONLY:-}" = bar ] && { echo "listo (solo la barra): $out"; exit 0; }

if [ "${UI_SCREENS_ONLY:-}" != settings ]; then
# 2. Menú de energía: solo abrirlo y cerrarlo enseguida.
iso foo power menu open; wait_layer foo-power-menu 3
shot power-menu 640 560 $(((W - 640) / 2)) $(((H - 560) / 2))
iso foo power menu close; sleep 1
[ "${UI_SCREENS_ONLY:-}" = power ] && { echo "listo (solo energía): $out"; exit 0; }
fi

# 3. Ajustes: flotando al tamaño del artboard (1280×800, o lo que entre), una captura por página.
SW=$(( W - 40 < 1280 ? W - 40 : 1280 )); SH=$(( H - 100 < 800 ? H - 100 : 800 ))
iso foo settings open bar
wid=""
for _ in $(seq 1 50); do
    wid="$(nmsg -j windows | python3 -c 'import json,sys
print(next((str(w["id"]) for w in json.load(sys.stdin) if w.get("app_id") == "org.quickshell"), ""))' || true)"
    [ -n "$wid" ] && break
    sleep 0.2
done
sleep 2
if [ -n "$wid" ]; then
    nmsg action focus-window --id "$wid" || true
    nmsg action toggle-window-floating || true
    nmsg action set-window-width "$SW" || true
    nmsg action set-window-height "$SH" || true
    sleep 1; nmsg action center-window || true; sleep 1
fi
# Dónde quedó la ventana (el centrado descuenta la zona de la barra).
sx=$(((W - SW) / 2)); sy=$(((H - SH) / 2))
read -r sx sy < <(nmsg focused-window | sed -n 's/.*Workspace-view position: \([0-9.]*\), \([0-9.]*\).*/\1 \2/p'; echo "$sx $sy") || true
for tab in bar display theme wallpaper dock network bluetooth sound notifications launcher power lock keys about; do
    iso foo settings open "$tab"; sleep 4
    shot "settings-$tab" "$SW" "$SH" "${sx%.*}" "${sy%.*}"
done
iso foo settings close; sleep 1
[ "${UI_SCREENS_ONLY:-}" = settings ] && { echo "listo (barra y ajustes): $out"; exit 0; }

# 4. Notificaciones: por D-Bus (notify-send dentro de niri, bus privado) y por `foo notify send`.
nmsg action spawn -- notify-send -a Firefox -i firefox -t 60000 "Descarga completa" "informe-trimestral.pdf terminó de bajar (2,4 MB)."
sleep 1
nmsg action spawn -- notify-send -a Spotify -i spotify -t 60000 "Sonando ahora" "Cerati — Crimen"
sleep 1
iso foo notify send --app foo --icon system-software-update --timeout 60000 --progress 62 "Actualizando paquetes" "Descargando 12 de 19…" >/dev/null
sleep 1
iso foo notify send --app Discord --icon discord --urgency critical --timeout 60000 \
    --action reply=Responder --action dismiss=Descartar "Ana" "¿Llegás a las 18 para la demo?" >/dev/null
sleep 9
shot notifications-popups 440 600 $((W - 440)) 0
iso foo notify clear >/dev/null

# 5. Visor de fondos: vacío y con fondos de muestra (generados dentro del HOME aislado).
iso foo wallpaper picker open; wait_layer foo-wallpaper-picker 3
shot wallpaper-picker-empty 1240 800 $(((W - 1240) / 2)) $(((H - 800) / 2))
iso foo wallpaper picker close; sleep 1
walls="$home/Imágenes/Fondos"
mkdir -p "$walls"
i=0
for pair in "0x381E72 0xD0BCFF" "0x0f2027 0x2c5364" "0xee9ca7 0xffdde1" "0x134E5E 0x71B280" \
    "0x1D1B20 0x4A4458" "0xF2B8B5 0x381E72" "0x232526 0x414345" "0xff7e5f 0xfeb47b"; do
    set -- $pair
    i=$((i + 1))
    ffmpeg -loglevel error -y -f lavfi -i "gradients=s=1920x1080:c0=$1:c1=$2:x0=0:y0=0:x1=1920:y1=1080:nb_colors=2,format=rgb24" \
        -frames:v 1 "$walls/fondo-$i.png"
done
iso foo wallpaper set "$walls" >/dev/null; sleep 1
iso foo wallpaper picker open; wait_layer foo-wallpaper-picker 5
shot wallpaper-picker 1240 800 $(((W - 1240) / 2)) $(((H - 800) / 2))
iso foo wallpaper picker close; sleep 2
shot desktop-wallpaper "$W" 900 0 $((H - 900))

# 6. Bienvenida (primera página; no se aprieta nada).
iso foo welcome open; wait_layer foo-welcome 4
shot welcome "$W" 900 0 $(((H - 900) / 2))
iso foo welcome close; sleep 1

# 7. Launcher y sus pestañas. Va al final: wtype es lento y no debe quedar ninguna tecla en vuelo
#    mientras hay otra cosa con el foco (nunca se manda Enter).
lx=$(((W - 720) / 2)); ly=$((H * 22 / 100 - 45))
iso foo launcher open; wait_layer foo-launcher 8
shot launcher-apps 720 620 "$lx" "$ly"
type_launcher() {
    iso foo launcher close; sleep 0.8; iso foo launcher open; sleep 1.5
    timeout 200 env -i HOME="$home" XDG_RUNTIME_DIR="$rt" WAYLAND_DISPLAY="$disp" PATH=/usr/bin \
        wtype -k Left -k Left "$@" || echo "wtype falló: $*"
}
if [ "$has_wtype" = 1 ]; then
    type_launcher "term"; sleep 1.5; shot launcher-apps-search 720 620 "$lx" "$ly"
    type_launcher "w "; sleep 1.5; shot launcher-windows 720 620 "$lx" "$ly"
    type_launcher "f "; sleep 5; shot launcher-files 720 620 "$lx" "$ly"
    type_launcher "e "; sleep 2; shot launcher-emoji 720 620 "$lx" "$ly"
    type_launcher "e cor"; sleep 2; shot launcher-emoji-search 720 620 "$lx" "$ly"
    type_launcher "p "; sleep 2; shot launcher-packages-empty 720 620 "$lx" "$ly"
    type_launcher "p htop"; sleep 8; shot launcher-packages-search 720 620 "$lx" "$ly"
else
    echo "sin wtype: solo la pestaña de aplicaciones"
fi
iso foo launcher close
sleep 1
echo "listo: $out"
