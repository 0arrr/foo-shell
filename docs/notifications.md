# Notificaciones

foo es el servidor de notificaciones de la sesión: las aplicaciones le mandan sus avisos por D-Bus (`org.freedesktop.Notifications`, la especificación de escritorio 1.2), `food` los guarda y la shell los dibuja. Decisiones: [ADR 0019 de Fu](https://github.com/0x0ar/fu/blob/main/docs/adr/0019-servidor-de-notificaciones.md) (el servidor) y [ADR 0017](adr/0017-notifications-osd-from-design.md) (cómo se ven).

**Solo puede haber un servidor de notificaciones por sesión.** Si otro programa ya lo es (otra shell, `dunst`, `mako`...), `food` no pelea por el nombre: sigue andando sin notificaciones y lo avisa en su log y en `foo notify list`. Cerrá el otro para usar el de foo.

## Lo que se ve

Todo está copiado del artboard «NotifyOSD» del canvas de diseño ([ADR 0017](adr/0017-notifications-osd-from-design.md)); las comparaciones están en [media/notifications](media/notifications/).

- **Tarjetas** de 380 px a 56 px de arriba y 16 del borde (`notifications.position`: `top-right` por defecto, `top-left`, `top-center` debajo del notch, `bottom-right` o `bottom-left`), en el monitor enfocado (o en todos, con `notifications.monitors`), con 10 px entre ellas. **La más nueva queda abajo** y entra deslizándose 24 px desde el borde con un fundido (340 ms, `cubic-bezier(0.2, 0, 0, 1)`; con `animations.notifications` apagado aparece de golpe). Cada una: un cuadrado de color de 40 px con la imagen de la notificación, el ícono de la aplicación o su inicial; la aplicación y «ahora»; el resumen; el cuerpo (con **negrita**, *cursiva*, subrayado y enlaces); la ✕; la barra de progreso si hay; y los botones abajo a la derecha (el primero lleno).
- **Íconos**: el ícono que manda la aplicación (`app_icon`, o el hint `image-path` cuando trae un nombre, como hace `notify-send -i firefox`) se busca en el tema de íconos; una ruta (`/…` o `file://…`) se abre como archivo. Si el tema no lo tiene, se ve la inicial de la aplicación sobre un color que sale de su nombre (los contenedores primario, terciario y secundario del tema).
- **Un clic en la tarjeta** hace lo que la aplicación llame «acción por defecto» (por ejemplo, abrir el mensaje) y la cierra; si no tiene, solo la cierra. Un botón hace su acción. La ✕ la descarta.
- **Con el mouse encima, la tarjeta no vence.** Al sacarlo sigue con lo que le faltaba, pero con al menos 2 segundos para poder terminar de leerla. Lo hace `food` (`foo notify hold` y `release`): la UI solo avisa si el mouse entra o sale.
- **Tarjetas agrupadas** (`notifications.group`, **apagado por defecto**: el diseño no agrupa): de cada aplicación se ve la tarjeta más nueva y un renglón «y N más de <aplicación>»: un clic en él las abre todas y «Descartar todas» las cierra.
- **Barra de progreso**: si la aplicación manda el hint `value` (0 a 100), la tarjeta muestra una barra. Reemplazar la notificación (con el mismo `replaces_id`) la hace avanzar sin que aparezca otra tarjeta y sin volver a sonar.
- **Botones con ícono**: con el hint `action-icons`, la clave de cada botón es el nombre de un ícono y se dibuja el ícono; si el tema no lo tiene, se usa el texto.
- **Sonido**: los hints `sound-name` (un sonido del tema de freedesktop, como `message-new-instant`) y `sound-file` hacen sonar el aviso con lo que haya instalado (`pw-play`, `paplay` o `canberra-gtk-play`; sin ninguno, queda en silencio). Solo suena si la tarjeta se muestra (no con «no molestar», salvo las críticas), si la notificación es nueva y si la aplicación no mandó `suppress-sound`. Se apaga con `notifications.sound`, su volumen es propio (`notifications.sound_volume`: no toca el volumen del sistema; `pw-play` lo recibe de 0 a 1, `paplay` de 0 a 65536 y `canberra-gtk-play` en decibeles) y, si la aplicación no pide ningún sonido, suena `notifications.default_sound` (un nombre del tema como `message-new-instant`; las de urgencia baja no suenan).
- **La campana de la barra** (una cápsula con el contador rojo de las guardadas; tachada con «no molestar») abre el **centro de notificaciones**, que despliega el notch: «Notificaciones», el interruptor de **No molestar**, el historial (la más nueva arriba, con hace cuánto llegó y una ✕ para descartarla), «No hay notificaciones» si está vacío y **Borrar todo**. Si el historial no entra, se desplaza adentro. También se abre con `foo notify center` (para un atajo). En la barra de antes (`bar.style` `fill` o `notch`) es el mismo contenido en un menú.
- Los enlaces del cuerpo se abren con la aplicación predeterminada, pero solo si son `http`, `https` o `mailto`.
- Una tarjeta crítica se ve igual que las demás (el diseño no las distingue): la diferencia es que no vence sola.

## Cuánto dura una tarjeta

| Urgencia | Vence a los | Con «no molestar» |
|---|---|---|
| baja | 6/10 de `notifications.timeout` | no se muestra, queda en el historial |
| normal | `notifications.timeout` segundos (7) | no se muestra, queda en el historial |
| **crítica** | **nunca** | **se muestra igual** (salvo con `notifications.critical_in_dnd` apagado) |

**Aplicaciones silenciadas** (`notifications.muted_apps`, se cambia con `foo notify mute|unmute`): lo que mandan va directo al historial, sin tarjeta ni sonido, sea de la urgencia que sea. Se reconocen por el nombre de la aplicación o por su `.desktop`, sin distinguir mayúsculas.

La aplicación puede pedir otro tiempo (o que no venza), salvo las críticas. Al vencer, la tarjeta pasa al historial y se le avisa a la aplicación. Una notificación **transitoria** se muestra y desaparece del todo. Si llegan más de `notifications.max_visible` a la vez, la más vieja pasa al historial.

El historial vive **en memoria**: reiniciar `food` lo borra. Lo único que se guarda en disco es si «no molestar» está activo.

## El OSD

El cartel que aparece un momento al cambiar algo (artboard «NotifyOSD»): una cápsula de 56 px centrada a 84 px del borde de abajo (`osd.position: top`, del de arriba), con el ícono, una barra y el número, o solo un texto:

| Cartel | Cuándo | Muestra |
|---|---|---|
| Volumen | cambió el volumen o el silencio de la salida | barra primaria y `45%` (o «mudo») |
| Brillo | cambió el brillo de la pantalla | barra rosa (onTertiaryContainer) y `70%` |
| Micrófono | cambió el volumen o el silencio del micrófono (no está en el diseño; mismo estilo) | barra primaria y `60%` (o «mudo») |
| Teclado | cambió la distribución activa (con más de una configurada) | «Teclado: English (US)» |
| Bloq Mayús | se prendió o apagó la luz de Bloq Mayús | «Bloq Mayús activado/desactivado» |

No importa quién hizo el cambio (una tecla, la barra, otra aplicación): la UI mira lo que informa `food` (`system` y la distribución del snapshot). No aparece en la primera lectura ni cuando un dispositivo aparece o desaparece, ni con los ajustes rápidos abiertos. Dura `osd.timeout` milisegundos (1500) desde el último cambio; `osd.enabled` lo apaga. Entra subiendo 12 px y creciendo desde 0,96 (260 ms) y se va de golpe, como en el diseño.

`foo osd show volume|brightness|mic [0-150]`, `foo osd show layout` y `foo osd show caps [on|off]` lo muestran sin cambiar nada (para un atajo del compositor o para probar la UI).

## Desde la terminal

Todo necesita `food`.

```sh
foo notify list                 # las guardadas, las más nuevas primero (--json para scripts)
foo notify send "Listo" "La copia terminó" --app Respaldos --icon emblem-ok
foo notify send "Reunión" "En 5 minutos" --urgency critical --action default=Abrir --action snooze=Posponer
foo notify dismiss 12           # descarta una (si no existe, no es un error)
foo notify clear                # descarta todas
foo notify dnd on               # no molestar (off, toggle; sin argumento, el estado)
foo notify action 12 snooze     # aprieta el botón «snooze» de la 12
foo notify hold 12              # detiene el vencimiento de la tarjeta (release lo retoma)
foo notify apps                 # las aplicaciones que notificaron y las silenciadas (--json)
foo notify mute Telegram        # la silencia (unmute la vuelve a escuchar); no necesita food
foo notify center               # abre o cierra el centro de notificaciones (open, close, toggle)
foo osd show volume 45          # muestra el OSD sin cambiar nada (brightness, mic, layout, caps on|off)
foo notify send "Copiando" "informe.pdf" --progress 20          # una barra de progreso
foo notify send "Copiando" "informe.pdf" --progress 80 --replace 12   # la hace avanzar
```

`foo notify send` escribe el número de la notificación (con `--json`, `{ "id": N }`). Opciones: `--app` (por defecto `foo`), `--icon` (nombre del tema o ruta), `--urgency low|normal|critical`, `--timeout MS` (`0`: no vence), `--action CLAVE=TEXTO` (se repite), `--transient`, `--resident`, `--progress 0-100`, `--replace ID` (actualiza esa notificación en vez de crear otra), `--sound NOMBRE` y `--action-icons`. La acción `default` es el clic en la tarjeta y no lleva botón.

`foo notify list --json` devuelve `{ "available", "dnd", "items": [...], "position" }` (con `"reason"` si `available` es `false`; `position` es `notifications.position`, para que la UI sepa dónde dibujar las tarjetas). Cada elemento:

| Campo | Significado |
|---|---|
| `id` | Número de la notificación |
| `app`, `icon`, `summary`, `body` | Aplicación, ícono (nombre o ruta), resumen y cuerpo (ya limpio: solo `<b>`, `<i>`, `<u>`, `<br>` y enlaces seguros) |
| `image` | Ruta de un PNG (un avatar, una carátula) o `""` |
| `urgency` | `low`, `normal` o `critical` |
| `progress` | De 0 a 100, o `null` si no tiene barra |
| `action_icons` | `true` si las claves de `actions` son nombres de ícono |
| `actions` | `[{ "key", "label" }]` |
| `category`, `desktop_entry` | Lo que haya dicho la aplicación |
| `time_ms` | Cuándo llegó, en milisegundos desde 1970 |
| `popup` | Se está mostrando como tarjeta |
| `transient`, `resident` | Ver arriba |

`foo notify apps --json` devuelve `[{ "app", "icon", "count", "last", "muted" }]`: las aplicaciones del historial, la que notificó último primero (`last` en milisegundos desde 1970; `icon`, el de su notificación más nueva que tenga uno, o `""`), y al final las silenciadas que no tienen nada en el historial (`count: 0`, `last: null`), para poder quitarles el silencio. Sale del historial en memoria: lo descartado o lo de antes de reiniciar `food` no cuenta. `foo notify mute|unmute --json` devuelve `{ "app", "muted" }`.

`foo notify dnd --json` devuelve `{ "dnd": bool }`. `foo notify dismiss --json`, `{ "dismissed": bool }`; `foo notify clear --json`, `{ "cleared": N }`.

Códigos de salida: `0` bien, `1` si no hay `food`, la notificación o la acción no existen (o el servidor de foo no está activo), `2` por un uso incorrecto.

## Probarlo sin molestar a nadie

`notify-send` (del paquete `libnotify`) sirve para probar con un cliente real:

```sh
notify-send -a "Prueba" -i dialog-information "Hola" "Cuerpo con <b>negrita</b>"
notify-send -u critical "Batería baja" "Quedan 10 minutos"
```

Para desarrollar sin tocar el servidor de tu sesión real:

- `tools/notify-sheet.sh <carpeta> [idioma] [estados…]`: las tarjetas, el centro y el OSD en cada estado del artboard (qml6 offscreen, con los datos de ejemplo del artboard; `shell/notifications/notify-sheet.qml`).
- `tools/notify-screens.sh <carpeta>`: la UI de verdad (Quickshell y `food`) en un niri anidado con HOME, `XDG_RUNTIME_DIR` y D-Bus propios (`dbus-run-session`); manda notificaciones con `notify-send` dentro del niri y muestra el OSD con `foo osd show`.

## Configuración

Ver [config.md](config.md#notificaciones): `notifications.position`, `notifications.timeout` (en segundos), `notifications.max_visible`, `notifications.history`, `notifications.monitors`, `notifications.sound`, `notifications.sound_volume`, `notifications.default_sound`, `notifications.group`, `notifications.critical_in_dnd` y `notifications.muted_apps`; y `osd.enabled`, `osd.position` y `osd.timeout` (en milisegundos).
