# 0003 — Instalar sin compilar: repositorio de pacman propio

- Estado: aceptada
- Fecha: 2026-11-30

## Contexto

Instalar compilando en la máquina (el camino de código fuente del one-liner) instala `rust` y compila en la máquina: baja cientos de MB de herramientas y tarda minutos, y en el live ISO además necesita memoria. Es lo que más preocupa del núcleo en Rust. El lenguaje no es el problema: con Go o C++ pasaría lo mismo. El problema es **dónde** se compila.

## Decisión

- **Se compila una sola vez, en CI, al publicar una versión.** La instalación y las actualizaciones bajan paquetes ya hechos. En la máquina de la persona no se instala `rust` ni se compila nada.
- **Un repositorio de pacman propio, `[foo]`**, como hacen Omarchy y CachyOS:
  - GitHub Actions, al crear una etiqueta `vX.Y.Z`, construye los paquetes en un contenedor de Arch (`makepkg`), los **firma** con la clave GPG de foo, arma la base del repositorio (`repo-add`) y la sube a GitHub Releases (o Pages).
  - Paquetes: `foo-shell` (los binarios `foo`, `food`, `fooos` y la UI), y más adelante uno por pieza si conviene.
  - Arquitectura: `x86_64` primero; `aarch64` cuando haga falta.
  - Dónde: cada release de [oarvyn/foo-shell](https://github.com/oarvyn/foo-shell/releases) lleva los paquetes y la base `foo.db`. En `pacman.conf`: `Server = https://github.com/oarvyn/foo-shell/releases/latest/download` (la última versión; GitHub redirige y pacman lo sigue). Con `FOO_REF=vX.Y.Z`: `…/releases/download/vX.Y.Z`. **A comprobar** en la fase 1 que pacman siga bien la redirección.
  - El one-liner: `https://oarvyn.github.io/foo-shell/install.sh` (GitHub Pages).
- **El one-liner** (`get.sh`, script POSIX corto) solo prepara el terreno:
  1. importa y firma localmente la clave de foo (`pacman-key --recv-keys` + `--lsign-key`, con la **huella fija en el script**);
  2. agrega `[foo]` a `/etc/pacman.conf`;
  3. `pacman -Sy foo-shell`;
  4. le pasa el control a `fooos setup`, que ya es un binario.

  Tarda lo que tarda bajar unos MB.
- **Actualizar es `pacman -Syu`**, como el resto del sistema. `foo update` lo envuelve y después corre las migraciones pendientes.
- **Compilar sigue siendo posible**: `get.sh --from-source` (o `makepkg` en `packaging/arch`) para quien desarrolla o para una arquitectura sin paquetes. No es el camino por defecto.
- **Versiones fijas:** `FOO_REF=vX.Y.Z` en el one-liner instala esa versión (de su release) en vez de la última.

## Consecuencias

- Hace falta **una clave GPG de foo**. La privada vive solo como secreto de CI y la pública se publica con su huella. Si se pierde o se filtra, hay que rotarla con un aviso.
- El repo tiene que estar en GitHub (o donde se publique) **antes** de la fase 1: el one-liner depende de sus releases.
- Una versión publicada con un error llega a todos con `pacman -Syu`: por eso `foo-release` exige pasar `foo-verifier` y `foo-vm-test` antes de etiquetar.
- El script `get.sh` se sigue bajando por HTTPS sin firma (como cualquier `curl | sh`). Lo que instala sí está firmado.

## Cómo se probó

No se probó nada todavía: no hay código ni CI. **Falta**: el workflow de CI con una etiqueta de prueba, la firma y la verificación con `pacman` en una VM limpia, y medir cuánto tarda el one-liner de punta a punta (el objetivo es menos de un minuto sin contar los agentes).
