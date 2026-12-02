# Fondo de pantalla

foo puede dibujar el fondo de pantalla (como Taurus), y de la imagen salen los colores de toda la UI ([themes.md](themes.md#colores-desde-el-fondo-de-pantalla)). Decisiones: [ADR 0026 de Fu](https://github.com/0x0ar/fu/blob/main/docs/adr/0026-fondo-y-colores-automaticos.md).

```
foo wallpaper                         estado (--json para scripts)
foo wallpaper set ~/Imágenes/a.jpg    pone esa imagen (y la carpeta es la de la imagen)
foo wallpaper set ~/Imágenes          pone la primera imagen de esa carpeta
foo wallpaper next | previous         la que sigue o la anterior de la carpeta (da la vuelta)
foo wallpaper random                  una cualquiera, distinta de la actual
foo wallpaper on | off                activa o apaga el fondo de foo
foo config set wallpaper.fit fit      fill (por defecto), fit, stretch o center
```

`set`, `next`, `previous` y `random` activan el fondo.

**Sin imagen** (lo que se ve después de instalar): con el fondo encendido (el valor por defecto, [ADR 0023](adr/0023-welcome-wallpaper-by-default.md)) y sin ninguna imagen elegida (o después de `foo wallpaper unset`), foo dibuja las luces que flotan sobre el color base del tema, el mismo fondo que la bienvenida ([welcome.md](welcome.md)) y el inicio de sesión de SDDM ([sddm.md](sddm.md)). Siguen los colores del tema y se quietan con las animaciones apagadas.

## El visor de fondos

`foo wallpaper picker` (también `open`, `close` y `toggle`) abre una tarjeta con las imágenes de la carpeta de fondos en **miniaturas**, con la actual marcada. Asignale una tecla en tu compositor (los ejemplos de `compositors/` usan **Mod+W**) o abrilo desde Ajustes › Fondo.

- **Mouse:** un clic en una miniatura pone ese fondo y cierra el visor; «Al azar» elige otro sin cerrar; un clic afuera de la tarjeta cierra.
- **Teclado:** ← ↑ ↓ → eligen (también RePág y AvPág), **Enter** pone el fondo y cierra, **Ctrl+Enter** lo pone y sigue abierto (para ir probando; con los colores del fondo activos se ve cómo cambia toda la UI), **Ctrl+R** elige uno al azar, **Esc** cierra. **Escribir filtra** por nombre.
- Las miniaturas se decodifican ya achicadas y la cuadrícula solo carga lo que se ve, así que anda con cientos de imágenes.
- Abre en el monitor enfocado. Sin carpeta de fondos, dice cómo elegir una.

`foo wallpaper list [--json]` da las mismas imágenes (nombre, ruta y cuál es la actual) para scripts: `{ "dir", "current", "images": [{ "name", "path", "current" }] }`. Formatos: `jpg`, `jpeg`, `png`, `webp` y `bmp`. Las carpetas no se recorren hacia adentro. Los comandos no necesitan `food` ni un compositor: escriben la configuración y la UI cambia sola, con un fundido entre imágenes.

Con `foo theme auto on`, los colores se regeneran con cada cambio de fondo. Si `matugen` falla, el comando lo avisa por `stderr` pero el fondo cambia igual.

## Un fondo distinto por monitor

```sh
foo wallpaper set ~/Imágenes/a.jpg --monitor DP-4   # solo en DP-4
foo wallpaper next --monitor DP-4                    # también next, previous y random
foo wallpaper unset --monitor DP-4                   # vuelve al de todos
```

Los monitores sin un fondo propio usan el de todos (`wallpaper.image`), y **de ese** salen los colores del tema. Los nombres de los monitores son los del compositor (`DP-4`, `eDP-1`...). En el visor, el botón «Solo <monitor>» hace que lo que elijas valga solo para ese monitor; en Ajustes › Fondo hay una fila por monitor.

## Que cambie solo

```sh
foo wallpaper auto 30                       # cada 30 minutos, uno tras otro
foo wallpaper auto 15 --order random        # cada 15, al azar
foo wallpaper auto off
```

Lo hace `food` (cada 15 segundos mira si ya pasó el tiempo), así que sigue andando si la shell se reinicia. Cambia el fondo **de todos** (los monitores con fondo propio no). Si lo cambiás a mano, la cuenta empieza de nuevo. Con los colores del fondo activos, cada cambio los vuelve a calcular.

## GIF y video

`foo wallpaper set` acepta también **GIF** (se anima) y **videos** (`mp4`, `webm`, `mkv` y `mov`: se repiten sin parar y sin sonido). El video necesita el paquete `qt6-multimedia` con su backend `ffmpeg` (en Arch, `qt6-multimedia-ffmpeg`); sin él, ese fondo no se ve y la shell sigue andando. `ffmpeg` además saca un cuadro del video para sacarle los colores (`foo theme auto on`) y para su miniatura en el visor (sin él, la miniatura queda vacía y los colores avisan que falta). Un video usa CPU o GPU todo el tiempo y una copia por monitor: conviene en equipos que lo aguanten.

## Favoritos y color

```sh
foo wallpaper favorite ~/Imágenes/a.jpg     # lo marca (también unfavorite)
foo wallpaper favorites                      # los que siguen existiendo
foo wallpaper list --json --colors           # suma "tint": el grupo de color de cada imagen
```

En el visor, la ☆ de cada miniatura (o **Ctrl+F** sobre la elegida) la marca como favorita y «★ Favoritos» muestra solo esas. Debajo de la cabecera hay un círculo por cada **grupo de color** que haya en la carpeta (rojo, naranja, amarillo, verde, cian, azul, violeta, rosa, oscuro, claro y gris): un clic muestra solo ese grupo. El grupo sale del color promedio de la imagen (o de la portada de un video), que saca `ffmpeg` la primera vez y queda guardado en `~/.cache/foo/tints/`; sin `ffmpeg` la fila de colores no aparece. Con más de 600 imágenes no se calculan.

## Cuando el archivo cambia

Si reemplazás el contenido de la imagen de fondo sin cambiarle el nombre (la guardás de nuevo desde un editor, un video que se actualiza), foo lo nota en un segundo y la vuelve a cargar.

## Video y batería

Con la computadora a batería (no enchufada), un video de fondo se **pausa** y conserva el último cuadro; al enchufarla sigue. `wallpaper.video_on_battery` en `true` lo deja siempre reproduciéndose. Un GIF no se pausa.

## Si ya usás otro programa de fondo

Apagalo con `foo wallpaper off` (`wallpaper.enabled` en `false`; viene encendido): foo no dibuja nada. Los colores automáticos igual salen de la imagen que figura en `wallpaper.image`, que tendrías que mantener a mano (`foo config set wallpaper.image /ruta`).

## Qué no hace

Un video con sonido, pausarlo cuando una ventana lo tapa (hace falta saber dónde está cada ventana, y foo no lo tiene), ni elegir qué parte del video se ve.
