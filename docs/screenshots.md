# Capturas de pantalla

`foo screenshot` captura una región, la ventana enfocada o el monitor enfocado, **copia la imagen al portapapeles** y, salvo `--copy-only`, **la guarda** en `~/Imágenes/Capturas` (la carpeta de imágenes de `xdg-user-dirs` más «Capturas» en el idioma de la interfaz). Arriba de todo hay una barra para elegir, la del artboard «Dock, capturas y bloqueo». Decisión: [ADR 0018](adr/0018-dock-screenshots-lock.md).

## Atajos (niri)

| Atajo | Qué hace |
|---|---|
| `Impr` | `foo screenshot region`: elegir una región |
| `Ctrl+Impr` | `foo screenshot screen`: el monitor enfocado |
| `Alt+Impr` | `foo screenshot window`: la ventana enfocada |
| `Mod+Shift+S` | `foo screenshot`: la barra de capturas |

## La barra

Qué capturar (Región · Ventana · Pantalla), cuándo (Ya · 3 s · 5 s), qué hacer (Copiar y guardar · Solo copiar), el disparador y cerrar. Con el teclado: Tab recorre los botones, Enter o Espacio aprieta y Esc cierra. Lo elegido se recuerda mientras corre la shell.

Al disparar, la barra se va (si no, saldría en la captura). Con «3 s» o «5 s» se ve el aviso «En 3 s se captura la pantalla · se copia y se guarda en …» durante la espera, y se va un instante antes de capturar. Con «Ya» se captura enseguida y el aviso sale después, 2,2 s. Si la captura falla se ve el error; cancelar la región (Esc) no avisa nada.

## CLI

```sh
foo screenshot [toggle|open|close]       # la barra
foo screenshot region|window|screen [--delay <0-60>] [--copy-only] [--dir <carpeta>] [--json]
foo screenshot folder [--json]           # dónde se guardan ({ path, display })
```

Con `--json`: `{ "ok": true, "target": "region", "path": "/…/screenshot-2026-11-30_21-05-33.png" | null, "copied": true }`, o `{ "ok": false, "cancelled": true }` si se canceló (sale con 0). Los nombres llevan la fecha y la hora local y nunca pisan otro archivo.

## Cómo captura cada compositor

| Compositor | Región | Ventana | Pantalla | Portapapeles |
|---|---|---|---|---|
| **niri** | la interfaz de capturas de niri (`screenshot` con `path`) | `screenshot-window` (la enfocada) | `screenshot-screen` (la enfocada) | lo hace niri |
| **Hyprland** | `slurp` + `grim -g` | `grim -g` con la posición de `activewindow` | `grim -o <monitor enfocado>` | `wl-copy` |
| Otros con `wlr-screencopy` | `slurp` + `grim -g` | no (no se sabe dónde está la ventana) | `grim -o` | `wl-copy` |

En niri no hace falta nada más. En los demás: `grim`, `slurp` y `wl-clipboard` (opcionales del paquete, ver [packaging/README.md](../packaging/README.md)). Las capturas de niri son asíncronas: `foo` espera a que aparezca el archivo (5 minutos para la región, 10 s para lo demás). Con `--copy-only` la imagen se escribe en `$XDG_RUNTIME_DIR/foo/` y se borra al terminar.

## Cómo se prueba

- `tools/dock-lock-sheet.sh <carpeta>`: la barra en qml6 offscreen (elegir, otra selección, mouse sobre el disparador, foco de teclado, el aviso). Comparación con el artboard: `docs/media/dock-lock/cmp-toolbar*.png` y `cmp-shot-done*.png`.
- `foo screenshot screen` y `window --copy-only` se probaron contra un niri anidado (escriben el archivo). Hyprland y `grim`/`slurp` no se probaron (no están instalados en la máquina de desarrollo).
