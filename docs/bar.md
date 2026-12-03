# La barra

La barra por defecto es la del diseño: el artboard «Topbar» del canvas, copiado medida por medida ([ADR 0009](adr/0009-identical-to-design.md)). Va arriba y reserva 44 px (con el alto por defecto). Todo lo que sigue se cambia desde la página **Barra** de Ajustes ([settings.md](settings.md)) o con `foo config set` ([ADR 0015](adr/0015-bar-modules-and-styles.md)).

## Formas

- **Partida** (`bar.island false`, por defecto):
  - a la izquierda, el botón del launcher, los workspaces y la música;
  - en el centro, el notch con la fecha, la hora y el clima;
  - a la derecha, la bandeja, CPU/RAM/TEMP, la distribución de teclado, la red, el Bluetooth, el volumen y la batería (si hay), el botón que cambia de forma y el de energía.
- **Isla** (`bar.island true`): todo eso adentro del notch.
- `bar.style modular` deja las cápsulas sueltas; `solid` les pone una franja de fondo.

## Qué módulo va dónde (`bar.modules`)

Tres listas, `left`, `center` y `right`, de **grupos**: los módulos de un grupo comparten cápsula. Los del centro van en el notch. Un módulo que no está en ninguna lista no se muestra.

## Colocar un módulo (barra de antes)

**Solo con la barra de antes** (`bar.style fill` o `notch`, o `bar.position` en otro borde). En la barra del diseño (`modular` y `solid`) `foo bar move` **no mueve nada**: escribe en `bar.layout`, que esa barra no lee; para ella se usa `bar.modules` (arriba) o la página **Barra** de Ajustes.

`foo bar move <módulo> <start|left|top|center|end|right|bottom|hidden> [posición]` coloca un módulo en una de las partes de la barra de antes:

- `start`, `left` o `top`: se pone a la izquierda (o arriba, en una barra vertical).
- `center`: lo deja en el centro.
- `end`, `right` o `bottom`: se pone a la derecha (o abajo, en una barra vertical).
- `hidden`: lo saca de la barra.

La posición es un número desde 1 y mueve el módulo dentro de la lista de `bar.layout` ([config.md](config.md)).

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
- Un clic en la hora, el clima, la música, el CPU, la red, el Bluetooth o el volumen lo despliega con su panel: calendario del mes con el pronóstico, reproductor, redes Wi-Fi, dispositivos Bluetooth, salida y micrófono, o CPU, memoria, temperatura y disco.
- Esc o un clic afuera lo pliega.

## Lo que no muestra

Lo que no hay no se inventa: sin sensor no hay TEMP, sin batería no hay batería y sin ciudad configurada no hay clima ([weather.md](weather.md)).

## La barra de antes

Con `bar.style fill` o `notch`, o con `bar.position` en otro borde, vuelve la barra de antes, con los módulos de `bar.layout` ([config.md](config.md)), los mini-foodies y la campana.

## Probarla sin sesión

`tools/topbar-sheet.sh <carpeta> [es|en]` saca la barra en cada estado del artboard, y con otros módulos, diseños, sin notch y con otros altos, con `qml6` offscreen y datos de ejemplo, sin ejecutar nada. `UI_SCREENS_ONLY=bar tools/ui-screens.sh <carpeta>` la muestra en un niri anidado y aislado.
