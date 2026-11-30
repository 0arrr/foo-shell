# Lanzador

Tiene una pestaña por tipo de cosa (aplicaciones, ventanas, archivos, emojis y paquetes) y ejecuta comandos. Decisiones: [ADR 0008](adr/0008-launcher.md) (aplicaciones), [ADR 0010](adr/0010-lanzador-ventanas-archivos-comandos.md) (ventanas, archivos y comandos), [ADR 0011](adr/0011-lanzador-pestanas-y-paquetes.md) (pestañas y paquetes) y [ADR 0012](adr/0012-lanzador-emojis.md) (emojis).

## En la pantalla

Se abre con `foo launcher toggle`, con el botón de búsqueda de la barra, o con la tecla que le asignes en tu compositor ([compositors/](../compositors/README.md)). Aparece en el monitor enfocado.

| Tecla | Qué hace |
|---|---|
| escribir | busca en la pestaña activa (sin distinguir mayúsculas ni acentos) |
| Tab y Shift+Tab | pestaña siguiente y anterior (dan la vuelta); también se puede hacer clic |
| ↑ ↓, Ctrl+P y Ctrl+N | elegir |
| Enter | activa la elegida (lanza, enfoca, abre o ejecuta, según el tipo) |
| Esc o un clic afuera | cierra |
| clic en un resultado | lo lanza |

Con el campo vacío se muestran las aplicaciones más usadas. Cuántos resultados se ven lo decide `launcher.results` ([config.md](config.md)).

## Pestañas

| Pestaña | Qué busca | Al activar |
|---|---|---|
| **Aplicaciones** | las aplicaciones instaladas (con el campo vacío, las más usadas) | la lanza |
| **Ventanas** | las ventanas abiertas (con el campo vacío, todas) | enfoca la ventana; si está en otro workspace, cambia a ese |
| **Archivos** | archivos y carpetas, por nombre | lo abre con la aplicación que corresponda |
| **Emojis** | emojis, por nombre o palabra clave (en español o inglés) | lo pega en la ventana donde estabas (y lo deja en el portapapeles) |
| **Paquetes** | paquetes de los repositorios de tu distribución (pacman, apt, dnf o zypper), del AUR (Arch) y de Flatpak | lo instala en segundo plano (pide la contraseña con `pkexec`), o muestra su información si ya está instalado |

Tab y Shift+Tab pasan de una a otra, y la última que usaste se recuerda mientras la shell esté corriendo.

**Prefijos.** Escribir uno al principio salta a su pestaña y se saca del campo: `w ` Ventanas, `f ` Archivos, `e ` Emojis, `p ` Paquetes. `>` y `>>` ejecutan un comando desde cualquier pestaña:

| Se escribe | Qué pasa |
|---|---|
| `> comando` | ofrece ejecutarlo en segundo plano |
| `>> comando` | ofrece ejecutarlo dentro de un terminal |

Cada resultado muestra una etiqueta a la derecha (`ventana`, `archivo`, `carpeta`, `comando`, y en los paquetes `instalado`, `Repo`, `CachyOS`, `AUR` o `Flatpak`). `w`, `f` o `p` sin el espacio no son un prefijo: pueden ser el comienzo de un nombre.

Sin pestaña (en el CLI, `foo launcher search texto`) se mezclan aplicaciones y ventanas, y si escribís el nombre de una aplicación que ya está abierta su ventana aparece antes que la aplicación.

### Archivos

Un índice de nombres, en memoria. Se arma la primera vez que buscás un archivo (verás "Indexando archivos…" unos instantes y la lista aparece sola) y se refresca cada 10 minutos. Cada palabra puede coincidir con el nombre del archivo o con la ruta de su carpeta: `f facturas 2024` encuentra `Facturas/factura-2024.pdf`, y gana lo que coincide por el nombre. Hace falta escribir al menos dos letras.

- **Qué recorre:** tu carpeta personal, o las de `launcher.files.roots`. No entra en carpetas ocultas (las que empiezan con punto), ni sigue enlaces simbólicos, ni mira dentro de `node_modules`, `target`, `__pycache__`, `venv` ni `site-packages`. Baja hasta 10 niveles y se detiene en 300 000 entradas.
- **Privacidad:** el índice vive solo en la memoria de `food`; no se guarda en disco. `foo config set launcher.files.enabled false` lo apaga: no se recorre ninguna carpeta.
- **Qué no hace:** no mira el contenido de los archivos, solo sus nombres.

### Emojis

Una cuadrícula de 8 columnas con los emojis (1923, con banderas y secuencias como 👨‍💻; sin variantes de tono de piel). Escribí en español o en inglés, con o sin acentos: `fuego`, `red heart`, `argentina`, `corazon`. Cada palabra tiene que coincidir con el nombre o con una palabra clave, y una palabra entera gana a un nombre que solo empieza con ella (`cara` encuentra caras antes que un caracol). Con el campo vacío salen primero los que más usás y después todos, en el orden de Unicode.

- **Teclado:** ↑ ↓ saltan una fila, ← → un emoji (en esta pestaña ← → no mueven el cursor del texto), Enter lo pega y cierra. Abajo se ve el nombre del seleccionado.
- **Pegar:** Enter copia el emoji al portapapeles (con `wl-copy`, del paquete `wl-clipboard`) y, 200 ms después de cerrarse el lanzador, lo **escribe** en la ventana donde estabas con `wtype` (hace falta tenerlo instalado). Escribirlo y no simular Ctrl+V sirve también en los terminales. Si no hay `wtype`, o el compositor no soporta el teclado virtual, el emoji queda **copiado** y se pega con Ctrl+V. Funciona en niri y en Hyprland; no hay alternativa para X11 porque foo es solo para Wayland. Si el emoji cae en el lanzador y se pierde, la espera de 200 ms es poca para tu equipo: `FOO_PASTE_DELAY_MS=400` en el entorno de `foo`. Ver el [ADR 0018](adr/0018-pegar-emojis.md).
- **Fuente:** para verlos hace falta una fuente de emojis a color (por ejemplo `noto-fonts-emoji`). Si no hay, la pestaña avisa y los emojis se ven como cuadros.
- **Datos:** `crates/foo-apps/data/emoji.tsv`, generado por `tools/gen_emoji.py` a partir de Unicode y CLDR (licencia de Unicode); ver el [README de los datos](../crates/foo-apps/data/README.md).

### Paquetes

Busca en lo que tengas instalado, todo a la vez:

| Fuente | Cuándo | Cómo busca |
|---|---|---|
| **Repositorios** | siempre, con el gestor de tu distribución: `pacman` (Arch y derivadas), `apt` (Debian, Ubuntu...), `dnf` (Fedora...) o `zypper` (openSUSE) | la caché local del gestor, sin refrescarla |
| **AUR** | en Arch, si tenés `yay` o `paru` | `yay -Ssa` o `paru -Ssa` (hace falta red) |
| **Flatpak** | si tenés `flatpak` | `flatpak search` en los remotos que hayas configurado |

Si una fuente falla, las demás salen igual con un aviso. Ordena por qué tan bien coincide el nombre; a igual coincidencia, primero los de repositorio, después los del AUR y al final los de Flatpak. Hacen falta al menos dos letras. Detalles y decisiones: [ADR 0016](adr/0016-paquetes-de-otras-distros.md).

- **Instalar** (Enter sobre un paquete que no está instalado) lo hace **en segundo plano**, sin terminal y sin preguntar: `pkexec pacman -S --needed --noconfirm`, `pkexec apt-get install -y`, `pkexec dnf install -y` o `pkexec zypper --non-interactive install`, según tu distribución. Los del AUR, con `yay` o `paru` (`--noconfirm --sudo pkexec`). Los de Flatpak, con `flatpak install -y`: si la instalación es del sistema, Flatpak le pide la autorización a polkit. La contraseña la pide `pkexec` con el agente de polkit de tu sesión: la shell de foo trae el suyo ([ADR 0014](adr/0014-agente-de-polkit.md)). Un paquete del AUR pide la contraseña **2 veces** (una para el ayudante que hace los pasos livianos y otra para instalar el archivo compilado; 5 veces si `foo` no está instalado en un lugar de root). Ver el [ADR 0015](adr/0015-ayudante-privilegiado-del-aur.md). Una notificación avisa al empezar y otra al terminar; la salida queda en `install-<nombre>.log` en la carpeta de estado de foo. **Con `--noconfirm` no ves el `PKGBUILD`** de los paquetes del AUR; para revisarlo, instalá con `foo package install --aur --terminal <nombre>`. Ver el [ADR 0013](adr/0013-instalar-paquetes-en-segundo-plano.md).
- **Ya instalado** (etiqueta `instalado`): Enter muestra su información (`pacman -Qi`, `apt show`, `dnf info`, `zypper info` o `flatpak info`).

### Comandos

Con `>` lo escrito se ejecuta tal cual con `sh -c` (tuberías, variables y comillas incluidas), parado en tu carpeta personal. **No pide confirmación**: es lo mismo que escribirlo en un terminal.

## Desde la terminal

```sh
foo apps                    # todas, ordenadas por uso y nombre
foo apps navegador          # las que coinciden, mejores primero
foo apps foto --limit 5 --json
foo launch firefox          # por identificador (con o sin .desktop) o por nombre exacto
foo launcher toggle         # abre o cierra la ventana (también open y close)
foo launcher search "w kitty"   # la misma búsqueda que ve la ventana (necesita food)
foo launcher search "f informe" --json
foo launcher search kitty --tab packages   # lo de una pestaña (apps, windows, files, emoji, packages)
foo emoji search fuego      # emojis por nombre o palabra clave (no necesita food)
foo emoji copy 🔥           # lo copia al portapapeles (solo emojis de la tabla)
foo emoji paste 🔥          # lo copia y lo escribe en la ventana enfocada (con wtype)
foo package search kitty    # paquetes del gestor de tu distribución, del AUR y de Flatpak (no necesita food)
foo package install kitty   # lo instala en segundo plano con pkexec (--aur para uno del AUR, --flatpak para uno de Flatpak, --terminal para verlo todo)
foo package info kitty      # información de un paquete instalado, en un terminal (--flatpak si es de Flatpak)
foo focus window 12         # enfoca una ventana (el id sale de `foo windows`)
foo open ~/Documentos/informe.pdf   # abre un archivo o carpeta con xdg-open
foo run "ls -la | wc -l"    # ejecuta un comando de shell, desacoplado
foo run --terminal htop     # lo mismo, dentro de un terminal
```

`foo apps --json` devuelve una lista de `{ "id", "name", "generic_name", "comment", "icon", "exec", "terminal" }`. `foo launcher search --json` devuelve `{ "results": [...], "note": ... }`, y cada resultado es `{ "kind", "title", "subtitle", "icon", "action", "tag" }`: `action` son los argumentos de `foo` que lo activan (`["launch", "firefox.desktop"]`, `["focus", "window", "12"]`, `["open", "/ruta"]`, `["run", "ls"]`, `["package", "install", "kitty"]`, `["package", "install", "--flatpak", "org.mozilla.firefox"]`) y `tag` una etiqueta corta opcional (`instalado`, `AUR`, `Flatpak`...). Un emoji trae el emoji en `title`, su nombre en `subtitle` y `["emoji", "paste", "🔥"]` en `action`. `foo emoji search --json` devuelve `[{ "emoji", "name", "name_en", "group" }]`. `foo package search --json` devuelve `{ "packages": [{ "name", "repo", "version", "description", "installed", "source" }], "notes": [...] }` (`source` es `repo`, `aur` o `flatpak`; en Flatpak `name` es el ID de la aplicación). `foo launch` sale con código 1 si la aplicación no existe o no se pudo lanzar, y con 2 si el nombre es ambiguo. `foo launcher` sale con 1 si `food` no está corriendo.

## Qué aplicaciones aparecen

Las entradas `.desktop` de `$XDG_DATA_HOME/applications` (por defecto `~/.local/share/applications`), de cada carpeta de `$XDG_DATA_DIRS` (por defecto `/usr/local/share` y `/usr/share`) y las exportaciones de Flatpak. Un archivo del usuario tapa al del sistema con el mismo nombre. No aparecen las que tienen `NoDisplay=true`, `Hidden=true`, las que son de otro escritorio (`OnlyShowIn`/`NotShowIn` contra `XDG_CURRENT_DESKTOP`) y las que tienen un `TryExec` que no existe. Los nombres y comentarios salen en el idioma del sistema si el archivo los trae traducidos.

`food` detecta solo cuando se instala o se borra una aplicación (revisa las carpetas cada 2 segundos).

## Cómo ordena

Cada palabra de la búsqueda tiene que coincidir con algo de la aplicación. El nombre pesa más que el tipo, las palabras clave, el programa y el comentario. Un prefijo gana a una palabra del medio, y esta a un texto que solo la contiene; en el nombre también valen las letras sueltas en orden (`ffx` encuentra Firefox). Entre coincidencias parecidas gana la que más se usa y la lanzada más recientemente.

## Aplicaciones que piden terminal

Las que tienen `Terminal=true` se lanzan dentro de un terminal. Se usa `launcher.terminal`; si está vacío, `$TERMINAL`; y si no, el primero que haya de `foot`, `kitty`, `alacritty`, `wezterm`, `ghostty`, `gnome-terminal`, `konsole` y `xterm`. Con un solo programa se le agrega `-e` (`--` en `gnome-terminal`, `start --` en `wezterm`); con varias palabras (`foot -a foo -e`) se usa tal cual como prefijo.

## Historial

`~/.local/state/foo/launcher.json` (o `$XDG_STATE_HOME/foo/`; `FOO_STATE_DIR` cambia la carpeta). Guarda hasta 500 aplicaciones. Si se borra, el orden vuelve a ser alfabético. No guarda lo que escribís en la búsqueda.

## Todavía no

Buscar dentro del contenido de los archivos; archivos ocultos; íconos por tipo de archivo; las acciones extra de una aplicación (`Actions=`); abrir direcciones web con una aplicación; que los archivos, ventanas, comandos y paquetes suban por uso (solo lo hacen las aplicaciones); elegir el tono de piel.
