---
titulo: Configuración
nav: Configuración
orden: 8
resumen: Dónde está el archivo de configuración de foo, cómo cambiarlo desde la terminal o la ventana de ajustes, y las variables de entorno.
---

# Configuración

Todo vive en un solo archivo: **`~/.config/foo/config.json`** (o `$XDG_CONFIG_HOME/foo/config.json`). Si no existe, rigen los valores por defecto, y el archivo puede tener solo las claves que querés cambiar.

```sh
foo config                        # toda la configuración (--json para scripts)
foo config get bar.style
foo config set bar.style fill     # valida, guarda, y la barra se actualiza sola
foo config path                   # dónde está el archivo
```

**Un valor inválido o una clave desconocida no escribe nada** y sale con código 2: foo nunca deja el archivo a medias. La barra y todo lo demás se enteran del cambio en una décima de segundo.

La ventana de ajustes (`foo settings`) es una cara cómoda de lo mismo: cada ajuste hace un `foo config set` por detrás.

## Lo que se puede cambiar

| Grupo | Algunas claves | Para qué |
|---|---|---|
| `bar` | `style`, `position`, `height`, `width`, `layout` | La barra y el orden de sus módulos |
| `theme` | `name`, `auto`, `mode`, `scheme`, `font`, `base`, `surface`, `accent`, `text`, `dim`, `danger` | El tema, los colores sueltos y la tipografía |
| `wallpaper` | `enabled`, `image`, `dir`, `fit`, `monitors`, `interval`, `order`, `favorites` | El fondo |
| `launcher` | `terminal`, `results`, `files.enabled`, `files.roots` | El lanzador y la búsqueda de archivos |
| `notifications` | `position`, `timeout`, `max_visible`, `history`, `sound`, `sound_volume`, `group` | Las notificaciones |
| `calendar` | `week_start`, `week_numbers`, `ics`, `remind_minutes` | El calendario |
| `stats` | `enabled`, `warn` | Las pastillas de CPU y memoria |
| `tray`, `osd` | `enabled`, `position`... | La bandeja y el cartel de volumen y brillo |
| `foodies` | `enabled`, `dock`, `corner`, `size`, `bar`, `connect_agents` | Los foodies: sobre el dock y en la barra |
| `animations` | `enabled`, `speed`, `menus`... | Las animaciones: el interruptor general, qué tan rápidas y cuáles |
| `language` | `auto`, `es`, `en` | El idioma de la interfaz |

La **tabla completa**, con tipos, valores posibles y por defecto de cada clave, está en la [referencia de configuración](../../docs/config.md).

## Variables de entorno

| Variable | Qué hace |
|---|---|
| `FOO_CONFIG` | Usa otro archivo de configuración (útil para probar sin tocar el tuyo) |
| `FOO_COMPOSITOR` | Fuerza el compositor: `niri`, `hyprland` o `umbriel` |
| `FOO_JSON=1` | Todas las salidas en JSON |
| `FOO_SHELL_DIR` | Carpeta de la interfaz, para probar una copia de desarrollo (`FOO_SHELL_DIR=~/foo/shell foo-shell`) |
| `FOO_EVENTS` | Dónde se guardan los eventos propios del calendario |
| `FOO_MATUGEN`, `FOO_FFMPEG` | Rutas de `matugen` y `ffmpeg`, si no están en el `PATH` |

## Archivos

| Ruta | Qué es |
|---|---|
| `~/.config/foo/config.json` | La configuración |
| `~/.config/foo/themes/` | Tus temas de colores |
| `~/.local/share/foo/events.json` | Los eventos propios del calendario |
| `~/.cache/foo/` | Paletas, portadas de videos y colores de fondos ya calculados (se puede borrar) |
| `$XDG_RUNTIME_DIR/foo/food.sock` | El socket de `food` |
