#!/usr/bin/env bash
# Corre foo entero (niri con la config de foo, food y la UI) en un niri ANIDADO y aislado, y saca
# capturas y un video. No toca la sesión real: config, HOME, XDG_RUNTIME_DIR y D-Bus propios
# (subagente foo-screenshots, lecciones de foo-develop).
#
#   tools/nested-session.sh <carpeta de salida> [segundos de video]
#
# Deja en la carpeta: shot-*.png (capturas en momentos del guión) y session.mp4.
# El guión: tres agentes de mentira con `foo agent set` (Robotín construyendo, una cría, otro que
# necesita permiso) contra el `food` aislado.
set -euo pipefail

root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
out="${1:?uso: tools/nested-session.sh <carpeta> [segundos]}"
seconds="${2:-12}"
mkdir -p "$out"
out="$(cd "$out" && pwd)"

real_rt="${XDG_RUNTIME_DIR:?falta XDG_RUNTIME_DIR}"
[ -n "${WAYLAND_DISPLAY:-}" ] || { echo "hace falta una sesión Wayland para abrir el niri anidado"; exit 1; }

cargo build --quiet --manifest-path "$root/Cargo.toml" -p foo-cli -p food
bin="$root/target/debug"

work="$(mktemp -d /tmp/foo-nested.XXXXXX)"
rt="/tmp/frt$$"   # corto: los sockets Unix no aceptan rutas largas
mkdir -m 700 "$rt"
home="$work/home"
mkdir -p "$home/.config/foo" "$home/.local/state/foo" "$work/niri" "$work/shots"
# La bienvenida del primer inicio taparía todo: se marca como vista.
touch "$home/.local/state/foo/welcome.done"

pids=()
niri_pid=""
cleanup() {
    if [ -n "${NIRI_SOCKET_NESTED:-}" ]; then
        NIRI_SOCKET="$NIRI_SOCKET_NESTED" niri msg action quit --skip-confirmation >/dev/null 2>&1 || true
    fi
    for pid in "${pids[@]}"; do kill "$pid" 2>/dev/null || true; done
    [ -n "$niri_pid" ] && kill "$niri_pid" 2>/dev/null || true
    rm -rf "$rt" "$work"
}
trap cleanup EXIT

# La config de niri: la de foo (con rutas completas) más lo propio de la prueba.
cat > "$work/niri/config.kdl" <<EOF
include "$root/compositors/niri/foo-layout.kdl"
include "$root/compositors/niri/foo-rules.kdl"
include "$root/compositors/niri/foo-binds.kdl"
screenshot-path "$work/shots/%Y%m%d-%H%M%S-%f.png"
output "winit" {
    mode "1440x900"
}
EOF
niri validate -c "$work/niri/config.kdl"

# La config de foo de la prueba: idioma pedido y los foodies a la vista.
lang="${FOO_LANG:-es}"
cat > "$home/.config/foo/config.json" <<EOF
{ "language": "$lang" }
EOF

env -u NIRI_SOCKET NO_COLOR=1 niri -c "$work/niri/config.kdl" >"$work/niri.log" 2>&1 &
niri_pid=$!
# Los nombres los dice el propio niri en su registro (más seguro que comparar carpetas: un nombre
# como wayland-2 se reusa).
sock="" disp=""
for _ in $(seq 1 50); do
    sleep 0.2
    disp="$(sed -n 's/.*listening on Wayland socket: \(wayland-[0-9]*\).*/\1/p' "$work/niri.log" | head -1)"
    sock="$(sed -n 's/.*IPC listening on: \(.*\.sock\).*/\1/p' "$work/niri.log" | head -1)"
    [ -n "$sock" ] && [ -n "$disp" ] && break
done
[ -n "$sock" ] && [ -n "$disp" ] || { echo "no encontré el socket del niri anidado"; cat "$work/niri.log"; exit 1; }
sock="$(basename "$sock")"
export NIRI_SOCKET_NESTED="$real_rt/$sock"
ln -s "$real_rt/$disp" "$rt/$disp"
echo "niri anidado: $disp ($sock)"

run_isolated() {
    env -i HOME="$home" XDG_CONFIG_HOME="$home/.config" XDG_RUNTIME_DIR="$rt" WAYLAND_DISPLAY="$disp" \
        NIRI_SOCKET="$NIRI_SOCKET_NESTED" PATH="$bin:/usr/bin" LANG="${LANG:-C.UTF-8}" \
        QT_QPA_PLATFORM=wayland "$@"
}

# food y la UI, dentro de un D-Bus propio.
run_isolated dbus-run-session -- bash -c "
    food >'$work/food.log' 2>&1 &
    sleep 1.5
    quickshell -p '$root/shell/shell.qml' >'$work/shell.log' 2>&1 &
    wait
" &
pids+=($!)
sleep 4

agent() { run_isolated "$bin/foo" agent set "$@" >/dev/null; }
# Una captura de niri: espera a que aparezca el archivo nuevo (niri tarda un par de segundos en
# escribirlo; tomar «el último» antes de eso devolvía la captura anterior).
capture() {
    local before after
    before="$(ls "$work/shots" | wc -l)"
    NIRI_SOCKET="$NIRI_SOCKET_NESTED" niri msg action screenshot-screen >/dev/null 2>&1 || return 1
    for _ in $(seq 1 100); do
        after="$(ls "$work/shots" | wc -l)"
        [ "$after" -gt "$before" ] && sleep 0.2 && ls -t "$work/shots" | head -1 && return 0
        sleep 0.1
    done
    return 1
}
shot() {
    local last
    last="$(capture)" || { echo "no pude capturar $1"; return 0; }
    cp "$work/shots/$last" "$out/shot-$1.png"
    echo "$out/shot-$1.png"
}

# Una ventana de ejemplo para que no esté vacío.
NIRI_SOCKET="$NIRI_SOCKET_NESTED" niri msg action spawn -- foot 2>/dev/null \
    || NIRI_SOCKET="$NIRI_SOCKET_NESTED" niri msg action spawn -- kitty 2>/dev/null || true
sleep 1.5

agent hello --agent claude --session s1 --project foo
agent thinking --agent codex --session s2 --project api
sleep 1
shot 1-hello
agent building --agent claude --session s1 --activity editing --target Bar.qml
agent delegating --agent claude --session s1 --activity delegating --target Explore
agent reading --agent claude --session s1/a1 --parent s1 --activity reading --target tests/
agent waiting --agent codex --session s2 --activity permission --target Bash
sleep 3
shot 2-working
# Qué superficies ve niri (para diagnosticar una ventana de foo que no aparece).
NIRI_SOCKET="$NIRI_SOCKET_NESTED" niri msg layers >"$out/layers.txt" 2>&1 || true

# Video: capturas cada ~0,25 s mientras el guión sigue.
frames="$work/frames"
mkdir -p "$frames"
(
    n=0
    end=$((SECONDS + seconds))
    while [ $SECONDS -lt $end ]; do
        last="$(capture)" || continue
        cp "$work/shots/$last" "$frames/$(printf '%05d' $n).png"
        n=$((n + 1))
    done
) &
recorder=$!
sleep 2
agent running --agent claude --session s1 --activity running --target cargo
agent building --agent claude --session s1/a1 --activity editing --target tests.rs
sleep 2
run_isolated "$bin/foo" agent clear --agent claude --session s1/a1 >/dev/null
agent done --agent claude --session s1
agent building --agent codex --session s2 --activity editing --target main.rs
sleep 2
agent error --agent codex --session s2 --activity failed --target WebFetch
wait "$recorder"
# La captura «trabajando» sale del primer cuadro del video (con todos los estados ya aplicados).
first="$(ls "$frames" | head -1)"
[ -n "$first" ] && cp "$frames/$first" "$out/shot-2-working.png"
shot 3-done

# Las capturas de niri tardan: la velocidad del video sale de cuántos cuadros se juntaron.
count="$(ls "$frames" | wc -l)"
rate="$(python3 -c "print(max(0.5, $count / $seconds))")"
ffmpeg -loglevel error -y -framerate "$rate" -i "$frames/%05d.png" -vf "scale=trunc(iw/2)*2:trunc(ih/2)*2" \
    -c:v libx264 -pix_fmt yuv420p "$out/session.mp4"
echo "$out/session.mp4"
cp "$work/food.log" "$work/shell.log" "$out/" 2>/dev/null || true
