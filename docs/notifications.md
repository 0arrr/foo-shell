# Notificaciones

foo es el servidor de notificaciones de la sesión: las aplicaciones le mandan sus avisos por D-Bus (`org.freedesktop.Notifications`, la especificación de escritorio 1.2), `food` los guarda y la shell los dibuja. Decisiones: [ADR 0019](adr/0019-servidor-de-notifications.md).

**Solo puede haber un servidor de notificaciones por sesión.** Si otro programa ya lo es (otra shell, `dunst`, `mako`...), `food` no pelea por el nombre: sigue andando sin notificaciones y lo avisa en su log y en `foo notify list`. Cerrá el otro para usar el de foo.

## Lo que se ve

- **Tarjetas** en una esquina de la pantalla (`notifications.position`, arriba a la derecha por defecto), en el monitor enfocado (o en todos, con `notifications.monitors`), las más nuevas contra el borde. Cada una muestra la aplicación, el resumen, el cuerpo (con **negrita**, *cursiva*, subrayado y enlaces), el ícono o la imagen y sus botones.
- **Un clic en la tarjeta** hace lo que la aplicación llame «acción por defecto» (por ejemplo, abrir el mensaje) y la cierra; si no tiene, solo la cierra. Un botón hace su acción. La ✕ la descarta.
- **Con el mouse encima, la tarjeta no vence.** Al sacarlo sigue con lo que le faltaba, pero con al menos 2 segundos para poder terminar de leerla. Lo hace `food` (`foo notify hold` y `release`): la UI solo avisa si el mouse entra o sale.
- **Tarjetas agrupadas**: con `notifications.group` (activado por defecto), de cada aplicación se ve la tarjeta más nueva y un renglón «y N más de <aplicación>»: un clic en él las abre todas y «descartar todas» las cierra. Las demás siguen guardadas y reaparecen al descartar la de arriba.
- **Barra de progreso**: si la aplicación manda el hint `value` (0 a 100), la tarjeta muestra una barra. Reemplazar la notificación (con el mismo `replaces_id`) la hace avanzar sin que aparezca otra tarjeta y sin volver a sonar.
- **Botones con ícono**: con el hint `action-icons`, la clave de cada botón es el nombre de un ícono y se dibuja el ícono; si el tema no lo tiene, se usa el texto.
- **Sonido**: los hints `sound-name` (un sonido del tema de freedesktop, como `message-new-instant`) y `sound-file` hacen sonar el aviso con lo que haya instalado (`pw-play`, `paplay` o `canberra-gtk-play`; sin ninguno, queda en silencio). Solo suena si la tarjeta se muestra (no con «no molestar», salvo las críticas), si la notificación es nueva y si la aplicación no mandó `suppress-sound`. Se apaga con `notifications.sound`, su volumen es propio (`notifications.sound_volume`: no toca el volumen del sistema; `pw-play` lo recibe de 0 a 1, `paplay` de 0 a 65536 y `canberra-gtk-play` en decibeles) y, si la aplicación no pide ningún sonido, suena `notifications.default_sound` (un nombre del tema como `message-new-instant`; las de urgencia baja no suenan).
- **La campana de la barra** muestra cuántas notificaciones hay guardadas (tachada si «no molestar» está activo). Un clic abre el historial, **agrupado por aplicación** (de cada una se ve la más nueva y «y N más»; un clic en el encabezado las abre, y «descartar todas» las cierra), el interruptor de **No molestar** y **Limpiar todo**.
- Los enlaces del cuerpo se abren con la aplicación predeterminada, pero solo si son `http`, `https` o `mailto`.

## Cuánto dura una tarjeta

| Urgencia | Vence a los | Con «no molestar» |
|---|---|---|
| baja | 6/10 de `notifications.timeout` | no se muestra, queda en el historial |
| normal | `notifications.timeout` segundos (7) | no se muestra, queda en el historial |
| **crítica** | **nunca** | **se muestra igual** |

La aplicación puede pedir otro tiempo (o que no venza), salvo las críticas. Al vencer, la tarjeta pasa al historial y se le avisa a la aplicación. Una notificación **transitoria** se muestra y desaparece del todo. Si llegan más de `notifications.max_visible` a la vez, la más vieja pasa al historial.

El historial vive **en memoria**: reiniciar `food` lo borra. Lo único que se guarda en disco es si «no molestar» está activo.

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
foo notify send "Copiando" "informe.pdf" --progress 20          # una barra de progreso
foo notify send "Copiando" "informe.pdf" --progress 80 --replace 12   # la hace avanzar
```

`foo notify send` escribe el número de la notificación (con `--json`, `{ "id": N }`). Opciones: `--app` (por defecto `foo`), `--icon` (nombre del tema o ruta), `--urgency low|normal|critical`, `--timeout MS` (`0`: no vence), `--action CLAVE=TEXTO` (se repite), `--transient`, `--resident`, `--progress 0-100`, `--replace ID` (actualiza esa notificación en vez de crear otra), `--sound NOMBRE` y `--action-icons`. La acción `default` es el clic en la tarjeta y no lleva botón.

`foo notify list --json` devuelve `{ "available", "dnd", "items": [...] }` (con `"reason"` si `available` es `false`). Cada elemento:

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

`foo notify dnd --json` devuelve `{ "dnd": bool }`. `foo notify dismiss --json`, `{ "dismissed": bool }`; `foo notify clear --json`, `{ "cleared": N }`.

Códigos de salida: `0` bien, `1` si no hay `food`, la notificación o la acción no existen (o el servidor de foo no está activo), `2` por un uso incorrecto.

## Probarlo sin molestar a nadie

`notify-send` (del paquete `libnotify`) sirve para probar con un cliente real:

```sh
notify-send -a "Prueba" -i dialog-information "Hola" "Cuerpo con <b>negrita</b>"
notify-send -u critical "Batería baja" "Quedan 10 minutos"
```

Para desarrollar sin tocar el servidor de tu sesión real, corré `dbus-daemon --session --print-address` y usá esa dirección en `DBUS_SESSION_BUS_ADDRESS` para `food` y para el cliente.

## Configuración

Ver [config.md](config.md#notificaciones): `notifications.position`, `notifications.timeout`, `notifications.max_visible`, `notifications.history`, `notifications.monitors` y `notifications.sound`.
