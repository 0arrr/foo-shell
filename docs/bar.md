# La barra

La barra por defecto es la del diseño: el artboard «Topbar» del canvas, copiado medida por medida ([ADR 0009](adr/0009-identical-to-design.md)). Va arriba, o en el borde de `bar.position` ([ADR 0037](adr/0037-bar-toggle-and-edges.md)) y reserva 44 px (con el alto por defecto). Todo lo que sigue se cambia desde la página **Barra** de Ajustes ([settings.md](settings.md)) o con `foo config set` ([ADR 0015](adr/0015-bar-modules-and-styles.md)).

## Formas

- **Partida** (`bar.island false`, por defecto):
  - a la izquierda, el botón del launcher, los workspaces y la música;
  - en el centro, el notch con la fecha, la hora y el clima;
  - a la derecha, la bandeja, CPU/RAM/TEMP, la distribución de teclado, la red, el Bluetooth, el volumen y la batería (si hay), el botón que cambia de forma y el de energía.
- **Isla** (`bar.island true`): todo eso adentro del notch.
- `bar.style modular` deja las cápsulas sueltas; `solid` les pone una franja de fondo.

## Qué módulo va dónde (`bar.modules`)

Tres listas, `left`, `center` y `right`, de **grupos**: los módulos de un grupo comparten cápsula. Los del centro van en el notch. Un módulo que no está en ninguna lista no se muestra.

## Colocar un módulo (`foo bar move`)

`foo bar move <módulo> <start|left|top|center|end|right|bottom|hidden> [posición]` coloca un módulo en una de las partes de la barra, y `foo bar reset` vuelve al orden por defecto. Trabaja sobre la lista que lee la barra que se está dibujando ([ADR 0033](adr/0033-bar-move-follows-the-drawn-bar.md)):

- **Barra del diseño** (`modular` o `solid`, arriba o abajo): edita `bar.modules`. El módulo queda como un **grupo propio** (si venía en una cápsula con otros, los demás se quedan juntos), y la posición cuenta grupos desde 1. Los módulos son los de esta barra: `launcher`, `workspaces`, `media`, `clock`, `weather`, `tray`, `sysmon`, `keyboard`, `network`, `bluetooth`, `volume`, `battery`, `layout` y `power`.
- **Barra de antes** (`fill`, `notch`, izquierda o derecha): edita `bar.layout`, con los módulos de [config.md](config.md).

Las partes:

- `start`, `left` o `top`: a la izquierda (o arriba, en una barra vertical).
- `center`: al centro (el notch, en la barra del diseño).
- `end`, `right` o `bottom`: a la derecha (o abajo, en una barra vertical).
- `hidden`: lo saca de la barra.

`foo bar layout` y `foo bar modules` muestran las listas de la barra que se dibuja; con `--json`, `layout` suma el campo `design` (`true` si son las de la barra del diseño, con los grupos aplanados).

```sh
foo config set bar.modules '{"left":[["launcher"],["workspaces"],["media"]],"center":[["clock","weather"]],"right":[["tray"],["sysmon"],["keyboard","network","bluetooth","volume","battery"],["layout","power"]]}'
```

Módulos: `launcher`, `workspaces`, `media`, `clock`, `weather`, `tray`, `sysmon`, `keyboard`, `network`, `bluetooth`, `volume`, `battery`, `layout` (cambia de forma) y `power`.

## El diseño de cada módulo (`bar.styles`)

| Módulo | Opciones (la primera es la del artboard) |
|---|---|
| `workspaces` | `pills` (el activo se estira), `numbers`, `dots` |
| `clock` | `classic` (fecha corta y hora), `stacked` (hora y fecha numérica abajo), `time` |
| `media` | `classic` (título y artista), `compact` (título), `hidden` (desaparece sin música) |
| `sysmon` | `text` (etiqueta y valor), `minimal` (solo valores), `bars` (barritas) |
| `network` | `both` (ícono y nombre), `icon`, `text` |
| `volume` | `both` (ícono y porcentaje), `icon`, `text` |

Sin música, `classic` y `compact` dejan solo la carátula.

Con música que trae portada, la **portada va de fondo de la pastilla** (también dentro del notch y a un costado), recortada con sus esquinas redondas y oscurecida para que se lea el texto, que pasa a blanco: un 50 % si suena y un 70 % si está en pausa. Mientras carga, o si el reproductor no manda portada, la pastilla queda como siempre.

## La campana

Si hay notificaciones guardadas (o «no molestar» está prendido), la campana del artboard «NotifyOSD» va primera a la derecha, con el contador; un clic despliega el centro de notificaciones desde el notch ([notifications.md](notifications.md)). `foo notify center open|close|toggle` hace lo mismo. Sin notificaciones no se muestra, como en el artboard «Topbar».

## Los foodies

Si hay agentes de código trabajando (y `foodies.bar` no está apagado), el notch lleva a 18 px de lo del centro los mini-foodies y el resumen («2 trabajando», «1 te necesita»), como el artboard «Mascotas de IA». Un clic despliega el panel de agentes (400 px). Sin agentes no se muestran, como en el artboard «Topbar» ([agents.md](agents.md)).

## Notch, expandir y alto

- `bar.notch false` (solo en la barra partida): el centro va en cápsulas como los costados y los paneles bajan en una tarjeta suelta debajo de la barra.
- `bar.expand false`: el notch no muestra la fecha larga y el clima al pasar el mouse.
- `bar.height` (28 a 56, por defecto 40): el alto de la fila del notch; las cápsulas miden 8 menos y la franja reservada, 4 más.
- `bar.monitors`: en qué monitores va (vacío: en todos).

## El notch

- Al pasar el mouse muestra la fecha larga y el clima.
- Un clic en la hora, el clima, la música, el CPU, la red, el Bluetooth o el volumen lo despliega con su panel: calendario del mes con el pronóstico, reproductor, redes Wi-Fi, dispositivos Bluetooth, salida y micrófono, o CPU, memoria, temperatura y disco. Sobre el **volumen**, además, la **rueda** del mouse (o dos dedos en el touchpad) sube o baja 5 puntos por muesca, sin abrir el panel; el touchpad suma sus movimientos chicos hasta completar una muesca.
- Esc o un clic afuera lo pliega.

## Lo que no muestra

Lo que no hay no se inventa: sin sensor no hay TEMP, sin batería no hay batería y sin ciudad configurada no hay clima ([weather.md](weather.md)).

## En otro borde y apagada

`bar.position` la lleva a otro borde ([ADR 0037](adr/0037-bar-toggle-and-edges.md)); el artboard solo la dibuja arriba; en los otros bordes es la misma barra, espejada o apilada.

- **Abajo:** la misma barra, espejada. El notch se redondea arriba y abre la fecha y los paneles hacia arriba.
- **A un costado:** las cápsulas, una debajo de la otra (las de la izquierda arriba, las de la derecha abajo) y solo con íconos: la hora en dos renglones, la música con la tapa, CPU y RAM con la sigla arriba del valor, la red y el volumen solo con el ícono, la campana redonda con un punto rojo. El notch va en el medio del costado y abre los paneles al lado, hacia el centro de la pantalla.

`bar.enabled` en `false` (Ajustes › Barra › «Mostrar la barra») la apaga: no hay barra y las ventanas usan toda la pantalla.

## La barra de antes

Con `bar.style fill` o `notch` vuelve la barra de antes, con los módulos de `bar.layout` ([config.md](config.md)), los mini-foodies y la campana.

## Probarla sin sesión

`tools/topbar-sheet.sh <carpeta> [es|en]` saca la barra en cada estado del artboard, y con otros módulos, diseños, sin notch y con otros altos, con `qml6` offscreen y datos de ejemplo, sin ejecutar nada. `UI_SCREENS_ONLY=bar tools/ui-screens.sh <carpeta>` la muestra en un niri anidado y aislado.
