# packaging

Empaquetado por distro. Hoy solo **Arch Linux** (y derivadas, como CachyOS). Decisiones: [ADR 0003](../docs/adr/0003-prebuilt-packages.md).

```
arch/PKGBUILD         el paquete `foo-shell`
arch/foo-shell.install lo que se le dice a quien lo instala
fonts/pixelify-sans/   la letra del estilo pixel art (OFL, de google/fonts) y su licencia
bin/foo-shell          lanza la UI (Quickshell) desde donde esté instalada
systemd/              las unidades del usuario: food.service, foo-shell.service y foo-clipboard.service (el historial del portapapeles con cliphist)
```

## Construir e instalar

Lo más corto es [`fooos setup`](../install/README.md), que instala las dependencias, corre esto y habilita las unidades. Lo de abajo es lo que hace, a mano.

El `PKGBUILD` construye **el árbol de trabajo que lo contiene**, sin descargar nada: el proyecto todavía no tiene un repositorio publicado. Corre los tests (`check()`).

```sh
cd packaging/arch
makepkg -si            # compila, empaqueta e instala (pide la contraseña para instalar)
```

Para construir sin instalar y dejar todo afuera del árbol: `BUILDDIR=/tmp/foo-build PKGDEST=/tmp/foo-pkg makepkg -f`. `--nocheck` se salta los tests. Hace falta `cargo`; las dependencias de ejecución las instala `makepkg -s` (o `pacman -U` al instalar el paquete).

Lo que instala:

| Dónde | Qué |
|---|---|
| `/usr/bin/foo`, `/usr/bin/food` | el CLI y el daemon (de root: ver abajo) |
| `/usr/bin/foo-shell` | lanza la UI: `quickshell -p /usr/share/foo/shell/shell.qml` (`FOO_SHELL_DIR` cambia la carpeta) |
| `/usr/share/foo/shell/` | la UI |
| `/usr/share/foo/compositors/` | la configuración de niri que deja `fooos setup` (`foo-layout.kdl`, `foo-rules.kdl`, `foo-binds.kdl`) y el fragmento de Hyprland |
| `/etc/niri/config.kdl` | La config de niri para quien no tiene `~/.config/niri/config.kdl` (los archivos de foo, sin la lista de atajos al iniciar; ADR 0022) |
| `/usr/lib/systemd/user/` | `food.service`, `foo-shell.service` y `foo-clipboard.service` |
| `/etc/pam.d/foo-lock` | cómo comprueba la contraseña la pantalla de bloqueo (`auth include login`; ver [docs/lock.md](../docs/lock.md)) |
| `/usr/share/doc/foo-shell/` | la documentación |
| `/usr/share/fonts/foo/PixelifySans.ttf` | la letra del estilo pixel art (OFL; licencia en `/usr/share/licenses/foo-shell/`) |

**`foo` tiene que estar en un lugar de root** (`/usr/bin`). Si estuviera en tu carpeta personal, cualquier programa tuyo podría reemplazarlo y el `pkexec` de un paquete del AUR lo correría como root, así que foo desconfía de ese `foo` y vuelve a pedir una contraseña por cada paso. Con el paquete instalado, un paquete del AUR pide 2 contraseñas.

## Capturas y bloqueo: qué hace falta

- **Capturas** (`foo screenshot`, [docs/screenshots.md](../docs/screenshots.md)): en **niri** nada más (usa las capturas de niri, que copian solas al portapapeles). En **Hyprland** y otros compositores: `grim` (captura), `slurp` (elegir la región) y `wl-clipboard` (copiar), opcionales del paquete.
- **Bloqueo** (`foo lock`, [docs/lock.md](../docs/lock.md)): Quickshell con `Quickshell.Services.Pam` (viene en el paquete `quickshell`), un compositor con `ext-session-lock-v1` (niri y Hyprland lo tienen) y el archivo de PAM `/etc/pam.d/foo-lock` que instala el paquete. Sin ese archivo se usa el servicio `login`.
- **Inactividad** (`idle.*`): un compositor con `ext-idle-notify-v1` (niri y Hyprland). Bloquear antes de suspender usa logind (systemd).

## Arrancar

Con systemd, si tu compositor le pasa su entorno al gestor del usuario (`niri-session`, `uwsm`, o `systemctl --user import-environment WAYLAND_DISPLAY` más la variable propia del compositor):

```sh
systemctl --user enable --now food.service foo-shell.service foo-clipboard.service
```

Las unidades se **saltean en silencio** (no fallan) si `WAYLAND_DISPLAY` no está en el entorno de systemd, y se reinician solas si se caen.

Sin systemd, desde el compositor: arrancá `food` y después `foo-shell`. Mirá los fragmentos de `/usr/share/foo/compositors/`.

## Desarrollo

Las unidades usan `/usr/bin`. Para probar una copia de desarrollo sin instalarla: `FOO_SHELL_DIR=~/proyectos/foo/shell foo-shell` y los programas de `target/debug` en el `PATH`; o un `systemctl --user edit food.service` que cambie `ExecStart`. Con un `foo` de desarrollo (en tu carpeta personal) el ayudante del AUR no se activa salvo con `FOO_BROKER_ALLOW_UNTRUSTED=1`.

## Otras distribuciones

foo no tiene nada específico de una distro en el núcleo. Falta empaquetarlo para otras: Debian, Fedora y openSUSE necesitan su propio paquete y, sobre todo, ver qué dependencias se llaman distinto.

## Sin la barra de título de las aplicaciones

`packaging/xdg/` se instala en `/etc/xdg/`: `gtk-3.0` y `gtk-4.0` (`gtk-decoration-layout=` vacío, sin botones de ventana; `gtk-dialogs-use-header=false`, los diálogos sin barra de encabezado arriba) y `kitty/kitty.conf` (`hide_window_decorations yes`). Lo que la persona tenga en su carpeta (`~/.config`) manda sobre esto. Zen lo recibe en `foo.css` (lo escribe `foo`), y niri con `prefer-no-csd` en `compositors/niri/foo-rules.kdl`.

Lo que **no** se saca: la barra de las apps de **libadwaita** (Archivos, Texto, Ajustes de GNOME...) es parte de su contenido (el menú, las pestañas, buscar): sin ella la app pierde esos botones, así que queda, sin botones de ventana. Lo mismo la barra de pestañas de Firefox y de Chromium. En **Hyprland** no hace falta nada: no dibuja barras de título y le pide a las apps que no las dibujen (sin probar desde acá).
