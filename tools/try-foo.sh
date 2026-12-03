#!/usr/bin/env bash
# Prueba foo en la sesión real, reemplazando un rato a otra shell (Taurus), con vuelta atrás.
#
#   tools/try-foo.sh start [--yes]   detiene Taurus, arranca food y la shell de foo
#   tools/try-foo.sh restart         reinicia solo foo (para probar un cambio), sin tocar a Taurus
#   tools/try-foo.sh stop            detiene foo y vuelve a arrancar Taurus
#   tools/try-foo.sh status          qué está corriendo
#
# No toca la configuración ni los archivos de Taurus: solo lo detiene (`taurus kill`) y lo vuelve a
# arrancar como lo hace el autostart de la sesión. Si algo falla al arrancar foo, deshace todo solo. Los
# registros quedan en ~/.local/state/foo-prueba/. Ver docs/testing-in-real-session.md.
#
# Variables (para ensayar con un Taurus de mentira):
#   FOO_PRUEBA_PARAR_CMD     cómo se detiene la otra shell      (por defecto: taurus kill)
#   FOO_PRUEBA_ARRANCAR_CMD  cómo se vuelve a arrancar          (por defecto: el del autostart de Taurus)
#   FOO_PRUEBA_PATRON        patrón de `pgrep -f` de la otra shell (por defecto: quickshell.*taurus)
#   FOO_PRUEBA_RELEASE=0     usar target/debug en vez de target/release
#   FOO_PRUEBA_BIN           carpeta con foo y food (por defecto target/release)

set -u

RAIZ="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
if [ "${FOO_PRUEBA_RELEASE:-1}" = 1 ]; then BIN="$RAIZ/target/release"; else BIN="$RAIZ/target/debug"; fi
BIN="${FOO_PRUEBA_BIN:-$BIN}"
ESTADO="${XDG_STATE_HOME:-$HOME/.local/state}/foo-prueba"
TAURUS_SRC="${TAURUS_DIR:-$HOME/.cache/taurus-installer/src}"
PATRON="${FOO_PRUEBA_PATRON:-quickshell.*taurus}"
PARAR_CMD="${FOO_PRUEBA_PARAR_CMD:-taurus kill}"
ARRANCAR_CMD="${FOO_PRUEBA_ARRANCAR_CMD:-env TAURUS_DIR=$TAURUS_SRC taurusd start}"

die() { echo "probar-foo: $*" >&2; exit 1; }
vivo() { [ -n "${1:-}" ] && kill -0 "$1" 2>/dev/null; }
pid_de() { cat "$ESTADO/$1.pid" 2>/dev/null; }

otra_shell_corre() { pgrep -f "$PATRON" >/dev/null 2>&1; }

# Cómo se reconocen los procesos de foo por su línea de comando (`setsid` puede dejar `$!` apuntando
# a otro proceso, así que no alcanza con guardar ese número).
patron_food() { printf '^%s/food$' "$BIN"; }
patron_shell() { printf '^quickshell -p %s/shell/shell.qml$' "$RAIZ"; }
registrar() { # registrar <nombre> <patrón>: guarda el PID real del proceso
    local pid
    pid="$(pgrep -f "$2" | head -1)"
    [ -n "$pid" ] && echo "$pid" > "$ESTADO/$1.pid"
}
# Los PID de foo: el guardado y cualquier otro que coincida con la línea de comando.
pids_de() { # pids_de <nombre> <patrón>
    local pid
    for pid in $({ pid_de "$1"; pgrep -f "$2"; } 2>/dev/null | sort -u); do
        vivo "$pid" && echo "$pid"
    done
}

# ¿Quién tiene el nombre de las notificaciones? (solo uno puede)
dueno_notificaciones() {
    busctl --user list 2>/dev/null | awk '$1=="org.freedesktop.Notifications" && $2 != "-" {print $3}'
}

esperar() { # esperar <segundos> <comando...>: reintenta hasta que el comando sale bien
    local limite=$1; shift
    local i
    for ((i = 0; i < limite * 4; i++)); do
        "$@" >/dev/null 2>&1 && return 0
        sleep 0.25
    done
    return 1
}

sin_otra_shell() { ! otra_shell_corre; }
notificaciones_libres() { [ -z "$(dueno_notificaciones)" ]; }
food_responde() { "$BIN/foo" notify list --json 2>/dev/null | grep -q '"available": *true'; }

arrancar_otra() {
    echo "→ arrancando la otra shell: $ARRANCAR_CMD"
    # Igual que el autostart de la sesión: separada de esta terminal.
    ( setsid bash -c "$ARRANCAR_CMD" >"$ESTADO/otra.log" 2>&1 < /dev/null & )
}

parar_foo() {
    local nombre pid patron
    for nombre in shell food; do
        if [ "$nombre" = shell ]; then patron="$(patron_shell)"; else patron="$(patron_food)"; fi
        for pid in $(pids_de "$nombre" "$patron"); do
            if vivo "$pid"; then
                kill -TERM "$pid" 2>/dev/null
                for _ in $(seq 1 40); do vivo "$pid" || break; sleep 0.1; done
                vivo "$pid" && kill -KILL "$pid" 2>/dev/null
            fi
        done
        rm -f "$ESTADO/$nombre.pid"
    done
    # Lo que `food` deja en el directorio de ejecución.
    rm -f "${XDG_RUNTIME_DIR:-/nonexistent}/foo/food.sock"
}

estado() {
    local f s
    f="$(pids_de food "$(patron_food)" | head -1)"; s="$(pids_de shell "$(patron_shell)" | head -1)"
    echo "food:           $(vivo "$f" && echo "corriendo ($f)" || echo "parado")"
    echo "shell de foo:   $(vivo "$s" && echo "corriendo ($s)" || echo "parada")"
    echo "otra shell:    $(otra_shell_corre && echo "corriendo" || echo "parada")"
    echo "notificaciones: $(d=$(dueno_notificaciones | head -1); echo "${d:-(nadie)}")"
    echo "registros:     $ESTADO/"
}

cmd_start() {
    local confirmar=0
    [ "${1:-}" = "--yes" ] && confirmar=1
    [ -n "${WAYLAND_DISPLAY:-}" ] || die "no hay WAYLAND_DISPLAY: corré esto desde una terminal de la sesión gráfica"
    [ -x "$BIN/foo" ] && [ -x "$BIN/food" ] || die "faltan $BIN/foo y $BIN/food (cargo build --release)"
    command -v quickshell >/dev/null || die "falta quickshell"
    mkdir -p "$ESTADO"
    vivo "$(pids_de food "$(patron_food)" | head -1)" && die "foo ya está corriendo (tools/try-foo.sh stop para pararlo)"

    cat <<TXT
Esto va a:
  1. detener la otra shell ($PARAR_CMD): se van su barra, sus notificaciones, su bloqueo por inactividad
     y su fondo de pantalla, hasta que corras 'tools/try-foo.sh stop';
  2. arrancar food y la shell de foo (usa tu configuración de foo en ~/.config/foo, que hoy no existe);
  3. si algo falla, deshacerlo solo y volver a arrancar la otra shell.
Nada de lo de la otra shell se borra ni se cambia.
TXT
    if [ "$confirmar" != 1 ]; then
        read -r -p "¿Seguimos? [s/N] " r
        [ "$r" = s ] || [ "$r" = S ] || die "cancelado, no se tocó nada"
    fi

    : > "$ESTADO/otra-corria"
    otra_shell_corre || rm -f "$ESTADO/otra-corria"

    if otra_shell_corre; then
        echo "→ deteniendo la otra shell: $PARAR_CMD"
        bash -c "$PARAR_CMD" >"$ESTADO/otra.log" 2>&1
        esperar 15 sin_otra_shell || { echo "la otra shell no se detuvo"; fallar_y_volver; }
    fi
    esperar 10 notificaciones_libres || { echo "alguien más tiene las notificaciones: $(dueno_notificaciones)"; fallar_y_volver; }

    lanzar_foo || fallar_y_volver

    echo
    echo "foo está corriendo."
    estado
    echo
    echo "Para volver: tools/try-foo.sh stop"
}

# Arranca food y la shell de foo y comprueba que respondan. Falla (con un mensaje) si no.
lanzar_foo() {
    export FOO_BIN="$BIN/foo" PATH="$BIN:$PATH"
    echo "→ arrancando food"
    setsid "$BIN/food" >"$ESTADO/food.log" 2>&1 < /dev/null &
    sleep 1
    registrar food "$(patron_food)"
    esperar 10 food_responde || { echo "food no respondió (mirá $ESTADO/food.log)"; return 1; }

    echo "→ arrancando la shell de foo"
    setsid quickshell -p "$RAIZ/shell/shell.qml" >"$ESTADO/shell.log" 2>&1 < /dev/null &
    sleep 1
    registrar shell "$(patron_shell)"
    sleep 5
    vivo "$(pids_de shell "$(patron_shell)" | head -1)" || { echo "la shell de foo se cerró (mirá $ESTADO/shell.log)"; return 1; }
    vivo "$(pids_de food "$(patron_food)" | head -1)" || { echo "food se cerró (mirá $ESTADO/food.log)"; return 1; }
}

# Reinicia solo foo (para probar un cambio): no toca a la otra shell.
cmd_restart() {
    mkdir -p "$ESTADO"
    [ -x "$BIN/foo" ] && [ -x "$BIN/food" ] || die "faltan $BIN/foo y $BIN/food (cargo build --release)"
    otra_shell_corre && die "la otra shell está corriendo: usá 'start' (para que no se pisen)"
    echo "→ reiniciando foo"
    parar_foo
    lanzar_foo || { parar_foo; exit 1; }
    estado
}

fallar_y_volver() {
    echo "→ algo falló: deshago todo"
    parar_foo
    [ -e "$ESTADO/otra-corria" ] && arrancar_otra
    exit 1
}

cmd_stop() {
    mkdir -p "$ESTADO"
    echo "→ deteniendo foo"
    parar_foo
    if [ -e "$ESTADO/otra-corria" ] && ! otra_shell_corre; then
        arrancar_otra
        esperar 20 otra_shell_corre && echo "La otra shell volvió." || echo "La otra shell no volvió a arrancar: mirá $ESTADO/otra.log"
    elif otra_shell_corre; then
        echo "La otra shell ya estaba corriendo."
    else
        echo "La otra shell no estaba corriendo antes de la prueba: no la arranco."
    fi
    rm -f "$ESTADO/otra-corria"
}

case "${1:-}" in
    start) shift; cmd_start "$@" ;;
    stop) cmd_stop ;;
    restart) cmd_restart ;;
    status) estado ;;
    *) sed -n 2,20p "${BASH_SOURCE[0]}" | sed 's/^# \{0,1\}//'; exit 2 ;;
esac
