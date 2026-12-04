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
config-bar-modules-unknown = bar.modules.{ $part }: «{ $id }» no es un módulo de la barra (los hay: { $modules })
config-bar-modules-repeated = bar.modules: el módulo «{ $id }» está más de una vez (cada uno va en un solo lugar)
config-bar-modules-empty-group = bar.modules.{ $part }: hay un grupo vacío (cada grupo lleva al menos un módulo)
config-not-a-choice = { $key }: «{ $value }» no es una opción (las hay: { $options })
config-language-unknown = idioma desconocido: { $code } (hay auto, { $languages })
config-value-invalid = valor inválido para { $key }: { $reason }
config-key-unknown = clave desconocida: { $key }
config-out-of-range = { $key } tiene que estar entre { $min } y { $max } (llegó { $value })
config-out-of-range-minutes = { $key } tiene que estar entre { $min } y { $max } minutos (llegó { $value })
config-out-of-range-milliseconds = { $key } tiene que estar entre { $min } y { $max } milisegundos (llegó { $value })
config-night-coordinate-invalid = { $key } tiene que estar entre { $min } y { $max } grados (llegó { $value })
config-weather-city-invalid = weather.city tiene que tener hasta { $max } caracteres, en una línea
config-weather-coordinate-invalid = { $key } tiene que estar entre -{ $max } y { $max } (llegó { $value })
config-empty-paths = { $key } no puede tener rutas vacías
config-wallpaper-favorites-invalid = wallpaper.favorites admite hasta { $max } rutas, ninguna vacía ni de más de { $max_length } caracteres
config-wallpaper-monitors-invalid = wallpaper.monitors: cada monitor lleva un nombre (hasta { $max_length } caracteres) y la ruta de una imagen
config-default-sound-invalid = notifications.default_sound tiene que ser el nombre de un sonido del tema (letras, números, - _ .), llegó { $value }
config-muted-apps-invalid = notifications.muted_apps es una lista de hasta { $max } nombres de aplicación, ninguno vacío ni de más de { $max_length } caracteres
config-theme-name-invalid = theme.name tiene que ser un nombre de tema (minúsculas, números, - y _; hasta 32 caracteres), llegó { $value }
config-theme-font-invalid = theme.font tiene que ser el nombre de una familia de letra (hasta 64 caracteres, sin símbolos raros), llegó { $value }
config-theme-mono-font-invalid = theme.mono_font tiene que estar vacía o ser el nombre de una familia de letra (hasta 64 caracteres, sin símbolos raros), llegó { $value }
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
compositor-keyboard-unsupported = { $name } no deja cambiar la distribución del teclado desde foo
compositor-window-mode-unsupported = { $name } no deja cambiar el modo de la ventana desde foo
compositor-place-beside-unsupported = { $name } no deja acomodar una ventana al lado de otra desde foo
compositor-no-focused-window = no hay una ventana con foco
compositor-display-unsupported = { $name } no deja cambiar los monitores desde foo
compositor-power-outputs-unsupported = { $name } no deja apagar los monitores desde foo
compositor-screenshot-tool-missing = Falta { $program } para capturar la pantalla (paquetes grim, slurp y wl-clipboard)
compositor-screenshot-cancelled = Captura cancelada
compositor-screenshot-failed = { $program } no pudo capturar: { $reason }
compositor-screenshot-no-window = Este compositor no dice dónde está la ventana enfocada: capturá una región
compositor-display-setting-unknown = no conozco el ajuste «{ $setting }» (son: { $settings })
compositor-display-enabled-invalid = enabled es on u off, llegó «{ $value }»
compositor-display-scale-invalid = la escala es un número de 0.5 a 4 o un porcentaje (125%), llegó «{ $value }»
compositor-display-mode-invalid = el modo es ANCHOxALTO o ANCHOxALTO@HZ (1920x1080@60), llegó «{ $value }»
compositor-display-transform-invalid = la rotación es normal, 90, 180, 270, flipped, flipped-90, flipped-180 o flipped-270; llegó «{ $value }»
compositor-display-position-invalid = la posición son dos enteros, X e Y (1920 0); llegó «{ $value }»
compositor-display-output-unknown = no hay un monitor «{ $output }» (hay: { $outputs })
compositor-display-last-output = no se puede apagar { $output }: es el único monitor encendido
compositor-display-output-disabled = { $output } está apagado: primero encendelo (foo display set { $output } enabled on)
compositor-display-mode-unavailable = { $output } no tiene el modo { $mode } (tiene: { $modes })
compositor-display-command-failed = falló «{ $command }»: { $reason }

## foo-notify: el servidor de notificaciones

notify-dir-create-failed = no pude crear { $path }: { $reason }
notify-name-taken = otro programa ya es el servidor de notificaciones ({ $name }): cerralo para usar el de foo
notify-register-failed = no pude registrar el servidor de notificaciones: { $reason }
notify-urgency-unknown = urgencia desconocida: { $urgency } (las válidas son { $valid })
notify-not-found = no existe la notificación { $id }
notify-action-not-found = la notificación { $id } no tiene la acción "{ $key }"

## Atajos de foo (foo keys): la acción y las teclas en palabras

compositor-keys-launcher = Lanzador de aplicaciones
compositor-keys-launcher-beside = Abrir una aplicación al lado de la ventana
compositor-keys-launcher-packages = Buscar paquetes para instalar
compositor-keys-browser = Navegador
compositor-keys-emoji = Emojis
compositor-keys-clipboard = Portapapeles
compositor-keys-terminal = Terminal
compositor-keys-files = Gestor de archivos
compositor-keys-wallpaper = Fondos de pantalla
compositor-keys-settings = Configuración
compositor-keys-power-menu = Menú de energía
compositor-keys-lock = Bloquear la sesión
compositor-keys-agent-focus = Ir al agente que te necesita
compositor-keys-agent-claude = Abrir Claude Code
compositor-keys-agent-opencode = Abrir OpenCode
compositor-keys-bar-layout = Cambiar el estilo de la barra
compositor-keys-notification-center = Centro de notificaciones
compositor-keys-screenshot-region = Captura de una región
compositor-keys-screenshot-screen = Captura de la pantalla completa
compositor-keys-screenshot-window = Captura de una ventana
compositor-keys-screenshot-tool = Herramienta de capturas
compositor-keys-volume-up = Subir el volumen
compositor-keys-volume-down = Bajar el volumen
compositor-keys-volume-mute = Silenciar
compositor-keys-mic-mute = Silenciar el micrófono
compositor-keys-brightness-up = Subir el brillo
compositor-keys-brightness-down = Bajar el brillo
compositor-keys-media-play-pause = Reproducir o pausar
compositor-keys-media-play = Reproducir
compositor-keys-media-pause = Pausar
compositor-keys-media-stop = Detener
compositor-keys-media-next = Tema siguiente
compositor-keys-media-previous = Tema anterior
compositor-key-space = Espacio
compositor-key-enter = Enter
compositor-key-escape = Esc
compositor-key-print = Impr Pant
compositor-key-tab = Tab
compositor-key-delete = Supr
compositor-key-backspace = Retroceso
compositor-key-home = Inicio
compositor-key-end = Fin
compositor-key-page-up = Re Pág
compositor-key-page-down = Av Pág
compositor-key-volume-up = Tecla de volumen +
compositor-key-volume-down = Tecla de volumen −
compositor-key-mute = Tecla de silencio
compositor-key-mic-mute = Tecla de silenciar el micrófono
compositor-key-brightness-up = Tecla de brillo +
compositor-key-brightness-down = Tecla de brillo −
compositor-key-play = Tecla de reproducir
compositor-key-pause = Tecla de pausa
compositor-key-stop = Tecla de detener
compositor-key-next = Tecla de tema siguiente
compositor-key-previous = Tecla de tema anterior
