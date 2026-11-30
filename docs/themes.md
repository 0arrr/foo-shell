# Temas

foo pinta toda su UI (barra, lanzador, menús, notificaciones, OSD, agente de polkit) con **seis colores**. Un tema es un conjunto de esos seis. Decisiones: [ADR 0025](adr/0025-themes.md).

| Color | Para qué |
|---|---|
| `base` | El fondo de la barra y los paneles. |
| `surface` | Lo que se despega del fondo: botones apagados, barras vacías, tarjetas. |
| `accent` | Lo activo y lo importante: workspace actual, pastillas rellenas, barras llenas. |
| `text` | El texto normal. |
| `dim` | El texto secundario y lo apagado. |
| `danger` | Errores, batería baja, sin red. |

## Desde la terminal

```
foo theme                       el tema en uso y sus colores (--json para scripts)
foo theme list                  los temas disponibles; * marca el actual
foo theme set nord              elige un tema
foo theme color accent "#ff6a00"   pisa un color suelto (reset lo devuelve al del tema)
foo theme reset                 vuelve al tema de foo sin colores pisados
```

La UI cambia sola, sin reiniciar. Un tema inexistente o un color mal escrito dan un error y no cambian nada.

Vienen: `foo` (por defecto), `foo-light`, `catppuccin-mocha`, `nord`, `gruvbox`, `tokyo-night` y `rose-pine`.

## Colores desde el fondo de pantalla

`foo theme auto on` saca los seis colores de la imagen del fondo (con `matugen`) en vez de un tema con nombre, como hace Taurus. Cada vez que cambia el fondo (`foo wallpaper set`, `next`...) los colores cambian solos. Hace falta [`matugen`](https://github.com/InioX/matugen) y un fondo elegido ([wallpaper.md](wallpaper.md)).

```
foo theme auto on|off           activa o apaga los colores del fondo
foo theme mode dark|light|auto  oscuro (por defecto), claro, o según qué tan clara es la imagen
foo config set theme.scheme vibrant   el esquema de matugen
```

Esquemas (`theme.scheme`): `tonal-spot` (por defecto), `content`, `expressive`, `fidelity`, `fruit-salad`, `monochrome`, `neutral`, `rainbow`, `vibrant` y `smart`.

Cómo se arman los seis colores a partir de la paleta Material de `matugen`: `base` = `surface`, `surface` = `surface_container_high`, `accent` = `primary`, `text` = `on_surface`, `dim` = `on_surface_variant`, `danger` = `error`. Los colores sueltos (`foo theme color`) siguen pisando por encima. Si `matugen` falta o falla, o no hay fondo, se usa el tema con nombre y `foo theme` dice por qué. Las paletas ya generadas se guardan en `~/.cache/foo/palettes/`, así que volver a un fondo conocido es instantáneo.

## Otras apps: niri y Zen Browser

Cada vez que cambian los colores (un fondo nuevo, `foo theme set`, `foo theme color`...), foo escribe archivos para otras apps. Solo escribe lo que cambió. `foo theme export` lo hace ahora (`--json` para scripts). Con `theme.apps` en `false` no escribe nada. Decisiones: [ADR 0046](adr/0046-colores-para-otras-apps.md).

| App | Qué se escribe | Cómo se ve |
|---|---|---|
| **niri** | `~/.config/foo/export/niri.kdl`: separación de 4 px entre ventanas, sin borde fijo, un **borde de 1 px en la ventana activa** con el color `accent` (la inactiva no tiene) y las **esquinas redondeadas** (`theme.radius`, 12 px por defecto; `foo theme radius <px>` o Ajustes › Tema › Ventanas) | Hay que **incluirlo** en la configuración de niri: `include "/home/<vos>/.config/foo/export/niri.kdl"` al final (con la ruta completa; `fooos install` ya lo hace). Niri recarga solo. |
| **Zen Browser** | `chrome/foo.css` en cada perfil de Zen (`~/.zen/*`, `~/.config/zen/*` o el de Flatpak), que `userChrome.css` importa; y en `user.js` la preferencia `toolkit.legacyUserProfileCustomizations.stylesheets` y el esquema (claro u oscuro, según el color base) de la interfaz y las páginas: sin eso, con el sistema en claro Zen pone el texto negro sobre el fondo oscuro de foo | Se ve al **reiniciar Zen**. Si Zen no está instalado o todavía no abriste el navegador (no hay perfil), no se toca nada: pasa solo la próxima vez que cambien los colores o arranque la UI. |

Lo que ya tenías en `userChrome.css` y en `user.js` se conserva (foo solo agrega su línea `@import` al principio y deja esa preferencia en `true`).

## Temas propios

Un archivo `~/.config/foo/themes/<nombre>.json` (junto al archivo de configuración; si usás `FOO_CONFIG`, en la carpeta de ese archivo):

```json
{
  "description": "Mi tema",
  "colors": {
    "base": "#101010", "surface": "#202020", "accent": "#ff8800",
    "text": "#eeeeee", "dim": "#888888", "danger": "#ff0000"
  }
}
```

Los colores son `#rrggbb` (o `#rgb`). El nombre del archivo es el nombre del tema (minúsculas, números, `-` y `_`, hasta 32). Si repite el de uno de foo, gana el tuyo. Un archivo roto se saltea en `foo theme list`, y si es el elegido se usa `foo` y `foo theme` lo avisa.

**Los cambios dentro de un archivo de tema no se ven solos**: la UI se actualiza cuando cambia la configuración (`foo theme set` otra vez, o cualquier `foo config set`).

## Qué no cubre

Los foodies y la carátula de la música tienen sus propios colores. Nada cambia el redondeo ni la transparencia. La tipografía no es parte de un tema: se elige aparte (abajo).

## Tipografía

Toda la UI usa una sola familia de letra: por defecto **Adwaita Mono** (la que usa Taurus, del paquete `adwaita-fonts`). Se cambia al instante:

```sh
foo theme font                  # la actual
foo theme font JetBrains Mono   # otra (el nombre de una familia instalada; sin comillas vale)
foo theme font reset            # vuelve a Adwaita Mono
```

En Ajustes › Tema hay un campo y las familias monoespaciadas que tengas instaladas (las ve `fc-list`) para elegir con un clic. Si la familia no está instalada, Qt usa la de por defecto del sistema y todo se ve menos prolijo. Los íconos usan su propia fuente de símbolos (Symbols Nerd Font) y no cambian.
