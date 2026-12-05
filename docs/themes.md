# Temas

foo pinta toda su UI (barra, lanzador, menús, notificaciones, OSD, agente de polkit) con los **roles de color de Material 3**. Un tema trae seis colores obligatorios y, si quiere, el resto de los roles; los que falten se calculan a partir de los seis. Decisión: [ADR 0007](adr/0007-material-3-base.md).

| Color | Para qué |
|---|---|
| `base` | El fondo de la barra y los paneles. |
| `surface` | Lo que se despega del fondo: botones apagados, barras vacías, tarjetas. |
| `accent` | Lo activo y lo importante: workspace actual, pastillas rellenas, barras llenas. |
| `text` | El texto normal. |
| `dim` | El texto secundario y lo apagado. |
| `danger` | Errores, batería baja, sin red. |

Los seis son roles de Material 3 con otro nombre: `base` es `surface`, `surface` es `surface_container_high`, `accent` es `primary`, `text` es `on_surface`, `dim` es `on_surface_variant` y `danger` es `error`.

### Los demás roles de Material 3

Opcionales en un tema, con los nombres de `matugen`: `surface_container_lowest`, `surface_container_low`, `surface_container`, `surface_container_highest`, `outline`, `outline_variant`, `on_primary`, `primary_container`, `on_primary_container`, `secondary_container`, `on_secondary_container`, `on_error`, `error_container` y `on_error_container`. Si un tema no los trae, foo los calcula mezclando los seis (aproximado). Los colores del fondo de pantalla (`foo theme auto`) los traen exactos de `matugen`. Pisar un color suelto (`foo theme color`) vuelve a calcular todos los roles. `foo theme --json` los da junto a los seis, y la UI los usa con su nombre de M3 en camelCase (`Theme.primaryContainer`...).

## Desde la terminal

```
foo theme                       el tema en uso y sus colores (--json para scripts)
foo theme list                  los temas disponibles; * marca el actual
foo theme set nord              elige un tema
foo theme color accent "#ff6a00"   pisa un color suelto (reset lo devuelve al del tema)
foo theme reset                 vuelve al tema de foo sin colores pisados
```

La UI cambia sola, sin reiniciar. Un tema inexistente o un color mal escrito dan un error y no cambian nada.

Vienen:

- `foo`: Material 3 oscuro violeta, la paleta exacta del diseño (el esquema base de Material 3), con todos los roles. `foo-light` es lo mismo en claro.
- `foo-green` (**por defecto**, [ADR 0024](adr/0024-green-by-default.md)) y `foo-green-light`: Material 3 verde, de la semilla `#4caf50` con el esquema tonal-spot de `matugen`.
- `catppuccin-mocha`, `nord`, `gruvbox`, `tokyo-night` y `rose-pine`.

## Estilos: Material, vidrio y pixel art

Aparte de los colores, toda la UI (la barra y sus paneles, el lanzador, las notificaciones y el OSD, los ajustes, el menú de energía, el dock, las capturas, el bloqueo, el visor de fondos, la bienvenida y polkit) cambia de **estilo** de una vez. Decisión: [ADR 0045](adr/0045-glass-and-pixel-styles.md).

```
foo theme style                 el estilo en uso (--json para scripts)
foo theme style list            los tres; * marca el actual
foo theme style glass           vidrio
foo theme style pixel           pixel art
foo theme style reset           vuelve a Material
```

O en Ajustes › Tema › Apariencia › Estilo. Se combina con cualquier tema de colores.

- **Material** (por defecto): el del diseño.
- **Vidrio**: los paneles son translúcidos y niri desenfoca lo que queda detrás (hace falta niri 26.04 o más nuevo). Tienen un borde fino con brillo y las esquinas un poco más redondas, y lo que entra lo hace con un rebote corto. La transparencia se calcula para que el texto se lea siempre (contraste ≥ 4,5:1 aunque atrás haya blanco puro), así que con un tema claro el vidrio es casi opaco.
- **Pixel art** (artboards `*Pixel` del canvas): esquinas escalonadas en los paneles y rectas en el resto, bordes de 2 px, sombras duras sin desenfoque, barras en bloques, lo elegido en el color primario, botones que se hunden al apretarlos, movimiento a saltos (casi todo en 120 ms), íconos sin suavizar y la letra **Pixelify Sans** en los títulos y los números grandes (desde 20 px; en chico sus dígitos se confunden, así que el resto sigue con tu letra). Viene con el paquete de foo, en `/usr/share/fonts/foo/` (OFL); si falta se usa la de siempre y Ajustes lo avisa.

El greeter (SDDM) y los foodies no cambian con el estilo.

## Colores desde el fondo de pantalla

`foo theme auto on` saca los seis colores de la imagen del fondo (con `matugen`) en vez de un tema con nombre, como hace Taurus. Cada vez que cambia el fondo (`foo wallpaper set`, `next`...) los colores cambian solos. Hace falta [`matugen`](https://github.com/InioX/matugen) y un fondo elegido ([wallpaper.md](wallpaper.md)).

```
foo theme auto on|off           activa o apaga los colores del fondo
foo theme mode dark|light|auto  oscuro (por defecto), claro, o según qué tan clara es la imagen
foo config set theme.scheme vibrant   el esquema de matugen
```

Esquemas (`theme.scheme`): `tonal-spot` (por defecto), `content`, `expressive`, `fidelity`, `fruit-salad`, `monochrome`, `neutral`, `rainbow`, `vibrant` y `smart`.

Cómo se arman los seis colores a partir de la paleta Material de `matugen`: `base` = `surface`, `surface` = `surface_container_high`, `accent` = `primary`, `text` = `on_surface`, `dim` = `on_surface_variant`, `danger` = `error`. Los colores sueltos (`foo theme color`) siguen pisando por encima. Si `matugen` falta o falla, o no hay fondo, se usa el tema con nombre y `foo theme` dice por qué. Las paletas ya generadas se guardan en `~/.cache/foo/palettes/`, así que volver a un fondo conocido es instantáneo.

## Otras apps

Cada vez que cambian los colores (un fondo nuevo, `foo theme set`, `foo theme color`...), foo escribe archivos para otras apps. Solo escribe lo que cambió. `foo theme export` lo hace ahora (`--json` para scripts; lo hace aunque `theme.apps` esté apagado, porque se pidió a mano, pero respeta `theme.targets`). Con `theme.apps` en `false` no escribe nada. Decisión: [ADR 0010](adr/0010-colors-for-gtk-qt-and-terminals.md) (GTK, Qt y terminales).

En Ajustes › Temas, la tarjeta «Otras apps» tiene el interruptor general «Aplicar a GTK, Qt y terminal» (`theme.apps`) y uno por app (`theme.targets.*`, ver [config.md](config.md#tema)):

```sh
foo config set theme.targets.foot true      # prender foot (viene apagado)
foo config set theme.targets.borders false  # sin el borde de la ventana activa
foo config get theme.targets                # cómo están los seis
```

**foo solo escribe archivos suyos.** Nunca toca `gtk.css`, `qt5ct.conf`, `kitty.conf`, `foot.ini` ni la configuración de niri: vos los incluís **una vez** (abajo) y desde ahí cada cambio de colores llega solo.

| App | Clave | Qué se escribe | Cómo lo incluís | Cuándo se ve |
|---|---|---|---|---|
| **niri** | `theme.targets.borders` (el borde) | `~/.config/foo/export/niri.kdl`: separación de 4 px entre ventanas, las **esquinas redondeadas** (`theme.radius`, 12 px por defecto; `foo theme radius <px>` o Ajustes › Tema › Ventanas) y, con `borders` prendido, sin borde fijo y un **borde de 1 px en la ventana activa** con el color `accent` (la inactiva no tiene). Con `borders` apagado no dice nada de bordes: quedan los de tu configuración | `include "/home/<vos>/.config/foo/export/niri.kdl"` al final de la configuración de niri (con la ruta completa; `fooos install` ya lo hace) | Niri recarga solo. |
| **GTK 3 y 4** (Archivos, Configuración de GNOME, apps GTK y libadwaita) | `theme.targets.gtk` | `~/.config/gtk-3.0/foo.css` y `~/.config/gtk-4.0/foo.css`: los colores con nombre de libadwaita (`window_bg_color`, `view_bg_color`, `headerbar_bg_color`, `card_bg_color`, `popover_bg_color`, `accent_bg_color`, `destructive_bg_color`…) con `@define-color`; el de GTK 4 también como variables de CSS (`--window-bg-color`…), que es lo que lee libadwaita desde la 1.6; el de GTK 3 suma los nombres viejos de Adwaita (`theme_bg_color`…) | Una línea `@import 'foo.css';` al principio de `~/.config/gtk-3.0/gtk.css` y de `~/.config/gtk-4.0/gtk.css` (si no existen, crealos con esa sola línea) | Al abrir la app de nuevo. En GTK 3, el tema `adw-gtk3` es el que usa esos nombres en todos los controles. |
| **Qt 5 y 6** | `theme.targets.qt` | El esquema de colores `foo` de qt5ct y qt6ct: `~/.config/qt5ct/colors/foo.conf` y `~/.config/qt6ct/colors/foo.conf` (un color por rol de la paleta de Qt) | Necesita `qt5ct` / `qt6ct` y `QT_QPA_PLATFORMTHEME=qt5ct` (o `qt6ct`) en el entorno. En qt5ct y qt6ct: Apariencia › Paleta › Personalizada › `foo` | Al abrir la app de nuevo. |
| **Kitty** | `theme.targets.kitty` | `~/.config/kitty/foo-theme.conf`: fondo, texto, selección, cursor, enlaces, pestañas, bordes y los 16 colores (`color0`–`color15`), aire y alto de línea (`window_padding_width`, `adjust_line_height`), la estela del cursor (`cursor_trail`) y, si elegiste una [tipografía monoespaciada](#tipografía-de-terminal-y-código), su `font_family` | `include foo-theme.conf` en `~/.config/kitty/kitty.conf` (al final, para que mande sobre otro tema) | **Al instante**: foo le manda `SIGUSR1` a las kitty abiertas que leen esa configuración, y kitty la relee. |
| **Foot** | `theme.targets.foot` (apagado por defecto) | `~/.config/foot/foo-theme.ini`: la sección `[colors]` (fondo, texto, selección, enlaces y `regular0`–`7`, `bright0`–`7`) | `include=~/.config/foot/foo-theme.ini` en la sección `[main]` de `~/.config/foot/foot.ini` | En la próxima ventana de foot. |
| **Neovim** (interfaces gráficas) | `theme.targets.nvim` | `~/.config/foo/export/nvim.lua`: fija `guifont` con la [tipografía monoespaciada](#tipografía-de-terminal-y-código) (conserva el tamaño que ya tengas, o 12). Sin tipografía elegida no hace nada | `pcall(dofile, vim.fn.expand("~/.config/foo/export/nvim.lua"))` en tu `init.lua`, **después** de tu propio `guifont` si querés que mande foo | Al abrir Neovide o nvim-qt de nuevo. Neovim dentro de una terminal usa la letra de la terminal. |
| **Zen Browser** | (siempre, con `theme.apps`) | `chrome/foo.css` en cada perfil de Zen (`~/.zen/*`, `~/.config/zen/*` o el de Flatpak), que `userChrome.css` importa; y en `user.js` la preferencia `toolkit.legacyUserProfileCustomizations.stylesheets` y el esquema (claro u oscuro, según el color base) de la interfaz y las páginas: sin eso, con el sistema en claro Zen pone el texto negro sobre el fondo oscuro de foo | Lo hace foo: agrega su línea `@import` al principio de `userChrome.css` y conserva lo que tenías ahí y en `user.js` | Al **reiniciar Zen**. Si Zen no está instalado o todavía no abriste el navegador (no hay perfil), no se toca nada. |

Los 16 colores de las terminales salen del tema: los grises de las superficies y el texto, el rojo es `danger` y los demás (verde, amarillo, azul, magenta, cian) son los tonos de siempre, para que `ls` o `git` signifiquen lo mismo, con la saturación del acento y un poco de su color; todos se leen con contraste 4.5 sobre el fondo. Los brillantes, un paso más claros (u oscuros en un tema claro).

### Claro u oscuro en GNOME

libadwaita y los portales eligen su variante clara u oscura por `org.gnome.desktop.interface color-scheme`. Como es una preferencia del escritorio, foo no la cambia sola: la cambiás vos, una vez o cuando pases de un tema oscuro a uno claro:

```sh
foo theme color-scheme          # prefer-dark o prefer-light, según el color base del tema (usa gsettings)
```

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

Los foodies y la carátula de la música tienen sus propios colores. El redondeo y la transparencia los cambia el [estilo](#estilos-material-vidrio-y-pixel-art), no el tema. La tipografía no es parte de un tema: se elige aparte (abajo), una para la UI y otra monoespaciada para terminales y código.

## Tipografía

Toda la UI usa una sola familia de letra: por defecto **Roboto Flex**, la del diseño. Roboto Flex está en el AUR (`ttf-roboto-flex`; `fooos install` la instala con las tipografías, y si no: `yay -S ttf-roboto-flex`). Si no está instalada se usa **Roboto** (`ttf-roboto`, que instala foo) y, si tampoco, la sans-serif del sistema. Se cambia al instante:

```sh
foo theme font                  # la actual
foo theme font JetBrains Mono   # otra (el nombre de una familia instalada; sin comillas vale)
foo theme font reset            # vuelve a Roboto Flex
```

En Ajustes › Tema hay un selector con las sans-serif comunes que tengas instaladas (Roboto Flex, Roboto, Inter, Noto Sans…). Los íconos no son letras: son dibujos de trazo (`shell/Icon.qml`) y no cambian con la tipografía.

### Tipografía de terminal y código

La letra de la UI es proporcional y no sirve en una terminal. Por eso hay **una segunda tipografía, monoespaciada**, que se elige aparte y se escribe para las apps de terminal y código. Decisión: [ADR 0039](adr/0039-monospace-font-for-terminals-and-code.md).

```sh
foo theme mono-font                      # la actual (o «sin elegir»)
foo theme mono-font list                 # las monoespaciadas instaladas (las ve fc-list)
foo theme mono-font JetBrains Mono       # elige una (sin comillas vale)
foo theme mono-font reset                # sin elegir: foo vuelve a no opinar
```

En Ajustes › Tema, «Tipografía de terminal y código» lista las que tengas instaladas. **Sin elegir** es el valor por defecto: foo no escribe ninguna tipografía y cada app sigue con la suya. Elegida:

- **Kitty**: `font_family`, el aire, el alto de línea y la estela del cursor en `foo-theme.conf`, y las kitty abiertas se recargan solas. El tamaño (`font_size`) y cualquier ajuste que pongas después del `include` en tu `kitty.conf` siguen mandando.
- **Neovim dentro de una terminal**: usa la letra de la terminal, o sea la de kitty. No hace falta nada más.
- **Neovim con interfaz gráfica** (Neovide, nvim-qt): `~/.config/foo/export/nvim.lua` fija `guifont`. Cargalo **una vez** desde tu `init.lua`; si ya tenés un `guifont` con tamaño (`:h14`) lo conserva:

  ```lua
  pcall(dofile, vim.fn.expand("~/.config/foo/export/nvim.lua"))
  ```

- **Foot, GTK, Qt y Zen** no reciben tipografía todavía: foot y la letra de la UI de GTK y Qt quedan para otro cambio (foot guarda el tamaño dentro de `font=`, que foo no maneja).

Para que se vean los íconos de los plugins de neovim hace falta una fuente **Nerd Font** (por ejemplo `ttf-jetbrains-mono-nerd`); foo no la instala.
