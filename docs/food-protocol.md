# Protocolo de `food`

Socket Unix en `$XDG_RUNTIME_DIR/foo/food.sock`. JSON por línea: un pedido por línea, una respuesta por línea.

## Pedidos

| Pedido | Respuesta |
|---|---|
| `{"request":"ping"}` | `{"ok":"pong"}` |
| `{"request":"snapshot"}` | `{"ok": <Snapshot>}` |
| `{"request":"config"}` | `{"ok": <Config>}` (ver [config.md](config.md)); `{"error":"..."}` si el archivo es inválido |
| `{"request":"calendar_events","from":"AAAA-MM-DD","to":"AAAA-MM-DD"}` | `{"ok": {"from", "to", "events": [{"id","title","date","time","repeat","source"}]}}`: los eventos del calendario (propios y de los `.ics`; ver [calendar.md](calendar.md)). Sin `from`, hoy; sin `to`, 41 días después; hasta 400 días |
| `{"request":"calendar_refresh"}` | `{"ok":"sent"}`: avisa a los suscriptores que cambiaron los eventos (`calendar_changed`); lo manda `foo calendar add` y `remove` |
| `{"request":"stats"}` | `{"ok": {"available", "cpu": {"percent", "cores": [...], "load": [1m, 5m, 15m]}, "memory": {"total_kb", "used_kb", "percent", "swap_total_kb", "swap_used_kb", "swap_percent"}, "temperature", "gpu_temperature", "temperatures": [{"chip","label","celsius"}]}}. Con `"processes":true` suma `"processes": {"cpu": [...], "memory": [...]}` (los 5 que más usan): uso de CPU y memoria (ver [calendar.md](calendar.md)). La CPU se mide **entre un pedido y el siguiente** (pedidos a menos de 0,5 s comparten la medición); no hay evento: se pregunta cada tanto |
| `{"request":"theme"}` | `{"ok": {"name", "source", "image", "colors": {"base","surface","accent","text","dim","danger"}, "overridden": [...], "error": null\|"…"}}`: el tema de colores ya resuelto (`source` es `theme` o `wallpaper`; con `wallpaper`, `image` es de donde salieron; si hubo que usar otro, `error` dice por qué) (ver [themes.md](themes.md)). Cuando cambia, llega `config_changed` |
| `{"request":"system"}` | `{"ok": <System>}`: audio, red y Bluetooth (ver [system.md](system.md)). Con `"fresh":true` lee el sistema en el momento, en vez de usar lo último que sondeó `food`: sirve después de una acción para ver el resultado ya. Con `"levels":true` refresca solo el volumen y el brillo (rápido: no lee la red ni el Bluetooth): lo usan `foo volume` y `foo brightness` al terminar, para que el OSD no espere al próximo ciclo |
| `{"request":"wifi_list"}` | `{"ok": [<AccessPoint>]}`: redes Wi-Fi a la vista (ver [system.md](system.md)). Con `"rescan":true` pide un escaneo nuevo, que tarda unos segundos: conviene hacerlo por una conexión aparte |
| `{"request":"apps","query":"…","limit":8}` | `{"ok": [<App>]}`: aplicaciones que coinciden, mejores primero (vacía: las más usadas). `limit` por defecto 8, máximo 50 (ver [launcher.md](launcher.md)) |
| `{"request":"launcher_search","query":"…","limit":8,"tab":"apps"}` (`limit` hasta 200) | `{"ok": {"results": [<Item>], "note": "…"\|null}}`: la búsqueda completa del lanzador (aplicaciones y ventanas; con prefijo, ventanas, archivos o comandos). `tab` es opcional (`apps`, `windows`, `files`, `emoji` o `packages`): sin prefijo escrito se busca lo de esa pestaña, y sin `tab` se mezclan aplicaciones y ventanas. Cada `Item` trae `kind`, `title`, `subtitle`, `icon`, `action` (los argumentos de `foo` que lo activan) y `tag` (una etiqueta corta opcional). `note` es un aviso para mostrar en vez de resultados (por ejemplo `Indexando archivos…`). Ver [launcher.md](launcher.md) |
| `{"request":"wallpaper_picker","action":"toggle"}` | `{"ok":"sent"}`. `action` es `toggle`, `open` o `close`. `food` solo lo reenvía a la UI como el evento `wallpaper_picker` |
| `{"request":"settings","action":"open","tab":"bar"}` | `{"ok":"sent"}`. `action` es `toggle`, `open` (por defecto) o `close`; `tab` es opcional (`bar`, `theme`, `wallpaper`, `launcher`, `notifications`, `foodies`, `system` o `animations`). `food` solo lo reenvía a la UI como el evento `settings` |
| `{"request":"power_menu","action":"toggle"}` | `{"ok":"sent"}`. `action` es `toggle`, `open` o `close`; `food` solo lo reenvía a la UI como el evento `power_menu` (la ventana de apagar y reiniciar, ver [power.md](power.md)) |
| `{"request":"welcome","action":"open"}` | `{"ok":"sent"}`. `action` es `toggle`, `open` o `close`; `food` solo lo reenvía a la UI como el evento `welcome` (la bienvenida del primer inicio, ver [welcome.md](welcome.md)) |
| `{"request":"launcher","action":"toggle"}` | `{"ok":"sent"}`. `action` es `toggle`, `open` o `close`; `food` solo lo reenvía a los suscriptores como el evento `launcher` |
| `{"request":"agent"}` | `{"ok": <Status>}`: el estado de los agentes de código (ver [agents.md](agents.md)). `Status` trae `state`, `agent`, `task` y `sessions` (cada una con `agent`, `session`, `state`, `task` y `updated_ms`) |
| `{"request":"agent_set","state":"coding","agent":"claude","session":"a","task":"Edit main.rs"}` | `{"ok": <Status>}`. Solo `state` es obligatorio (`agent` vale `unknown` y `session`, `default`). Un `state` desconocido o un nombre vacío da `{"error":"..."}` |
| `{"request":"agent_clear","agent":"claude","session":"a"}` | `{"ok": <Status>}`. Borra las sesiones que coinciden; sin `agent` ni `session`, todas |
| `{"request":"notifications"}` | `{"ok": {"available", "dnd", "items": [<Notification>]}}`: las notificaciones guardadas, las más nuevas primero (ver [notifications.md](notifications.md)). Si otro programa es el servidor de notificaciones, `available` es `false` y trae `reason` |
| `{"request":"notify","summary":"…","body":"…","app":"…","icon":"…","urgency":"normal","timeout":-1,"actions":[{"key":"…","label":"…"}],"transient":false,"resident":false,"progress":40,"replaces_id":N,"sound":"…","action_icons":false}` | `{"ok": {"id": N}}`. Solo `summary` es obligatorio. `progress` es de 0 a 100, `replaces_id` actualiza esa notificación y `sound` es el nombre de un sonido del tema |
| `{"request":"notify_dismiss","id":N}` | `{"ok": {"dismissed": bool}}`: no es un error que ya no exista |
| `{"request":"notify_clear"}` | `{"ok": {"cleared": N}}` |
| `{"request":"notify_dnd","enabled":true}` | `{"ok": {"dnd": bool}}`. `enabled` es `true`, `false` o `"toggle"`; sin él, solo el estado |
| `{"request":"notify_hold","id":N,"hold":true}` | `{"ok": {"found": bool}}`. Detiene (`hold` verdadero) o retoma el vencimiento de la tarjeta: lo usa la UI mientras el mouse está encima |
| `{"request":"notify_action","id":N,"key":"…"}` | `{"ok":"invoked"}`: aprieta un botón (la aplicación recibe `ActionInvoked`). Error si la notificación o la acción no existen |
| `{"request":"media"}` | `{"ok": {"available", "active", "players": [<Player>], "read_at_ms"}}`: los reproductores de música y video (ver [music.md](music.md)). `position_us` de cada uno es la posición **en `read_at_ms`** (milisegundos desde 1970): la UI la va corriendo sola. Con `"fresh":true` lee en el momento y avisa a los suscriptores si algo cambió |
| `{"request":"subscribe"}` | `{"ok":"subscribed"}` y después un `Event` por línea mientras la conexión siga abierta |

Los errores tienen la forma `{"error":"<mensaje>"}`.

Los tipos `Snapshot` y `Event` están descritos en [compositor-model.md](compositor-model.md).

Uso típico desde la UI: pedir `snapshot` en una conexión, abrir otra con `subscribe` y aplicar los eventos al estado.

## Eventos repetidos

`food` solo difunde un evento si cambia su estado interno. Los eventos que el compositor repite sin que cambie nada (por ejemplo `window_focused` dos veces seguidas o un `workspaces_changed` idéntico al anterior) no llegan a los suscriptores. Como los suscriptores aplican los eventos sobre su propio snapshot, el resultado es el mismo.

## Eventos propios de `food`

Además de los eventos del compositor (ver [compositor-model.md](compositor-model.md)), los suscriptores reciben:

| `event` | Cuándo |
|---|---|
| `calendar_changed` | Cambiaron los eventos del calendario (se agregó o quitó uno). No trae el contenido: hay que volver a pedirlo con `calendar_events`. |
| `wallpaper_reload` | Cambió el contenido de una imagen de fondo sin cambiar su nombre (`food` mira la fecha de los archivos cada segundo): la UI la vuelve a cargar. No trae contenido. |
| `power_menu` | Alguien pidió abrir, cerrar o alternar la ventana de energía (`foo power menu`). Trae `action`: `toggle`, `open` o `close`. |
| `wallpaper_picker` | Alguien pidió abrir, cerrar o alternar el visor de fondos (`foo wallpaper picker`). Trae `action`: `toggle`, `open` o `close`. |
| `settings` | Alguien pidió abrir, cerrar o alternar la ventana de ajustes (`foo settings …`). Trae `action` (`toggle`, `open` o `close`) y `tab` (puede ser vacío). |
| `config_changed` | Cambió el archivo de configuración. No trae el contenido: hay que pedirlo con `{"request":"config"}`. |
| `launcher` | Alguien pidió abrir, cerrar o alternar el lanzador (`foo launcher …`). Trae `action`: `toggle`, `open` o `close`. |
| `system_changed` | Cambió el estado de audio, red o Bluetooth. No trae el contenido: hay que pedirlo con `{"request":"system"}`. |
| `notifications_changed` | Cambió algo de las notificaciones (llegó, venció, se descartó o cambió «no molestar»). No trae el contenido: hay que pedirlo con `{"request":"notifications"}`. |
| `media_changed` | Cambió algo de los reproductores de música (otra pista, play o pausa, un reproductor que aparece o se va, un salto en la barra). No trae el contenido: hay que pedirlo con `{"request":"media"}`. **La posición que avanza sola mientras suena no avisa.** |
| `agent_changed` | Cambió el estado de los agentes (una sesión nueva, otro estado o tarea, una sesión borrada o vencida). No trae el contenido: hay que pedirlo con `{"request":"agent"}`. Repetir el mismo estado no avisa. |
