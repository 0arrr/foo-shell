# Textos de core (ver la tabla de la skill foo-i18n).

## foo-config: los módulos de la barra (`BAR_MODULES`, el id del mensaje está en la tabla)

# @dynamic
config-bar-module-launcher = Botón del lanzador de aplicaciones
# @dynamic
config-bar-module-workspaces = Espacios de trabajo
# @dynamic
config-bar-module-title = Título de la ventana enfocada
# @dynamic
config-bar-module-clock = Hora y fecha (abre el calendario)
# @dynamic
config-bar-module-foodies = Los foodies, las mascotas de los agentes
# @dynamic
config-bar-module-tray = Bandeja del sistema
# @dynamic
config-bar-module-notifications = Notificaciones
# @dynamic
config-bar-module-media = Música
# @dynamic
config-bar-module-cpu = Uso del procesador
# @dynamic
config-bar-module-memory = Uso de la memoria
# @dynamic
config-bar-module-network = Red cableada
# @dynamic
config-bar-module-wifi = Wi-Fi
# @dynamic
config-bar-module-bluetooth = Bluetooth
# @dynamic
config-bar-module-volume = Volumen
# @dynamic
config-bar-module-battery = Batería
# @dynamic
config-bar-module-settings = Ajustes rápidos
# @dynamic
config-bar-module-status = Estado de food y nombre del compositor

## foo-config: errores de la configuración

config-bar-module-unknown = no hay un módulo de la barra que se llame «{ $id }» (los hay: { $modules })
config-bar-layout-not-a-module = bar.layout.{ $part }: «{ $id }» no es un módulo de la barra (los hay: { $modules })
config-bar-layout-repeated = bar.layout: el módulo «{ $id }» está más de una vez (cada uno va en un solo lugar)
config-language-unknown = idioma desconocido: { $code } (hay auto, { $languages })
config-value-invalid = valor inválido para { $key }: { $reason }
config-key-unknown = clave desconocida: { $key }
config-out-of-range = { $key } tiene que estar entre { $min } y { $max } (llegó { $value })
config-out-of-range-minutes = { $key } tiene que estar entre { $min } y { $max } minutos (llegó { $value })
config-out-of-range-milliseconds = { $key } tiene que estar entre { $min } y { $max } milisegundos (llegó { $value })
config-empty-paths = { $key } no puede tener rutas vacías
config-wallpaper-favorites-invalid = wallpaper.favorites admite hasta { $max } rutas, ninguna vacía ni de más de { $max_length } caracteres
config-wallpaper-monitors-invalid = wallpaper.monitors: cada monitor lleva un nombre (hasta { $max_length } caracteres) y la ruta de una imagen
config-default-sound-invalid = notifications.default_sound tiene que ser el nombre de un sonido del tema (letras, números, - _ .), llegó { $value }
config-theme-name-invalid = theme.name tiene que ser un nombre de tema (minúsculas, números, - y _; hasta 32 caracteres), llegó { $value }
config-theme-font-invalid = theme.font tiene que ser el nombre de una familia de letra (hasta 64 caracteres, sin símbolos raros), llegó { $value }
config-theme-scheme-invalid = theme.scheme tiene que ser uno de: { $schemes } (llegó { $value })
config-theme-color-invalid = { $key } tiene que ser un color #rrggbb (o vacío para usar el del tema), llegó { $value }

## foo-config: temas, fondos y colores sacados de una imagen

config-theme-file-invalid = tema { $origin }: { $reason }
config-theme-file-color-invalid = tema { $origin }: { $key } tiene que ser un color #rrggbb (llegó { $value })
config-theme-name-rules = el nombre de un tema tiene que ser minúsculas, números, - y _ (hasta 32), llegó { $value }
config-theme-not-found = no hay un tema que se llame «{ $name }» (probá `foo theme list`)
config-theme-no-wallpaper = no hay un fondo de pantalla del que sacar los colores (probá `foo wallpaper set <imagen>`)
config-matugen-bad-json = matugen no dio un JSON válido: { $reason }
config-matugen-missing-color = matugen no trajo el color «{ $name }»
config-matugen-not-installed = falta `matugen`, que saca los colores de la imagen (en Arch: pacman -S matugen)
config-matugen-run-failed = no pude correr matugen: { $reason }
config-matugen-not-started = no pude correr matugen
config-matugen-timeout = { $seconds ->
    [one] matugen tardó más de 1 segundo
   *[other] matugen tardó más de { $seconds } segundos
}
config-matugen-no-details = sin detalles
config-matugen-failed = matugen no pudo sacar colores de la imagen: { $reason }
config-wallpaper-unreadable = no pude leer el fondo de pantalla { $path }: { $reason }
config-not-a-file = { $path } no es un archivo
config-video-unreadable = no pude leer el video { $path }: { $reason }
config-dir-create-failed = no pude crear { $path }: { $reason }
config-ffmpeg-not-installed = falta `ffmpeg`, que saca un cuadro del video para los colores y la miniatura (en Arch: pacman -S ffmpeg)
config-ffmpeg-run-failed = no pude correr ffmpeg: { $reason }
config-ffmpeg-no-frame = ffmpeg no pudo sacar un cuadro de { $path }

## foo-agent: el estado de los agentes, sus hooks y sus skills

agent-state-unknown = estado desconocido: { $state } (los válidos son { $valid })
agent-activity-unknown = actividad desconocida: { $kind } (las válidas son { $valid })
agent-name-empty = { $what } no puede estar vacío
agent-name-too-long = { $what } no puede pasar de { $max } caracteres
agent-name-control-chars = { $what } no puede tener caracteres de control
agent-hook-invalid-json = el hook no es JSON válido: { $reason }
agent-hook-missing-field = falta { $field }
agent-settings-not-an-object = la configuración no es un objeto JSON
agent-hooks-not-an-object = `hooks` no es un objeto JSON
agent-hooks-event-not-a-list = `hooks.{ $event }` no es una lista
agent-settings-invalid-json = no es JSON válido: { $reason }
agent-unknown = { $agent }: no conozco ese agente
agent-connect-hooks = claude-code: hooks en { $path }
agent-connect-plugin = opencode: plugin en { $path }
agent-connect-link-not-ours = { $path } ya existe y no es de foo
agent-connect-file-not-a-link = { $path } ya existe y no es un enlace de foo

## foo-compositor: errores de la capa de compositores

compositor-none-detected = no se detectó un compositor soportado (Niri, Hyprland o Umbriel); probá con FOO_COMPOSITOR=niri|hyprland|umbriel
compositor-unsupported = foo se compiló sin soporte para { $name }
compositor-invalid-argument = argumento inválido: { $reason }
compositor-io-error = error de E/S: { $reason }
compositor-json-error = error de JSON: { $reason }
compositor-hyprland-no-socket = no encontré el socket de Hyprland para la instancia { $instance }
compositor-events-closed = { $name } cerró la conexión de eventos
compositor-workspace-empty = workspace vacío
compositor-workspace-id-invalid = id de workspace inválido: { $id }
compositor-workspace-not-found = no hay un workspace con id { $id }
compositor-window-not-found = no hay una ventana con id { $id }
compositor-niri-missing-reply = niri no devolvió { $name }
compositor-niri-unexpected-reply = respuesta inesperada de niri: { $reply }
compositor-niri-event-without-id = { $event } sin id
compositor-umbriel-no-output = umbriel no dio su salida

## foo-notify: el servidor de notificaciones

notify-dir-create-failed = no pude crear { $path }: { $reason }
notify-name-taken = otro programa ya es el servidor de notificaciones ({ $name }): cerralo para usar el de foo
notify-register-failed = no pude registrar el servidor de notificaciones: { $reason }
notify-urgency-unknown = urgencia desconocida: { $urgency } (las válidas son { $valid })
notify-not-found = no existe la notificación { $id }
notify-action-not-found = la notificación { $id } no tiene la acción "{ $key }"
