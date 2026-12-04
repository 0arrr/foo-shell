# Textos de food (ver la tabla de la skill foo-i18n).

## Lo que anota en el registro (journal)

food-already-running = ya hay un food corriendo en { $path }
food-listening = conectado a { $compositor }, escuchando en { $path }
food-niri-config-created = no había configuración de niri: creé { $path } con la de foo y los colores del tema (fooos setup la rehace con la de niri por defecto)
food-listening-without-compositor = esta sesión no es de niri, de Hyprland ni de Umbriel: sigo sin espacios de trabajo ni ventanas (todo lo demás anda); escuchando en { $path }
food-client-error = cliente: { $reason }
food-notifications-error = notificaciones: { $reason }
food-notifications-running = servidor de notificaciones activo

## Los errores que contesta por el socket (el CLI y la UI los muestran)

food-state-unavailable = estado no disponible
food-request-unknown = pedido desconocido: { $request }
food-field-missing = falta el campo "{ $field }"
food-field-missing-number = falta el campo "{ $field }" (un número)
food-json-invalid = JSON inválido: { $reason }
food-launcher-action-invalid = la acción del lanzador tiene que ser toggle, open o close
food-wallpaper-picker-action-invalid = la acción del visor de fondos tiene que ser toggle, open o close
food-power-menu-action-invalid = la acción de la ventana de energía tiene que ser toggle, open o close
food-screenshot-tool-action-invalid = la acción de la barra de capturas tiene que ser toggle, open o close
food-lock-state-invalid = `locked` tiene que ser true o false
food-logind-unavailable = no se pudo escuchar a logind (bloquear con loginctl y antes de suspender no va a andar): { $reason }
food-lock-inhibit-reason = Bloquear la pantalla antes de suspender
food-welcome-action-invalid = la acción de la bienvenida tiene que ser toggle, open o close
food-notify-center-action-invalid = la acción del centro de notificaciones tiene que ser toggle, open o close
food-osd-kind-invalid = el OSD tiene que ser volume, brightness, mic, layout o caps
food-settings-action-invalid = la acción de los ajustes tiene que ser toggle, open o close
food-settings-tab-invalid = la pestaña de los ajustes es un nombre en minúsculas
food-date-invalid = "{ $field }" tiene que ser AAAA-MM-DD
food-range-invalid = { $max ->
    [one] el rango tiene que ser de 1 día
   *[other] el rango tiene que ser de 1 a { $max } días
}
food-notifications-inactive = las notificaciones de foo no están activas: { $reason }
food-notifications-not-started = las notificaciones de foo todavía no arrancaron
food-notify-timeout-invalid = "timeout" tiene que ser un número de milisegundos
food-notify-actions-not-a-list = "actions" tiene que ser una lista
food-notify-action-incomplete = cada acción necesita "key" y "label"
food-notify-progress-invalid = "progress" tiene que ser un número de 0 a 100
food-notify-replaces-id-invalid = "replaces_id" tiene que ser el número de una notificación
food-notify-sound-invalid = "sound" tiene que ser un nombre de sonido (letras, números, - y _)
food-notify-enabled-invalid = "enabled" tiene que ser true, false o "toggle"

## Los avisos del calendario

food-reminder-app = Calendario
food-reminder-now = Hoy a las { $time } (ahora)
food-reminder-soon = Hoy a las { $time } (en { $minutes } min)
food-reminder-now-at-place = Hoy a las { $time } (ahora) · { $place }
food-reminder-soon-at-place = Hoy a las { $time } (en { $minutes } min) · { $place }

## La luz nocturna

food-night-exited = la luz nocturna: { $tool } se cerró ({ $status })
food-night-failed = la luz nocturna: no se pudo arrancar { $tool }: { $reason }

food-rgb-restore-failed = las luces RGB: no se pudo volver a aplicar lo guardado: { $error }
food-rgb-server-exited = las luces RGB: el servidor de OpenRGB se cerró
food-rgb-server-failed = las luces RGB: no se pudo arrancar el servidor de OpenRGB: { $reason }
