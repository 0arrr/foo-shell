# Lanzador

Es el de los artboards «Launcher» (aplicaciones, emojis y paquetes) y «LauncherInstall» (instalar con polkit adentro del lanzador y el portapapeles de cliphist) del canvas de diseño: una tarjeta de 640 px con el campo de búsqueda, las pestañas, los resultados y un pie que dice qué hace Enter. Decisión: [ADR 0016](adr/0016-launcher-from-design.md).

## En la pantalla

Se abre con `foo launcher toggle`, con el botón de búsqueda de la barra, o con la tecla que le asignes en tu compositor ([compositors/](../compositors/README.md)). Aparece en el monitor enfocado. `foo launcher toggle emoji` (o `clipboard`, `packages`…) lo abre en esa pestaña; si ya está abierto en otra, cambia de pestaña en vez de cerrarse.

| Tecla | Qué hace |
|---|---|
| escribir | busca en la pestaña activa (sin distinguir mayúsculas ni acentos) |
| Ctrl+1, Ctrl+2… | va a esa pestaña (el pie dice cuántas hay); también Tab y Shift+Tab, o un clic |
| ↑ ↓, Ctrl+P y Ctrl+N | elegir (en los emojis, ← → también) |
| Enter | activa la elegida: abre la aplicación, copia el emoji, instala el paquete, copia la entrada del portapapeles |
| Supr | en Portapapeles, borra la entrada elegida del historial |
| Esc o un clic afuera | cierra |

La primera vez se abre en la pestaña de `launcher.tab` (`apps`, `emoji`, `packages` o `clipboard`); después, en la última que usaste, mientras la shell esté corriendo. Cuántos resultados se ven lo decide `launcher.results` ([config.md](config.md)).

Con el **clic derecho** en una aplicación se abre un menú con «Fijar en el dock» o «Quitar del dock» (`foo dock pin|unpin`, [dock.md](dock.md)).

## Pestañas

| Pestaña | Prefijo | Qué busca | Enter |
|---|---|---|---|
| **Aplicaciones** | | las aplicaciones instaladas (con el campo vacío, las más usadas); el pie dice cuántas coinciden | la abre |
| **Emojis** | `:` | emojis, por nombre o palabra clave (en español o inglés) | lo copia o lo escribe, según `launcher.emoji` |
| **Paquetes** | `!` | paquetes de los repositorios de tu distribución, del AUR y de Flatpak | lo instala ahí mismo, pidiendo la contraseña adentro del lanzador |
| **Portapapeles** | `;` | el historial de `cliphist` (solo si está instalado y `launcher.clipboard` no está apagado) | lo vuelve a copiar |

Escribir un prefijo al principio salta a su pestaña y se saca del campo: `:fuego` busca emojis desde Aplicaciones. El cartelito a la derecha del campo los recuerda.

Las iniciales de colores al lado de cada aplicación son las del diseño (cinco tonos que salen del tema: `primary_container`, `tertiary_container`, `secondary_container`, `cyan_container` y `olive_container`).

### Lo que foo tenía y el diseño no: `launcher.extras`

Apagado por defecto. `foo config set launcher.extras true` suma:

- las pestañas **Ventanas** (enfoca una ventana abierta; si está en otro workspace, cambia a ese) y **Archivos** (abre un archivo o carpeta con su aplicación);
- los prefijos `w ` (ventanas), `f ` (archivos), `e ` (emojis), `p ` (paquetes), y `> comando` / `>> comando` para ejecutar un comando en segundo plano o dentro de un terminal (con `sh -c`, parado en tu carpeta personal y **sin pedir confirmación**);
- los íconos de las aplicaciones en vez de las iniciales;
- Enter sobre un paquete instalado muestra su información (`pacman -Qi`, `apt show`, `flatpak info`…) en un terminal.

Sin `extras`, `w kitty` o `> ls` se buscan tal cual.

### Emojis

Una cuadrícula de 10 columnas con los emojis (1923, con banderas y secuencias como 👨‍💻; sin variantes de tono de piel). Escribí en español o en inglés, con o sin acentos: `fuego`, `red heart`, `argentina`, `corazon`. Cada palabra tiene que coincidir con el nombre o con una palabra clave, y una palabra entera gana a un nombre que solo empieza con ella. Con el campo vacío salen primero los que más usás y después todos, en el orden de Unicode. Abajo se ve el elegido con su nombre.

- **Teclado:** ↑ ↓ saltan una fila, ← → un emoji (en esta pestaña ← → no mueven el cursor del texto).
- **Qué hace Enter:** `launcher.emoji = copy` (por defecto, como el diseño: «Enter copia») lo deja en el portapapeles con `wl-copy` (del paquete `wl-clipboard`). `launcher.emoji = type` además lo **escribe** en la ventana donde estabas con `wtype`, 200 ms después de cerrarse el lanzador; si no hay `wtype`, o el compositor no soporta el teclado virtual, queda copiado. Si el emoji cae en el lanzador y se pierde, la espera es poca para tu equipo: `FOO_PASTE_DELAY_MS=400` en el entorno de `foo`.
- **Fuente:** para verlos hace falta una fuente de emojis a color (por ejemplo `noto-fonts-emoji`). Si no hay se ven como cuadros (food avisa, pero el aviso solo se ve cuando no hay resultados: el diseño no tiene lugar para avisos).
- **Datos:** `crates/foo-apps/data/emoji.tsv`, generado por `tools/gen_emoji.py` a partir de Unicode y CLDR (licencia de Unicode); ver el [README de los datos](../crates/foo-apps/data/README.md).

### Paquetes

Busca en lo que tengas instalado, todo a la vez:

| Fuente | Cuándo | Cómo busca |
|---|---|---|
| **Repositorios** | siempre, con el gestor de tu distribución: `pacman` (Arch y derivadas), `apt` (Debian, Ubuntu...), `dnf` (Fedora...) o `zypper` (openSUSE) | la caché local del gestor, sin refrescarla |
| **AUR** | en Arch, si tenés `yay` o `paru` y `launcher.packages.aur` está prendido | `yay -Ssa` o `paru -Ssa` (hace falta red) |
| **Flatpak** | si tenés `flatpak` y `launcher.packages.flatpak` está prendido | `flatpak search` en los remotos que hayas configurado |

Hacen falta al menos `launcher.packages.min_chars` letras (2 por defecto). Si una fuente falla, las demás salen igual. Ordena por qué tan bien coincide el nombre (nombre exacto, después los que empiezan con lo que escribiste, después los que lo tienen adentro y por último los que solo lo mencionan en la descripción). Dentro de cada grupo, el orden de fuentes es: **repositorios de CachyOS** (`cachyos`, `cachyos-v3`...), **repositorios oficiales** (`core`, `extra`, `multilib`...), **AUR** y al final **Flatpak**; a igual fuente, el nombre más corto primero. Cada fila muestra el repositorio (`extra`, `aur`, `Flathub`…) y la descripción.

**Cuánto tarda:** en Arch, `food` arma al arrancar un índice en memoria con todos los paquetes de los repositorios de pacman (unos 16 000, ~7 MB; `pacman -Ss .` una vez) y busca ahí: 20 a 30 ms, aunque la CPU esté lenta (antes cada búsqueda lanzaba `pacman -Ss`, que con la CPU a 600 MHz tardaba más de un segundo). El índice se rehace solo, en segundo plano, cuando cambian las bases (se instala o quita un paquete, `pacman -Sy`); hasta que está listo (el primer segundo después de arrancar `food`), se busca con `pacman -Ss` como antes. El AUR y Flatpak dependen de la red y tardan más de un segundo. Por eso el lanzador pide dos búsquedas a la vez: la rápida (`"fast": true` en el pedido `launcher_search` de `food`, solo repositorios) se muestra enseguida, y la completa la reemplaza cuando llega, con los del AUR y Flatpak ya ordenados. Si la completa llega primero, la rápida se descarta. `food` guarda cada búsqueda con el AUR y Flatpak un rato, así que repetirla (borrar una letra y volver a escribirla) es instantáneo. `foo package search` (el CLI) no usa el índice: es un programa que arranca y termina, y lanza `pacman -Ss`.

**Instalar** (Enter o el botón «Instalar») lo hace en segundo plano y **adentro del lanzador**: abajo de la lista aparece la instalación, que primero espera la autorización, después pide tu contraseña (el pedido de polkit se muestra en la tarjeta, no en una ventana aparte), y mientras instala muestra el avance y las últimas líneas de la salida. Al terminar, «Listo» la cierra y la fila pasa a «Instalado». Mientras hay una instalación, los demás «Instalar» quedan apagados.

- La contraseña va directo del campo al agente de polkit de la shell: no pasa por `food` ni por `foo`, no se guarda y el campo se vacía enseguida. Si es incorrecta, el campo tiembla y lo dice. «Cancelar» rechaza el pedido (o, si polkit todavía no preguntó, lo rechaza cuando pregunte).
- Si cerrás el lanzador, la instalación sigue: si polkit pregunta con el lanzador cerrado, sale la ventana de siempre ([polkit/AuthDialog.qml](../shell/polkit/AuthDialog.qml)). Al volver a abrirlo se ve cómo va.
- Los comandos: `pkexec pacman -S --needed --noconfirm`, `pkexec apt-get install -y`, `pkexec dnf install -y` o `pkexec zypper --non-interactive install`, según tu distribución. Los del AUR, con `yay` o `paru` (`--noconfirm --sudo pkexec`, o con el ayudante privilegiado: 2 contraseñas). Los de Flatpak, con `flatpak install -y` (si la instalación es del sistema, Flatpak le pide la autorización a polkit). **Con `--noconfirm` no ves el `PKGBUILD`** de los paquetes del AUR; para revisarlo, `foo package install --aur --terminal <nombre>`.
- El avance es una estimación: con pacman sigue sus etapas (`(1/3) …`); con `yay` o `flatpak`, la cantidad de líneas. Una notificación avisa al empezar y otra al terminar; la salida queda en `install-<nombre>.log` (y el estado en `install-<nombre>.state`) en la carpeta de estado de foo.

**Quitar** (en un paquete instalado) hace lo mismo con `pkexec pacman -R --noconfirm` (o `apt-get remove -y`, `dnf remove -y`, `zypper --non-interactive remove`, `flatpak uninstall -y`): quita solo ese paquete, sin sus dependencias. Registro: `remove-<nombre>.log`.

### Portapapeles

El historial de [cliphist](https://github.com/sentriz/cliphist), lo más nuevo primero. Lo que copiás lo guarda `foo-clipboard.service` (`wl-paste --watch cliphist store`), que el instalador habilita junto con food y la shell; si la sesión ya corre su propio `wl-paste --watch cliphist store`, la unidad no arranca otro. Para no guardar historial: `systemctl --user disable --now foo-clipboard.service`. Sin `cliphist` instalado la pestaña no aparece.

Cada entrada muestra qué es: texto, un comando o una dirección (en monoespaciada), un color (`#D0BCFF`) o una imagen (con su formato, tamaño y medidas). Enter la vuelve a copiar (`cliphist decode | wl-copy`) y cierra; Supr la borra del historial (`cliphist delete`). **cliphist no guarda cuándo se copió cada cosa**, así que no se muestra hace cuánto (el artboard dice «hace 2 min»).

### Archivos (con `launcher.extras`)

Un índice de nombres, en memoria. Se arma la primera vez que buscás un archivo (verás «Indexando archivos…» unos instantes y la lista aparece sola) y se refresca cada 10 minutos. Cada palabra puede coincidir con el nombre del archivo o con la ruta de su carpeta: `facturas 2024` encuentra `Facturas/factura-2024.pdf`, y gana lo que coincide por el nombre. Hace falta escribir al menos dos letras.

- **Qué recorre:** tu carpeta personal, o las de `launcher.files.roots`. No entra en carpetas ocultas (las que empiezan con punto), ni sigue enlaces simbólicos, ni mira dentro de `node_modules`, `target`, `__pycache__`, `venv` ni `site-packages`. Baja hasta 10 niveles y se detiene en 300 000 entradas.
- **Privacidad:** el índice vive solo en la memoria de `food`; no se guarda en disco. `foo config set launcher.files.enabled false` lo apaga: no se recorre ninguna carpeta.
- **Qué no hace:** no mira el contenido de los archivos, solo sus nombres.
- Antes, en la pestaña Archivos se quedaba «Indexando archivos…» para siempre: `food` solo armaba el índice cuando la búsqueda traía el prefijo `f `, y la UI lo saca y manda la pestaña. Ahora mira la pestaña (ADR 0016).

## Desde la terminal

```sh
foo apps                    # todas, ordenadas por uso y nombre
foo apps navegador          # las que coinciden, mejores primero
foo apps foto --limit 5 --json
foo launch firefox          # por identificador (con o sin .desktop) o por nombre exacto
foo launcher toggle         # abre o cierra la ventana (también open y close; con una pestaña: toggle emoji)
foo launcher search ":fuego"   # la misma búsqueda que ve la ventana (necesita food)
foo launcher search "!kitty" --json
foo launcher search kitty --tab packages   # lo de una pestaña (apps, emoji, packages, clipboard; windows y files con extras)
foo emoji search fuego      # emojis por nombre o palabra clave (no necesita food)
foo emoji copy 🔥           # lo copia al portapapeles (solo emojis de la tabla)
foo emoji paste 🔥          # lo copia y lo escribe en la ventana enfocada (con wtype)
foo package search kitty    # paquetes del gestor de tu distribución, del AUR y de Flatpak (no necesita food)
foo package install kitty   # lo instala en segundo plano con pkexec (--aur para uno del AUR, --flatpak para uno de Flatpak, --terminal para verlo todo)
foo package info kitty      # información de un paquete instalado, en un terminal (--flatpak si es de Flatpak)
foo package remove kitty    # lo quita en segundo plano con pkexec (--flatpak si es de Flatpak)
foo package status kitty --json   # cómo va la instalación (--remove: la quitada)
foo clipboard list --json   # el historial de cliphist (también: foo clipboard list texto --limit 5)
foo clipboard copy 41       # vuelve a copiar esa entrada
foo clipboard delete 41     # la borra del historial
foo focus window 12         # enfoca una ventana (el id sale de `foo windows`)
foo open ~/Documentos/informe.pdf   # abre un archivo o carpeta con xdg-open
foo run "ls -la | wc -l"    # ejecuta un comando de shell, desacoplado
foo run --terminal htop     # lo mismo, dentro de un terminal
```

`foo apps --json` devuelve una lista de `{ "id", "name", "generic_name", "comment", "icon", "exec", "terminal" }`. `foo launcher search --json` devuelve `{ "results": [...], "note": ..., "total": N }` (`total`, solo en Aplicaciones: cuántas coinciden aunque se muestren menos), y cada resultado es `{ "kind", "title", "subtitle", "icon", "action", "tag" }` más, si corresponde, `secondary`, `package` y `clip`: `action` son los argumentos de `foo` que lo activan (`["launch", "firefox.desktop"]`, `["focus", "window", "12"]`, `["open", "/ruta"]`, `["run", "ls"]`, `["package", "install", "kitty"]`, `["package", "install", "--flatpak", "org.mozilla.firefox"]`, `["clipboard", "copy", "41"]`), `secondary` la otra acción (`["package", "remove", "kitty"]` en un paquete instalado, `["clipboard", "delete", "41"]` en el portapapeles), `package` los datos del paquete (como en `foo package search`) y `clip` qué es una entrada del portapapeles (`text`, `code`, `color` o `image`). `tag` es una etiqueta corta opcional (`instalado`, `AUR`, `Flatpak`...). `kind` es `app`, `window`, `file`, `folder`, `command`, `package`, `emoji` o `clip`. Un emoji trae el emoji en `title`, su nombre en `subtitle` y `["emoji", "copy", "🔥"]` en `action` (`paste` con `launcher.emoji = type`). `foo package status --json` devuelve `{ "name", "job" (install o remove), "state" (none, running, done, failed o cancelled), "progress" (0 a 100), "lines" (las últimas 6 de la salida; la primera es el comando, con `$ `), "log" }`. `foo clipboard list --json` devuelve `[{ "id", "kind", "preview", "format", "size", "dimensions" }]`. `foo emoji search --json` devuelve `[{ "emoji", "name", "name_en", "group" }]`. `foo package search --json` devuelve `{ "packages": [{ "name", "repo", "version", "description", "installed", "source" }], "notes": [...] }` (`source` es `repo`, `aur` o `flatpak`; en Flatpak `name` es el ID de la aplicación). `foo launch` sale con código 1 si la aplicación no existe o no se pudo lanzar, y con 2 si el nombre es ambiguo. `foo launcher` sale con 1 si `food` no está corriendo.

## Qué aplicaciones aparecen

Las entradas `.desktop` de `$XDG_DATA_HOME/applications` (por defecto `~/.local/share/applications`), de cada carpeta de `$XDG_DATA_DIRS` (por defecto `/usr/local/share` y `/usr/share`) y las exportaciones de Flatpak. Un archivo del usuario tapa al del sistema con el mismo nombre. No aparecen las que tienen `NoDisplay=true`, `Hidden=true`, las que son de otro escritorio (`OnlyShowIn`/`NotShowIn` contra `XDG_CURRENT_DESKTOP`) y las que tienen un `TryExec` que no existe. Los nombres y comentarios salen en el idioma del sistema si el archivo los trae traducidos.

`food` detecta solo cuando se instala o se borra una aplicación (revisa las carpetas cada 2 segundos).

## Cómo ordena

Cada palabra de la búsqueda tiene que coincidir con algo de la aplicación. El nombre pesa más que el tipo, las palabras clave, el programa y el comentario. Un prefijo gana a una palabra del medio, y esta a un texto que solo la contiene; en el nombre también valen las letras sueltas en orden (`ffx` encuentra Firefox). Entre coincidencias parecidas gana la que más se usa y la lanzada más recientemente.

## Aplicaciones que piden terminal

Las que tienen `Terminal=true` se lanzan dentro de un terminal. Se usa `launcher.terminal`; si está vacío, `$TERMINAL`; y si no, el primero que haya de `foot`, `kitty`, `alacritty`, `wezterm`, `ghostty`, `gnome-terminal`, `konsole` y `xterm`. Con un solo programa se le agrega `-e` (`--` en `gnome-terminal`, `start --` en `wezterm`); con varias palabras (`foot -a foo -e`) se usa tal cual como prefijo.

`foo launcher terminals --json` da esa lista con cuáles están instalados (en el `PATH`), para que Ajustes ofrezca solo los que hay: `[{"id": "kitty", "name": "kitty", "installed": true}, …]`. `id` es lo que va en `launcher.terminal`; `name` es el nombre del programa (una marca: no se traduce).

## Historial

`~/.local/state/foo/launcher.json` (o `$XDG_STATE_HOME/foo/`; `FOO_STATE_DIR` cambia la carpeta). Guarda hasta 500 aplicaciones. Si se borra, el orden vuelve a ser alfabético. No guarda lo que escribís en la búsqueda.

## Todavía no

Un atajo propio para Emojis y Portapapeles (el diseño propone Super+. y Super+V, pero en la configuración de niri que trae foo ya están usados); la hora de cada entrada del portapapeles (cliphist no la guarda); buscar dentro del contenido de los archivos; archivos ocultos; íconos por tipo de archivo; las acciones extra de una aplicación (`Actions=`); abrir direcciones web con una aplicación; que los archivos, ventanas, comandos y paquetes suban por uso (solo lo hacen las aplicaciones); elegir el tono de piel.
