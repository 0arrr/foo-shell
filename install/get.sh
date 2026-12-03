#!/bin/sh
# get.sh: instalar o actualizar foo con un solo comando (ADR 0003), sin compilar nada.
#
#   curl -fsSL https://oarvyn.github.io/foo-shell/install.sh | sh
#   sh install/get.sh -- --dry-run      # lo que sigue a `--` se le pasa a `fooos setup`
#   sh install/get.sh --from-source     # compilar fooos en la máquina (desarrollo u otra arquitectura)
#
# Lo único que hace este script:
#   1. importa la clave de foo (con la huella fija de acá abajo) y la firma localmente;
#   2. agrega el repositorio `[foo]` a /etc/pacman.conf (con copia antes);
#   3. instala `foo-shell` con pacman (los binarios ya vienen compilados y firmados por la CI);
#   4. le pasa el control a `fooos setup`, que hace el resto y se puede probar.
# Actualizar después es `sudo pacman -Syu` (o `foo update`).
#
# Variables:
#   FOO_REF      versión a instalar: `latest` (por defecto) o una etiqueta `vX.Y.Z`
#   FOO_SERVER   de dónde bajar los paquetes (por defecto, los Releases de GitHub)
#   FOO_LANG     idioma de los mensajes: es o en (por defecto, el del sistema)
#   FOO_REPO / FOO_SRC   solo con --from-source: el repositorio git y dónde clonarlo
set -eu

# La huella de la clave que firma los paquetes de foo. La publica packaging/keys/foo.asc y
# docs/release.md; cambiarla es una rotación de clave (con aviso).
KEY_FPR="${FOO_KEY_FPR_OVERRIDE:-C5DE6D8BB96F353509003FC01B5FCB974D21E640}"
KEYSERVER="hkps://keyserver.ubuntu.com"
REF="${FOO_REF:-latest}"
if [ "$REF" = latest ]; then
    SERVER="${FOO_SERVER:-https://github.com/oarvyn/foo-shell/releases/latest/download}"
else
    SERVER="${FOO_SERVER:-https://github.com/oarvyn/foo-shell/releases/download/$REF}"
fi
REPO="${FOO_REPO:-https://github.com/oarvyn/foo-shell.git}"
SRC="${FOO_SRC:-${XDG_DATA_HOME:-$HOME/.local/share}/foo/src}"

# ---- Mensajes en español y en inglés (este script corre antes de que exista foo y sus catálogos).
LANG_CODE="${FOO_LANG:-${LC_ALL:-${LC_MESSAGES:-${LANG:-en}}}}"
case "$LANG_CODE" in es*) L=es ;; *) L=en ;; esac

msg() { # msg <id>: el texto en el idioma elegido
    case "$L:$1" in
        es:linux) echo "foo solo se instala en Linux." ;;
        en:linux) echo "foo only installs on Linux." ;;
        es:root) echo "no lo corras como root: se pide sudo solo cuando hace falta." ;;
        en:root) echo "don't run it as root: sudo is asked only when needed." ;;
        es:live-root) echo "en el live ISO hace falta ser root (sudo -i)." ;;
        en:live-root) echo "on the live ISO you need to be root (sudo -i)." ;;
        es:no-os) echo "no encuentro /etc/os-release: no sé en qué distro estoy." ;;
        en:no-os) echo "can't find /etc/os-release: unknown distro." ;;
        es:not-arch) echo "por ahora foo solo se instala en Arch Linux y derivadas (CachyOS…); esto es" ;;
        en:not-arch) echo "for now foo only installs on Arch Linux and derivatives (CachyOS…); this is" ;;
        es:missing) echo "falta" ;;
        en:missing) echo "missing" ;;
        es:no-key) echo "la clave de foo todavía no está publicada, así que no hay paquetes firmados: usá --from-source." ;;
        en:no-key) echo "foo's signing key isn't published yet, so there are no signed packages: use --from-source." ;;
        es:key) echo "importo la clave de foo" ;;
        en:key) echo "importing foo's signing key" ;;
        es:key-bad) echo "la clave que bajé no tiene la huella esperada; no sigo." ;;
        en:key-bad) echo "the downloaded key doesn't have the expected fingerprint; stopping." ;;
        es:repo) echo "agrego el repositorio [foo] a /etc/pacman.conf (copia en /etc/pacman.conf.foo-bak)" ;;
        en:repo) echo "adding the [foo] repository to /etc/pacman.conf (backup in /etc/pacman.conf.foo-bak)" ;;
        es:repo-ok) echo "el repositorio [foo] ya está en /etc/pacman.conf" ;;
        en:repo-ok) echo "the [foo] repository is already in /etc/pacman.conf" ;;
        es:pkg) echo "instalo foo-shell (y actualizo el sistema, como pide Arch)" ;;
        en:pkg) echo "installing foo-shell (and upgrading the system, as Arch requires)" ;;
        es:pkg-fail) echo "pacman no pudo instalar foo-shell (¿hay conexión?)." ;;
        en:pkg-fail) echo "pacman couldn't install foo-shell (are you online?)." ;;
        es:no-tty) echo "no hay una terminal para preguntar: pasá --yes (o --dry-run) después de «--»." ;;
        en:no-tty) echo "there's no terminal to ask questions: pass --yes (or --dry-run) after \"--\"." ;;
        es:setup) echo "corro fooos setup" ;;
        en:setup) echo "running fooos setup" ;;
        es:source) echo "compilo fooos desde el código (--from-source)" ;;
        en:source) echo "building fooos from source (--from-source)" ;;
        es:dirty) echo "tiene cambios locales; guardalos o borrá la carpeta." ;;
        en:dirty) echo "has local changes; save them or remove the folder." ;;
        es:not-clone) echo "existe y no es un clon de foo." ;;
        en:not-clone) echo "exists and isn't a clone of foo." ;;
        *) echo "$1" ;;
    esac
}

say() { printf 'foo: %s\n' "$*"; }
die() { printf 'foo: %s\n' "$*" >&2; exit 1; }
have() { command -v "$1" >/dev/null 2>&1; }
# ¿Hay una terminal de verdad? (Que /dev/tty exista no alcanza: sin terminal de control, abrirlo falla.)
have_tty() { (: </dev/tty) 2>/dev/null; }

# Instala la clave por su huella: del servidor de claves o, si no responde, la que viene en el release
# (y se comprueba que tenga la huella fija de arriba antes de confiar en ella).
import_key() {
    say "$(msg key) ($KEY_FPR)"
    if ! $SUDO pacman-key --recv-keys "$KEY_FPR" --keyserver "$KEYSERVER" >/dev/null 2>&1; then
        tmp="$(mktemp)"
        curl -fsSL "$SERVER/foo.asc" -o "$tmp" || die "$(msg key-bad)"
        got="$(gpg --with-colons --show-keys "$tmp" 2>/dev/null | awk -F: '$1=="fpr"{print $10; exit}')"
        [ "$got" = "$KEY_FPR" ] || { rm -f "$tmp"; die "$(msg key-bad)"; }
        $SUDO pacman-key --add "$tmp" >/dev/null
        rm -f "$tmp"
    fi
    $SUDO pacman-key --lsign-key "$KEY_FPR" >/dev/null
}

add_repo() {
    if grep -q '^\[foo\]' /etc/pacman.conf; then
        say "$(msg repo-ok)"
        return
    fi
    say "$(msg repo)"
    [ -e /etc/pacman.conf.foo-bak ] || $SUDO cp /etc/pacman.conf /etc/pacman.conf.foo-bak
    printf '\n# foo (https://github.com/oarvyn/foo-shell): paquetes firmados por la CI.\n[foo]\nSigLevel = Required\nServer = %s\n' \
        "$SERVER" | $SUDO tee -a /etc/pacman.conf >/dev/null
}

# El camino de código fuente: bajar el código y compilar fooos acá.
from_source() {
    for tool in git cargo cc; do
        have "$tool" || $SUDO pacman -Sy --needed --noconfirm git rust gcc
    done
    mkdir -p "$(dirname "$SRC")"
    if [ -d "$SRC/.git" ]; then
        [ -z "$(git -C "$SRC" status --porcelain)" ] || die "$SRC $(msg dirty)"
        git -C "$SRC" fetch --depth 1 origin "${FOO_GIT_REF:-main}"
        git -C "$SRC" checkout -q --detach FETCH_HEAD
    elif [ -e "$SRC" ]; then
        die "$SRC $(msg not-clone)"
    else
        git init -q "$SRC"
        git -C "$SRC" remote add origin "$REPO"
        git -C "$SRC" fetch --depth 1 origin "${FOO_GIT_REF:-main}"
        git -C "$SRC" checkout -q --detach FETCH_HEAD
    fi
    say "$(msg source)"
    (cd "$SRC" && cargo build --release -p fooos)
    FOOOS="$SRC/target/release/fooos"
    SOURCE_ARGS="--source $SRC"
}

# Todo va dentro de una función que se llama en la última línea: con `curl | sh` el shell lee el script
# del pipe, y el `exec </dev/tty` de más abajo haría que leyera el resto desde el teclado.
main() {
    source_mode=0
    while [ $# -gt 0 ]; do
        case "$1" in
            --from-source) source_mode=1; shift ;;
            --) shift; break ;;
            *) break ;;
        esac
    done

    [ "$(uname -s)" = Linux ] || die "$(msg linux)"
    LIVE=0
    [ -d /run/archiso ] && LIVE=1
    if [ "$LIVE" -eq 1 ]; then
        [ "$(id -u)" -eq 0 ] || die "$(msg live-root)"
        SUDO=""
    else
        [ "$(id -u)" -ne 0 ] || die "$(msg root)"
        SUDO="sudo"
        have sudo || die "$(msg missing) sudo"
    fi
    [ -r /etc/os-release ] || die "$(msg no-os)"
    # shellcheck disable=SC1091
    . /etc/os-release
    case " ${ID:-} ${ID_LIKE:-} " in
        *" arch "*|*" cachyos "*) ;;
        *) die "$(msg not-arch) ${PRETTY_NAME:-${ID:-?}}." ;;
    esac
    have pacman || die "$(msg missing) pacman"

    FOOOS=/usr/bin/fooos
    SOURCE_ARGS="--installed"
    # El live ISO todavía instala el sistema compilando (fooos install arma el paquete): ver PLAN.md.
    if [ "$source_mode" -eq 1 ] || [ "$LIVE" -eq 1 ]; then
        from_source
    else
        [ "$KEY_FPR" != PENDING ] || die "$(msg no-key)"
        import_key
        add_repo
        say "$(msg pkg)"
        $SUDO pacman -Syu --needed --noconfirm foo-shell || die "$(msg pkg-fail)"
    fi

    # Con `curl | sh` la entrada de este proceso es el script mismo: `fooos` tiene que leer el teclado
    # de la terminal, o una pregunta se contestaría sola con lo que sobre del pipe.
    if have_tty; then
        exec </dev/tty
    elif [ -p /dev/stdin ]; then
        case " $* " in *" --yes "*|*" -y "*|*" --dry-run "*) ;; *) die "$(msg no-tty)" ;; esac
    fi

    say "$(msg setup)"
    if [ "$LIVE" -eq 1 ]; then
        # shellcheck disable=SC2086
        exec "$FOOOS" install $SOURCE_ARGS "$@"
    fi
    # shellcheck disable=SC2086
    exec "$FOOOS" setup $SOURCE_ARGS --lang "$L" "$@"
}

main "$@"
