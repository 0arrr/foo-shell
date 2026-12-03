# Lecciones aprendidas

Heredadas de Fu (cada una salió de una prueba fallida allá y está en su ADR), con los nombres de foo. Las nuevas se agregan al final de su sección.

Cosas que costaron una prueba fallida. Cada una está también en su ADR.

## Sesión real y pruebas aisladas

- **niri anidado:** `niri -c <config propia>` desde la sesión crea otra ventana con su propio socket (`niri.wayland-N.<pid>.sock`). Buscá el socket nuevo comparando `ls $XDG_RUNTIME_DIR` antes y después, y pasá **siempre** `NIRI_SOCKET=<ese>` a `niri msg`: sin eso le hablás al niri real. Capturas: `screenshot-path` en la config y `niri msg action screenshot-screen`.
- **`food` y la shell en el niri anidado:** el socket de `food` sale de `XDG_RUNTIME_DIR`. Si ya corre el `food` de la persona, `foo settings` le habla a **ese** y abre una ventana en su escritorio. Aislá con un `XDG_RUNTIME_DIR` propio **de ruta corta** (los sockets Unix no aceptan rutas largas: «path must be shorter than SUN_LEN»), un enlace al socket de Wayland anidado adentro, y `dbus-run-session` para no pisar sus servicios.
- **Nunca `pkill -f` con un patrón que esté en tu propia línea de comandos**: te matás la shell. Matá por PID, después de mirar el entorno del proceso (`/proc/<pid>/environ`).
- Lo que escribe en la casa (`foo theme export`, `foo skills sync`, `engram setup`), con `HOME` temporal.

- **Capturas en el niri anidado:** `niri msg action screenshot-screen` tarda ~2-3 s en escribir el archivo; esperá a que aparezca uno nuevo antes de usarlo (`tools/nested-session.sh` lo hace). Los nombres del socket y del display salen del registro de niri, no de comparar carpetas (un `wayland-N` se reusa).
- **La UI sin Quickshell:** lo que no depende de Quickshell (los foodies, los catálogos) se prueba con `qml6` en modo offscreen (`QT_QPA_PLATFORM=offscreen`) y **`QT_FORCE_STDERR_LOGGING=1`**: sin esa variable `console.log` no sale por la terminal.
- **Archivos QML que se cargan por ruta (`Loader.setSource`, `source:`):** Quickshell solo arma el `qmldir` de las carpetas a las que llega por un `import` desde `shell.qml`. Si una carpeta solo se alcanza por un Loader, sus archivos cargan pero no encuentran sus tipos («X is not a type») y quedan vacíos; `Qt.resolvedUrl` no lo arregla. Hace falta un `import "<carpeta>"` en algún archivo que sí se importa. **`qml6` no lo detecta** (ahí `tools/settings-sheet.sh` sale bien): se prueba con Quickshell en el niri anidado. Pasó con las páginas extra de Ajustes.

## Quickshell

- `LayoutMirroring` no anda puesto en una `PanelWindow` o `PopupWindow` (Qt avisa «only works with Items and Windows»): va en los Items de adentro.
- Una `PanelWindow` que nace invisible y cambia de tamaño después queda dibujada con el tamaño del principio: dale un tamaño fijo y mostrá/ocultá.
- `Canvas` con `renderStrategy: Canvas.Cooperative` puede quedar vacío en una capa transparente: usá `Immediate` (o `Threaded`).

## niri

- `niri validate` después de cada cambio de un `.kdl`. `border { off }` en una línea falla: KDL pide salto de línea o `;`.
- Una tecla repetida entre `config.kdl` y lo que se incluye: niri no arranca. `fooos setup` y `fooos install` comentan en `config.kdl` los atajos (también los de varias líneas) cuya tecla redefine `foo-binds.kdl` (módulo `niri` de fooos).
- Los `include` con la ruta completa (niri no expande `~`) y **al final**: lo incluido después pisa lo de arriba (probado: la separación 16 de la config por defecto queda en 4).
- `focus-ring` (y no `border`) para el borde de la ventana activa: se dibuja afuera y no le quita tamaño. Las esquinas son una `window-rule` con `geometry-corner-radius` y `clip-to-geometry true`; el anillo las sigue.
- niri recarga solo el archivo incluido cuando cambia (probado con el radio en vivo).

## Zen Browser

- Con solo `:root` el fondo no cambia: Zen vuelve a definir sus colores en `.zen-browser-generic-background`. El CSS va en `:root, .zen-browser-generic-background`.
- Los perfiles nuevos viven en `~/.config/zen/<id>.Default (release)/` (el que dice `installs.ini`); un perfil es una carpeta con `prefs.js`. Zen lee `userChrome.css` al arrancar.

## Instalador

- **`curl | sh`:** la entrada de `fooos` era el pipe del script. Todo `get.sh` va dentro de una función que se llama en la última línea y se hace `exec </dev/tty`. Que `/dev/tty` exista no alcanza: se prueba abriéndolo.
- `makepkg` deja también `foo-shell-debug-…`: hay que elegir el paquete por nombre exacto.
- `niri-session` se vuelve a ejecutar como shell de login y vuelve a leer el archivo de login: sin la guardia `FOOOS_NIRI`, bucle infinito. Cada shell lee otro archivo (`.bash_profile`, `.zprofile`, `conf.d/*.fish`).
- En `fish`, `exit` en un archivo cargado con `source` cierra la shell: usá bloques `if`.
- Paquetes que en Arch son del AUR y en CachyOS de repositorio (`claude-code`, `claude-desktop`): `any:nombre`.
- `ratatui` 0.29 es la que respeta `rust-version = 1.75`.

## Para la persona

- Español rioplatense en la documentación y los mensajes.
- Decir qué se probó **y qué no**, siempre. Capturas cuando se pueda (subagente `foo-screenshots`).
