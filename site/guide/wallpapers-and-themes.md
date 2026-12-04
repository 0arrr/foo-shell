---
titulo: Fondos, temas y tipografía
nav: Fondos y temas
orden: 4
resumen: Un fondo distinto por monitor, que cambie solo, GIF y video, favoritos y filtro por color; temas de colores sacados del fondo, y la tipografía.
---

# Fondos, temas y tipografía

foo **dibuja el fondo de pantalla** (así puede sacarle los colores al tema). Viene encendido: sin una imagen elegida, el fondo son las luces que flotan de la bienvenida. Si preferís otro programa de fondos, apagalo: `foo wallpaper off`.

## El fondo

```sh
foo wallpaper set ~/Imágenes/Fondos        # una imagen o una carpeta; lo activa
foo wallpaper next                         # la siguiente de la carpeta (también previous y random)
foo wallpaper picker                       # el visor con miniaturas (en niri, Mod+W)
foo wallpaper                              # el estado
```

Acepta imágenes (`jpg`, `png`, `webp`, `bmp`), **GIF** (se anima) y **video** (`mp4`, `webm`, `mkv`, `mov`: se repite, sin sonido). Para el video hace falta `qt6-multimedia-ffmpeg` y, para sacarle colores y miniatura, `ffmpeg`.

### El visor

`foo wallpaper picker` (o `Mod+W`) muestra la carpeta como miniaturas: escribís para filtrar por nombre, con las flechas y **Enter** elegís (**Ctrl+Enter** pone el fondo y deja el visor abierto), **Ctrl+R** elige uno al azar y **Esc** cierra.

- **★ Favoritos:** la ☆ de cada miniatura, o **Ctrl+F** sobre la elegida, la marca; el botón «★ Favoritos» muestra solo esas.
- **Color:** debajo del título hay un círculo por cada grupo de color que haya en la carpeta (rojo, azul, verde, oscuro...). Un clic muestra solo las de ese color. Sale del color promedio de cada imagen (lo calcula `ffmpeg` la primera vez y lo recuerda).
- **Solo un monitor:** el botón «Solo *monitor*» hace que lo que elijas valga solo para ese monitor.

```sh
foo wallpaper favorite ~/Imágenes/Fondos/a.jpg     # también unfavorite y favorites
foo wallpaper list --json --colors                  # cada imagen con su grupo de color
```

### Un fondo por monitor

```sh
foo wallpaper set ~/Imágenes/a.jpg --monitor DP-4   # solo en DP-4
foo wallpaper next --monitor DP-4                   # también previous y random
foo wallpaper unset --monitor DP-4                  # vuelve al de todos
```

Los monitores sin fondo propio usan el de todos, y **de ese** salen los colores del tema. Los nombres (`DP-4`, `eDP-1`...) son los de tu compositor.

### Que cambie solo

```sh
foo wallpaper auto 30                      # cada 30 minutos, uno tras otro
foo wallpaper auto 15 --order random       # cada 15, al azar
foo wallpaper auto off
```

Lo hace `food` (sigue andando si reiniciás la barra) y cambia el fondo de todos los monitores que no tengan uno propio. Si lo cambiás a mano, la cuenta empieza de nuevo.

### Videos y batería

Con la computadora a batería, un video de fondo se **pausa** para no gastarla (`wallpaper.video_on_battery` lo deja siempre reproduciéndose). Si reemplazás el archivo de la imagen actual sin cambiarle el nombre, foo la vuelve a cargar sola en un segundo.

## Los temas de colores

foo viene con temas y también puede sacar la paleta **del fondo de pantalla** con [matugen](https://github.com/InioX/matugen):

```sh
foo theme                       # el tema en uso
foo theme list                  # los disponibles (los de foo y los tuyos de ~/.config/foo/themes)
foo theme set <nombre>          # elegir uno
foo theme auto on               # los colores salen del fondo (necesita matugen)
foo theme mode dark             # claro u oscuro (dark, light o auto)
foo config set theme.scheme vibrant   # el esquema: tonal-spot, content, expressive, fidelity,
                                     # fruit-salad, monochrome, neutral, rainbow, vibrant o smart
foo theme color accent '#ff8800'      # pisa un color suelto (base, surface, accent, text, dim, danger)
foo theme reset                 # vuelve al tema de foo
```

Un tema son seis colores: `base`, `surface`, `accent`, `text`, `dim` y `danger`. Podés escribir el tuyo como un archivo `.json` en `~/.config/foo/themes/`. Las mascotas y la carátula de la música tienen sus propios colores.

## La tipografía

Toda la interfaz usa **una sola familia**: por defecto **Adwaita Mono** (paquete `adwaita-fonts`).

```sh
foo theme font                   # la actual
foo theme font JetBrains Mono    # otra, la que tengas instalada
foo theme font reset
```

Cambia al instante en toda la interfaz. Si la familia no está instalada, foo usa Adwaita Mono y, si tampoco está, la monoespaciada del sistema. En la ventana de ajustes (**Tema**) hay un campo y las familias monoespaciadas que tengas.

Para las terminales y el código hay una **segunda tipografía, monoespaciada**, que se elige aparte (en Ajustes › Tema o con la terminal) y llega a kitty y a las interfaces gráficas de neovim:

```sh
foo theme mono-font list                 # las monoespaciadas instaladas
foo theme mono-font JetBrains Mono       # elige una
foo theme mono-font reset                # sin elegir: cada app sigue con la suya
```

Para neovim con interfaz gráfica (Neovide, nvim-qt), cargá una vez el archivo de foo desde tu `init.lua`: `pcall(dofile, vim.fn.expand("~/.config/foo/export/nvim.lua"))`.

## Más detalle

[Fondo de pantalla](../../docs/wallpaper.md) · [Temas](../../docs/themes.md) · [Todas las claves](../../docs/config.md)
