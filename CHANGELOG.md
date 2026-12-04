# Cambios

## Sin publicar

## 0.3.1 — 2026-12-03

- **Paquetes del lanzador: los de los repositorios se buscan en memoria (20 a 30 ms).** `pacman -Ss` tarda más de un segundo cuando la CPU está lenta (a 600 MHz se midió 1,07 s) y la búsqueda rápida del cambio anterior no se notaba. Ahora `food` arma al arrancar un índice con todos los paquetes de los repositorios de pacman (~16 000, ~7 MB de memoria) y filtra ahí; se rehace solo en segundo plano cuando cambian las bases de pacman (instalar o quitar un paquete, `pacman -Sy`) y, hasta que está listo, se usa `pacman -Ss` como antes. El resultado es el mismo que el de `pacman -Ss` (hay un test contra el `pacman` real: `cargo test -p foo-apps -- --ignored`). El CLI `foo package search` no cambia.
- **Paquetes del lanzador: los de los repositorios aparecen enseguida.** El AUR tarda 1 s o más (es la red del AUR, no `paru`), y hasta ahora la lista esperaba a todo. Ahora el lanzador pide primero una búsqueda rápida solo de repositorios (~0,1 s) y, en paralelo, la completa, que reemplaza a la rápida cuando llega con los del AUR y Flatpak. Además espera 180 ms (antes 350) después de escribir. `launcher_search` suma el campo opcional `fast`. Probado con un `food` de desarrollo aislado (121 ms la rápida y ~1,1 s la completa) y contra el `food` real ya instalado; el cambio de la interfaz (QML) no se vio a ojo en pantalla.
- **Paquetes del lanzador: los nombres con guion (`android-studio`) ya aparecen del AUR.** Al AUR se le pasaba el texto escapado como regex (`android\-studio`), y `paru -Ssa` con eso no devuelve nada (`pacman -Ss` sí lo entiende). Ahora `yay` y `paru` reciben los términos tal cual, con `--` adelante.
- **Paquetes del lanzador: primero CachyOS, después los repositorios oficiales y al final el AUR.** Antes el puntaje del nombre pasaba por encima de la fuente, y un paquete de CachyOS con el nombre unas letras más largo (`steamdeck-dsp`) salía detrás de todo el AUR. Ahora se agrupa por tipo de coincidencia (nombre exacto, empieza con, contiene, solo descripción) y dentro de cada grupo van CachyOS (`cachyos`, `cachyos-v3`...), el resto de los repositorios, el AUR y Flatpak. Probado con `cargo test` y con búsquedas reales (`steam`, `firefox`, `kitty`).
- **`Mod+Esc` vuelve a abrir el menú de energía en niri**, además de `Mod+Supr` (que sigue igual). Si tu `config.kdl` tiene el `Mod+Esc` por defecto de niri (`toggle-keyboard-shortcuts-inhibit`), `fooos setup` lo comenta con `// foo:` y deja una copia en `config.kdl.foo-backup`.

## 0.3.0 — 2026-12-03

- **Repositorio nuevo y clave de firma nueva**: foo vive en [0arrr/foo-shell](https://github.com/0arrr/foo-shell) y los paquetes de `[foo]` se bajan de sus Releases. La clave que los firma es otra (huella `C5DE6D8BB96F353509003FC01B5FCB974D21E640`, en `packaging/keys/foo.asc`): quien ya tenía `[foo]` de antes tiene que reinstalar con `curl -fsSL https://0arrr.github.io/foo-shell/install.sh | sh` para que pacman confíe en la clave nueva.
- Incluye todo lo de abajo (identidad nueva, página rehecha, barra en cualquier borde).

- **Nueva identidad: «foo» y la manito**: el logo es la palabra `foo` en píxeles (azul → violeta) y la manito 🤘 (naranja → rosa) del instalador de [foo-installer](https://github.com/0arrr/foo-installer), con la paleta Tokyo Night. Sale de los mismos píxeles que el instalador: `python3 tools/make-logo.py` regenera `branding/*.svg` y los de la página. Reemplaza al 福 como ícono. [ADR 0038](docs/adr/0038-rebrand-logo-and-site.md).
- **La página del proyecto, rehecha**: portada oscura con el logo grande, el comando de instalación a la vista, capturas reales y los tres caminos de instalación, al estilo de omarchy.org (ideas de diseño, nada de su código ni de sus textos); la guía pasa a `guide/index.html`. Mismo estilo en el instructivo, la referencia y los ADR.
- **La barra se apaga y va en cualquier borde**: en Ajustes › Barra, «Mostrar la barra» (`bar.enabled`) y «Posición». La barra del diseño ya no queda solo arriba: abajo va espejada y a un costado con las cápsulas apiladas, solo con íconos y la hora en dos renglones; el notch abre los paneles hacia el centro de la pantalla. Si tenías `bar.position` en otro borde con el estilo modular o sólido, ahora ves la barra del diseño ahí (la de antes sigue con `fill` o `notch`). [ADR 0037](docs/adr/0037-bar-toggle-and-edges.md).

## 0.2.0 — 2026-12-03

Lo que entró a `main` después de la 0.1.1. Ninguna migración. Importante: la 0.1.1 sigue publicada con las páginas Foodies, Animaciones y Sistema de Ajustes **vacías** (con `settings.extra_pages` prendido salían sin controles); esta versión las arregla. Sin probar: `cargo fmt`, `cargo clippy` y `cargo test --workspace` (la máquina donde se preparó no tiene `cargo`; los corre la CI), y la actualización desde la 0.1.1 con `foo update` en una VM.

- **El inicio de sesión (SDDM) sigue al fondo del escritorio**: tiene la misma animación (las cinco luces que flotan; un GIF; un video) y, cuando cambiás el fondo, el tema o las animaciones, `food` corre `foo greeter sync --auto` y se actualiza solo, sin contraseña (`foo-sddm enable` deja `theme.conf.user` y `user/` a nombre de tu usuario; `FOO_SDDM_OWNER` para el instalador). Antes solo copiaba una imagen quieta, a mano y con `pkexec`. [ADR 0035](docs/adr/0035-greeter-follows-the-desktop-wallpaper.md).
- **Ajustes: la posición de la barra otra vez**: la página Barra suma «Posición» (Arriba, Abajo, Izquierda, Derecha). El único control estaba en la pestaña vieja que se sacó con el ADR 0031. Fuera de «Arriba» se dibuja la barra de antes, sin notch. [ADR 0034](docs/adr/0034-bar-position-in-settings.md).
- **Ajustes: se sacan las cinco páginas viejas**: ya no están Barra (estilos de antes), Tema/Fondo/Launcher/Notificaciones (avanzados). Quedan las 14 páginas del diseño y, con `settings.extra_pages`, Foodies, Animaciones y Sistema. Se borran sus QML, textos, iconos y los ids que aceptaba `foo settings`. [ADR 0031](docs/adr/0031-remove-legacy-settings-tabs.md).
- **`foo bar` sigue a la barra que se dibuja**: `move`, `reset`, `layout` y `modules` editan `bar.modules` con la barra del diseño (`modular` o `solid`) y `bar.layout` con la de antes. Antes escribían siempre `bar.layout`, que la del diseño no lee, y por eso `foo bar move` no movía nada. `foo bar layout --json` suma `design`, y con la barra del diseño `layout` y `modules` traen los módulos de esa barra. [ADR 0033](docs/adr/0033-bar-move-follows-the-drawn-bar.md).
- **Bar: las posiciones para ubicar un módulo**: `foo bar move <módulo> <start|left|top|center|end|right|bottom|hidden>` expone que un módulo puede ir arriba, abajo, izquierda o derecha (start/left/top y end/right/bottom ya se mapeaban; ahora se dicen en ayuda, uso, error, i18n y docs).
- **Las páginas extra de Ajustes ya no salen vacías**: con `settings.extra_pages` prendido, Foodies, Animaciones, Sistema y las páginas de antes cargaban sin ningún control («SettingToggle is not a type» en el log), porque Quickshell no armaba el índice de tipos de su carpeta. Además, al pasar de una página extra a otra ya no queda el contenido de la anterior.
- **Más aire entre ventanas**: la separación de niri pasa de 4 a 8 px. Llega sola al actualizar (el archivo de colores de foo, que va último, la trae). [ADR 0029](docs/adr/0029-wider-niri-gaps.md).
- **Ir al agente**: un clic en un foodie flotante o en un renglón del panel de agentes enfoca la terminal donde corre ese agente; `Mod+A` va a la del que más te necesita (`foo agent focus`). El clic derecho en un foodie deja fija su etiqueta (antes era el clic). No anda por SSH ni con screen o zellij. [ADR 0028](docs/adr/0028-go-to-the-agent.md).
- **Foodies: flotantes o en la barra, y el tamaño en vivo**: en Ajustes › Foodies, una sola opción «Dónde se ven» (Flotantes, En la barra o Los dos) reemplaza los dos interruptores. El tamaño de los flotantes ahora cambia al momento (antes quedaban cortados hasta reiniciar la shell). [ADR 0027](docs/adr/0027-foodies-placement-and-live-size.md).
- **El borde sigue al fondo sin `fooos setup`**: si no tenés config de niri propia, `food` crea `~/.config/niri/config.kdl` con la de foo y los colores del tema, así el borde de la ventana activa toma el color del fondo (antes quedaba verde fijo). Nunca toca una config que ya tenés. `fooos setup` reconoce la que creó `food` y la rehace con la de niri por defecto. [ADR 0026](docs/adr/0026-food-creates-the-niri-config.md).
- **Atajos por defecto nuevos** ([docs/keybindings.md](docs/keybindings.md), [ADR 0030](docs/adr/0030-default-keybindings-and-tmux.md)):
  - `Mod+Return` abre la terminal en una **sesión nueva de tmux** (sin tmux instalado, una terminal común). `fooos` instala `tmux`.
  - `Mod+H` ajustes, `Mod+F` gestor de archivos, `Mod+Ctrl+F` navegador por defecto, `Mod+W` fondos, `Mod+Supr` menú de energía (antes `Mod+Esc`).
  - `Mod+S` pasa la ventana de mosaico a flotante y al revés; `Mod+T` recorre mosaico → flotante → pantalla completa.
  - `Mod+C`, `Mod+V` y `Mod+X` copian, pegan y cortan (en los terminales, con `Ctrl+Shift`).
  - `Mod+Ctrl+C` abre Claude Code y `Mod+Ctrl+O` OpenCode, cada uno en una terminal nueva.
  - `Mod+Ctrl+P` abre el lanzador en la pestaña de paquetes; `Ctrl+Mod+Space`, el lanzador para abrir una aplicación al lado de la ventana con foco, mitad y mitad.
- **Atajos de niri que se mueven**: `Mod+R` vuelve a los anchos prefijados de niri (los archivos pasan a `Mod+F`), la columna al ancho disponible pasa a `Mod+Ctrl+Shift+F`, centrar las columnas visibles a `Mod+Ctrl+Shift+C` y centrar la columna a `Mod+Shift+C`. Pantalla completa queda en `Mod+Shift+F`, apilar en `Mod+[`/`Mod+]` y la columna de la izquierda en `Mod+←` (`Mod+H` son los ajustes). Si instalaste con `fooos setup`, tus atajos son una copia en `~/.config/niri/`: volvé a correr `fooos setup` para tener los nuevos.
- **Ir al agente con tmux**: `Mod+A` y el clic en un foodie encuentran también a un agente que corre adentro de tmux: saltan a su panel y enfocan la terminal que muestra esa sesión.
- **Comandos nuevos**: `foo terminal --tmux`, `foo terminal -- <programa>`, `foo window cycle`, `foo browser`, `foo edit copy|paste|cut`, `foo launch <aplicación> --beside` y `foo launcher toggle|open --beside`.

## 0.1.1 — 2026-12-01

Lo que entró a `main` después de la 0.1.0. Ninguna migración: si ya guardaste la configuración, tu fondo y tu tema no cambian. Sin probar: el fondo, el verde y los diálogos de GTK en una sesión real, y la actualización desde la 0.1.0 con `foo update` en una VM.

- **Config de niri para quien no tiene una**: el paquete instala `/etc/niri/config.kdl` con los archivos de foo (layout, reglas y atajos). niri la usa cuando no hay `~/.config/niri/config.kdl`, así el primer inicio ya tiene los atajos de foo y no muestra la lista de atajos de niri. **Si niri ya creó su config de fábrica** (por ejemplo, con la 0.1.0), esa sigue mandando: corré `fooos setup` para que incluya los archivos de foo. [ADR 0022](docs/adr/0022-niri-system-config.md).
- **Fondo**: foo dibuja el fondo por defecto (`wallpaper.enabled` en `true`). Sin imagen elegida es el de la bienvenida: las luces que flotan sobre el color base del tema. Si ya guardaste la configuración alguna vez, no cambia nada; si nunca lo hiciste y **usás otro programa de fondos** (`swww`, `swaybg`...), apagá el de foo con `foo wallpaper off`. [ADR 0023](docs/adr/0023-welcome-wallpaper-by-default.md).
- **Verde por defecto**: el tema por defecto pasa a ser `foo-green` (antes `foo`, violeta), también en el inicio de sesión, el anillo de foco de niri y las luces del fondo. Si ya guardaste la configuración, sigue el tema que tenías; el violeta queda en Ajustes › Tema o con `foo theme set foo`. [ADR 0024](docs/adr/0024-green-by-default.md).
- **Sin barras de título**: los diálogos de GTK 3 y 4 ya no tienen barra de encabezado arriba (`gtk-dialogs-use-header=false` en `/etc/xdg`).

## 0.1.0 — 2026-11-30

La primera versión publicada de foo, con la UI de los artboards del diseño Material 3.

- **Núcleo** (`food`, `foo`): el modelo común de compositor (niri primero; Hyprland y Umbriel), configuración, temas con colores para GTK, Qt, kitty y foot, clima de Open-Meteo, pantalla y luz nocturna, red, Bluetooth, sonido por aplicación, notificaciones, energía, atajos, dock, capturas, bloqueo e inactividad. Todo con `--json`.
- **UI** (Quickshell): barra con notch y módulos configurables, ajustes (14 páginas), launcher con emojis, paquetes y portapapeles, notificaciones y OSD, dock, barra de capturas, pantalla de bloqueo, menú de energía, inicio de sesión de SDDM y los foodies (las mascotas de los agentes de IA).
- **Idiomas**: español (rioplatense) e inglés.
- **Instalación**: `fooos` (sobre un Arch instalado o desde el live ISO) y el comando de una línea con el repositorio `[foo]` de paquetes firmados.

Las decisiones están en `docs/adr/`; lo que falta probar, en cada ADR y en `docs/todo.md`.
