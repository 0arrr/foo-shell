#!/usr/bin/env bash
# Capturas de las notificaciones y el OSD de la UI REAL de foo (Quickshell + food) en un niri ANIDADO
# y aislado, mandando notificaciones de verdad por D-Bus (`notify-send` dentro del niri, con el bus
# privado de `dbus-run-session`). Para comparar con el artboard «NotifyOSD» (ADR 0017).
#
#   tools/notify-screens.sh <carpeta de salida>
#
# Aislamiento (igual que tools/ui-screens.sh): niri corre con HOME, XDG_RUNTIME_DIR y D-Bus propios
# (`dbus-run-session`), y food y quickshell arrancan desde su `spawn-at-startup`; todo lo que niri
# lance hereda ese entorno. Nunca toca el bus de la sesión real, el volumen, el brillo ni la energía:
# el OSD se dispara con `foo osd show` (solo dibuja, no cambia nada). `systemctl` y `loginctl` son
# de mentira dentro del entorno aislado.
#
# El centro de notificaciones no se captura acá: lo despliega el notch de la barra (TopBarContent),
# y se mira con tools/notify-sheet.sh.
set -euo pipefail

root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
out="${1:?uso: tools/notify-screens.sh <carpeta de salida>}"
mkdir -p "$out"
out="$(cd "$out" && pwd)"

real_rt="${XDG_RUNTIME_DIR:?falta XDG_RUNTIME_DIR}"
[ -n "${WAYLAND_DISPLAY:-}" ] || { echo "hace falta una sesión Wayland para abrir el niri anidado"; exit 1; }
for tool in niri quickshell ffmpeg dbus-run-session notify-send; do
    command -v "$tool" >/dev/null || { echo "falta $tool"; exit 1; }
done

cargo build --quiet --manifest-path "$root/Cargo.toml" -p foo-cli -p food
bin="$root/target/debug"

work="$(mktemp -d /tmp/foo-notify.XXXXXX)"
rt="/tmp/fnt$$"   # corto: los sockets Unix no aceptan rutas largas
mkdir -m 700 "$rt"
home="$work/home"
mkdir -p "$home/.config/foo" "$home/.local/state/foo" "$work/niri" "$work/shots"
touch "$home/.local/state/foo/welcome.done"
fake="$work/fakebin"
mkdir -p "$fake"
for tool in systemctl loginctl; do
    printf '#!/bin/sh\necho "notify-screens: %s $* (no se hace)" >>"%s/fake.log"; exit 1\n' "$tool" "$work" >"$fake/$tool"
    chmod +x "$fake/$tool"
done
# Sin sonido: nada de reproducir avisos en los parlantes reales. El OSD dura 5 s: las capturas de
# niri tardan y con 1,5 s a veces salía vacío.
cat >"$home/.config/foo/config.json" <<EOF
{ "language": "${FOO_LANG:-es}", "notifications": { "sound": false }, "osd": { "timeout": 5000 } }
EOF

# Una copia de la UI: Quickshell recarga todo cuando cambia un archivo, y otro cambio en el repo a
# mitad del guion rehacía las ventanas justo antes de una captura.
cp -r "$root/shell" "$work/shell"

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
screenshot-path "$work/shots/%Y%m%d-%H%M%S-%f.png"
hotkey-overlay { skip-at-startup; }
spawn-sh-at-startup "food >'$work/food.log' 2>&1 & sleep 1.5; exec quickshell -p '$work/shell/shell.qml' >'$work/shell.log' 2>&1"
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
sleep 6

iso() {
    env -i HOME="$home" XDG_CONFIG_HOME="$home/.config" XDG_RUNTIME_DIR="$rt" WAYLAND_DISPLAY="$disp" \
        NIRI_SOCKET="$nsock" PATH="$fake:$bin:/usr/bin" LANG="${LANG:-C.UTF-8}" "$@"
}
nmsg() { NIRI_SOCKET="$nsock" niri msg "$@"; }
# notify-send adentro del niri: hereda el D-Bus privado de dbus-run-session.
send() { nmsg action spawn -- notify-send "$@" >/dev/null; }
capture() {
    local before after
    before="$(ls "$work/shots" | wc -l)"
    nmsg action screenshot-screen --write-to-disk true >/dev/null 2>&1 || nmsg action screenshot-screen >/dev/null 2>&1 || return 1
    for _ in $(seq 1 100); do
        after="$(ls "$work/shots" | wc -l)"
        [ "$after" -gt "$before" ] && sleep 0.3 && ls -t "$work/shots" | head -1 && return 0
        sleep 0.1
    done
    return 1
}
# shot <nombre>: captura entera en $out/<nombre>.png.
shot() {
    local last
    last="$(capture)" || { echo "no pude capturar $1"; return 0; }
    cp "$work/shots/$last" "$out/$1.png"
    # Lo que food tenía en ese momento, para comparar con la captura.
    iso foo notify list >"$out/$1.txt" 2>&1 || true
    echo "$out/$1.png"
}
# niri avisa cada captura con una notificación propia (food es el servidor): se borra.
quiet() { sleep 1.2; iso foo notify clear >/dev/null 2>&1 || true; sleep 0.8; }

read -r W H < <(nmsg outputs | sed -n 's/.*Logical size: \([0-9]*\)x\([0-9]*\).*/\1 \2/p' | head -1)
echo "pantalla anidada: ${W}x${H}"

# Una imagen de ejemplo (un avatar) para la tarjeta con imagen, dentro de la carpeta aislada.
ffmpeg -loglevel error -y -f lavfi -i "gradients=s=256x256:c0=0xff7e5f:c1=0x6750a4:x0=0:y0=0:x1=256:y1=256:nb_colors=2,format=rgb24" \
    -frames:v 1 "$home/avatar.png"

# 1. Una notificación normal: el ícono por nombre del tema (`-i` llega como `image-path`).
send -a Zen -i zen-browser -t 60000 "Descarga completa" "informe-trimestral.pdf terminó de bajar (2,4 MB)."
sleep 2.5
shot real-popup-normal
quiet

# 2. Con acciones, y con imagen (una ruta).
send -a Discord -i dialog-information -t 60000 -A reply=Responder -A read="Marcar como leído" \
    "Nuevo mensaje de Lucía" "¿Hacemos la review del PR hoy a la tarde?" &
sleep 2.5
shot real-popup-actions
quiet
send -a m3-screenshot -i "$home/avatar.png" -t 60000 "Captura guardada" "Captura_2026-11-30_04-58.png · copiada al portapapeles"
sleep 2.5
shot real-popup-image
quiet

# 3. Crítica (no vence) y una de progreso.
send -a Batería -u critical -i battery-caution "Batería baja" "Quedan 10 minutos. Conectá el cargador."
iso foo notify send --app Descargas --icon folder-download --timeout 60000 --progress 28 \
    "android-studio.tar.gz" "Descargando · 312 MB de 1,1 GB" >/dev/null
sleep 2.5
shot real-popup-critical
quiet

# 4. Varias de la misma aplicación, agrupadas (`notifications.group`).
iso foo config set notifications.group true >/dev/null
for i in 1 2 3; do send -a Discord -t 60000 "Mensaje $i" "Texto del mensaje $i"; sleep 0.6; done
sleep 2.5
shot real-popup-grouped
iso foo config set notifications.group false >/dev/null
quiet

# 5. Arriba al centro (debajo del notch).
iso foo config set notifications.position top-center >/dev/null
send -a Calendario -t 60000 "Reunión en 15 minutos" "Planificación semanal · Sala virtual"
sleep 2.5
shot real-popup-top-center
iso foo config set notifications.position top-right >/dev/null
quiet

# 6. El OSD: volumen, brillo, micrófono, teclado y Bloq Mayús (solo dibuja: `foo osd show`).
for kind in "volume 45" "brightness 70" "mic 60" "layout" "caps on"; do
    set -- $kind
    iso foo osd show "$@" >/dev/null || echo "foo osd show $kind falló"
    sleep 0.8
    shot "real-osd-$1"
    sleep 1.5
done
echo "listo: $out"
