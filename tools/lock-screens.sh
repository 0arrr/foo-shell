#!/usr/bin/env bash
# La pantalla de bloqueo, la barra de capturas y el menú de energía en Quickshell de verdad, en un niri
# ANIDADO y aislado (lo mismo que tools/ui-screens.sh: HOME, XDG_RUNTIME_DIR y D-Bus propios, `systemctl`
# y `loginctl` de mentira, food con FOO_NO_LOGIND=1 para no escuchar al logind real).
#
#   tools/lock-screens.sh <carpeta de salida>
#
# Bloquea solo el niri anidado (`foo lock`). niri no deja capturar una pantalla bloqueada, así que la
# shell guarda lo que dibuja cada 3 s (`FOO_TEST_SHOTS`, Lock.qml): lock-01.png, lock-02.png…
# **Nunca prueba la contraseña**: solo manda Enter con el campo vacío (el error sin llamar a PAM) y
# después escribe cuatro letras sin Enter, así no suma intentos fallidos al usuario real.
set -euo pipefail

root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
out="${1:?uso: tools/lock-screens.sh <carpeta de salida>}"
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
spawn-sh-at-startup "FOO_NO_LOGIND=1 food >'$work/food.log' 2>&1 & sleep 1.5; FOO_TEST_SHOTS='$out' exec quickshell -p '$root/shell/shell.qml' >'$work/shell.log' 2>&1"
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


# --- Prueba del bloqueo, la barra de capturas y el menú de energía (solo en el niri anidado) ---
sleep 4
iso foo config set notifications.sound false >/dev/null
shot desktop
# Barra de capturas: abrir y cerrar (nunca se dispara una captura).
iso foo screenshot open; wait_layer foo-screenshot 3
nmsg layers | grep -c "foo-screenshot" || true
shot screenshot-toolbar
iso foo screenshot close; sleep 1
# Menú de energía: abrir y cerrar (nunca se elige una acción).
iso foo power menu open; wait_layer foo-power-menu 3
shot power-menu
iso foo power menu close; sleep 1
# Bloqueo: el del niri anidado. Nunca se manda Enter con texto (no se prueba la contraseña): solo Enter
# con el campo vacío, que marca el error sin llamar a PAM. La shell guarda capturas cada 3 s (FOO_TEST_SHOTS).
iso foo lock; sleep 8
echo "estado: $(iso foo lock status 2>&1 | tr '\n' ' ')"
if [ "$has_wtype" = 1 ]; then
    echo "enter vacío: $(date +%T)"
    iso wtype -k Left -k Left -k Return >/dev/null 2>&1 || true
    sleep 4
    echo "escribiendo: $(date +%T)"
    iso wtype -k a -k b -k c -k d >/dev/null 2>&1 || true
    sleep 5
fi
echo "listo: $(date +%T) $out"
