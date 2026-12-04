# Textos de cli (ver la tabla de la skill foo-i18n).
# Texts for cli (see the foo-i18n skill table).

## Ayuda (`foo help`). Cada comando: la primera línea es cómo se escribe; las demás, qué hace.
## El código alinea las columnas: no hace falta contar espacios.

cli-help-title = foo — shell Wayland para Niri y Hyprland
cli-help-usage-title = USO:
cli-help-usage = foo <comando> [--json]
cli-help-commands-title = COMANDOS:
cli-help-options-title = OPCIONES:
cli-help-variables-title = VARIABLES:
cli-help-exit-codes-title = CÓDIGOS DE SALIDA:
cli-help-exit-codes = 0 ok · 1 error · 2 uso incorrecto · 3 no hay compositor soportado
cli-help-option-json =
    -j, --json
    Salida JSON (también con FOO_JSON=1)
cli-help-variable-compositor =
    FOO_COMPOSITOR=niri|hyprland|umbriel
    Fuerza el compositor en vez de detectarlo
cli-help-status =
    status
    Compositor, monitor, workspace y ventana enfocados
cli-help-outputs =
    outputs
    Lista de monitores
cli-help-workspaces =
    workspaces
    Lista de workspaces
cli-help-windows =
    windows
    Lista de ventanas
cli-help-snapshot =
    snapshot
    Estado completo (siempre JSON)
cli-help-events =
    events
    Eventos normalizados, un JSON por línea (Ctrl+C para cortar)
cli-help-focus-workspace =
    focus workspace <ref>
    Enfoca un workspace: 3 | id:17 | name:web
cli-help-focus-window =
    focus window <id>
    Enfoca una ventana (el id sale de `foo windows`); cambia de workspace si hace falta
cli-help-keyboard =
    keyboard
    Distribuciones del teclado y cuál está activa
cli-help-keyboard-next =
    keyboard next
    Pasa a la distribución del teclado siguiente
cli-help-config =
    config
    Muestra la configuración de foo
cli-help-config-get =
    config get <clave>
    Valor de una clave (por ejemplo bar.style)
cli-help-config-set =
    config set <clave> <valor>
    Cambia una clave y guarda el archivo
cli-help-config-path =
    config path
    Ruta del archivo de configuración
cli-help-agent-set =
    agent set <estado> [--activity TIPO --target QUÉ] [--agent NOMBRE] [--session ID] [--parent ID]
    Cuenta en qué anda un agente (hello, idle, thinking, reading, building, running, browsing,
    delegating, waiting, done, error, bye); los foodies lo muestran (necesita food)
cli-help-agent-clear =
    agent clear [--agent NOMBRE] [--session ID]
    Borra una sesión, las de un agente o todas
cli-help-agent-status =
    agent status
    Estado de los agentes y sus sesiones (necesita food)
cli-help-agent-hook =
    agent hook claude
    Traduce un hook de Claude Code (JSON por stdin); siempre sale con 0
cli-help-agent-install-hooks =
    agent install-hooks [--dry-run] [--settings RUTA]
    Agrega los hooks de los foodies al settings.json de Claude Code (guarda una
    copia .foo-backup; --dry-run solo muestra qué haría; necesita `foo` en el PATH)
cli-help-notify-list =
    notify list
    Las notificaciones guardadas, las más nuevas primero (necesita food)
cli-help-notify-send =
    notify send <resumen> [cuerpo] [opciones]
    Manda una notificación y escribe su número (--replace la actualiza, por ejemplo
    para avanzar una barra de progreso). Opciones: --app NOMBRE, --icon ÍCONO,
    --urgency low|normal|critical, --timeout MS, --action CLAVE=TEXTO (se puede repetir),
    --transient, --resident, --progress 0-100, --replace ID, --sound NOMBRE, --action-icons
cli-help-notify-dismiss =
    notify dismiss <id>
    Descarta una notificación (si no existe, no es un error)
cli-help-notify-clear =
    notify clear
    Descarta todas
cli-help-notify-dnd =
    notify dnd [on|off|toggle]
    No molestar: las que no son críticas no se muestran (sin argumento, el estado)
cli-help-notify-action =
    notify action <id> <clave>
    Aprieta el botón <clave> de una notificación
cli-help-notify-hold =
    notify hold <id> | release <id>
    Detiene o retoma el vencimiento de una tarjeta (lo que hace el mouse encima)
cli-help-notify-apps =
    notify apps
    Las aplicaciones que notificaron (cuántas y cuándo) y las silenciadas (necesita food)
cli-help-notify-mute =
    notify mute|unmute <aplicación>
    Silencia una aplicación: lo suyo va al historial sin tarjeta ni sonido
cli-help-notify-center =
    notify center [open|close|toggle]
    Abre, cierra o alterna el centro de notificaciones de la barra (necesita food)
cli-help-osd =
    osd show volume|brightness|mic [0-150] | layout | caps [on|off]
    Muestra el cartel del OSD sin cambiar nada del sistema (para atajos y pruebas)
cli-help-system =
    system
    Audio, red, Bluetooth y batería (siempre JSON)
cli-help-battery =
    battery
    Carga, estado y tiempo restante de la batería
cli-help-apps =
    apps [texto] [--limit N]
    Aplicaciones instaladas; con texto, las que coinciden (mejores primero)
cli-help-launch =
    launch <aplicación>
    Lanza una aplicación por identificador o nombre
cli-help-launch-beside =
    launch <aplicación> --beside
    La lanza al lado de la ventana con foco, las dos con la mitad del ancho
cli-help-browser =
    browser
    Abre el navegador por defecto
cli-help-window-cycle =
    window cycle
    Pasa la ventana con foco a flotante, a pantalla completa y de vuelta al mosaico
cli-help-edit =
    edit copy|paste|cut
    Copia, pega o corta en la ventana con foco (en los terminales, con Ctrl+Shift)
cli-help-settings =
    settings [pestaña]
    Abre la ventana de ajustes (bar, theme, wallpaper, launcher, notifications,
    foodies, system, animations); también settings close|toggle (necesita food y la UI)
cli-help-launcher =
    launcher toggle|open|close [pestaña]
    Abre o cierra el lanzador, en una pestaña si se dice cuál (emoji, clipboard…; necesita food y la UI)
cli-help-launcher-beside =
    launcher toggle|open --beside
    Abre el lanzador para elegir una aplicación que se abre al lado de la ventana con foco
cli-help-launcher-search =
    launcher search <texto> [--limit N] [--tab apps|emoji|packages|clipboard|windows|files]
    Busca como el lanzador: aplicaciones y ventanas (o la pestaña dada); con el
    prefijo `:` emojis, `!` paquetes, `;` portapapeles y, con launcher.extras, `w ` ventanas,
    `f ` archivos, `>` comando (necesita food)
cli-help-emoji-search =
    emoji search <texto> [--limit N]
    Busca emojis por nombre o palabra clave (español e inglés)
cli-help-emoji-copy =
    emoji copy <emoji>
    Copia un emoji al portapapeles (con wl-copy)
cli-help-emoji-paste =
    emoji paste <emoji>
    Copia un emoji y lo escribe en la ventana enfocada (con wtype), pasados 200 ms
    para que el lanzador devuelva el foco (FOO_PASTE_DELAY_MS lo cambia). Si no se
    puede escribir, queda copiado
cli-help-package-search =
    package search <texto> [--limit N]
    Busca paquetes en los repositorios de la distribución (pacman, apt, dnf o zypper),
    en el AUR (Arch) y en Flatpak, lo que haya instalado
cli-help-package-install =
    package install [--aur|--flatpak] [--terminal] <nombre>
    Instala un paquete en segundo plano, sin preguntar: pide la contraseña con pkexec
    y avisa con notificaciones (el registro queda en el estado de foo; del AUR pide 2
    contraseñas en vez de 5 si foo está instalado en un lugar de root; Flatpak le pide
    la autorización a polkit). Sin bandera es del gestor de la distribución; --aur y
    --flatpak son de esas fuentes. Con --terminal se hace en un terminal, donde se ve
    todo (con --aur, también el PKGBUILD)
cli-help-package-info =
    package info [--flatpak] <nombre>
    Información de un paquete instalado, en un terminal
cli-help-package-remove =
    package remove [--flatpak] <nombre>
    Quita un paquete en segundo plano (pide la contraseña con pkexec)
cli-help-package-status =
    package status [--remove] <nombre>
    Cómo va la instalación (o la quitada) de un paquete: estado, avance y las últimas líneas
cli-help-clipboard-list =
    clipboard list [texto] [--limit N]
    El historial del portapapeles (cliphist), lo más nuevo primero
cli-help-clipboard-copy =
    clipboard copy <id>
    Vuelve a copiar una entrada del historial
cli-help-clipboard-delete =
    clipboard delete <id>
    Borra una entrada del historial
cli-help-open =
    open <ruta>
    Abre un archivo o carpeta con la aplicación que corresponda
cli-help-terminal =
    terminal [--tmux] [-- programa [argumentos]]
    Abre un terminal (el de launcher.terminal, $TERMINAL o el primero que haya); con --tmux,
    en una sesión nueva de tmux; con -- programa, corriendo ese programa (claude, opencode)
cli-help-files =
    files [carpeta]
    Abre el gestor de archivos en una carpeta (la personal por defecto)
cli-help-run =
    run [--terminal] <comando>
    Ejecuta un comando de shell, desacoplado; con --terminal, dentro de un terminal
cli-help-volume =
    volume
    Volumen y silencio de la salida de audio
cli-help-volume-set =
    volume set <0-150>
    Fija el volumen en porcentaje
cli-help-volume-step =
    volume up|down [N]
    Sube o baja el volumen (5 puntos por defecto)
cli-help-volume-mute = volume mute|unmute|toggle-mute
cli-help-brightness =
    brightness
    Brillo de la pantalla (si el equipo tiene una regulable)
cli-help-brightness-set =
    brightness set <1-100>
    Fija el brillo en porcentaje (nunca baja de 1 %: la pantalla no se apaga)
cli-help-brightness-step =
    brightness up|down [N]
    Sube o baja el brillo (5 puntos por defecto)
cli-help-brightness-displays =
    brightness displays
    Monitores externos con brillo regulable por DDC/CI (necesita ddcutil; lento)
cli-help-brightness-display =
    brightness set|up|down ... --display <n>
    Lo mismo, sobre un monitor externo (el número de `brightness displays`)
cli-help-rgb =
    rgb
    Los componentes con luces RGB: los que se controlan (OpenRGB, el kernel) y los que solo se detectan
cli-help-rgb-set =
    rgb set <id> [--mode <modo>] [--color RRGGBB[,…]] [--brightness 0-100]
    Cambia las luces de un componente (el id de `rgb`) y lo guarda para el próximo arranque
cli-help-rgb-apply =
    rgb apply | rgb forget
    Vuelve a aplicar lo guardado, o lo borra para que no se aplique más
cli-help-mic =
    mic
    Volumen y silencio del micrófono (la entrada predeterminada)
cli-help-mic-set =
    mic set <0-150>
    Fija el volumen del micrófono en porcentaje
cli-help-mic-step =
    mic up|down [N]
    Sube o baja el volumen del micrófono (5 puntos por defecto)
cli-help-mic-mute = mic mute|unmute|toggle-mute
cli-help-audio =
    audio
    Salidas, entradas y el volumen de cada aplicación que suena
cli-help-audio-default =
    audio default <id|nombre>
    Usa esa salida o entrada (las aplicaciones se mudan solas)
cli-help-audio-app-volume =
    audio app <id> volume <0-150>
    Volumen de una aplicación
cli-help-audio-app-mute = audio app <id> mute|unmute|toggle-mute
cli-help-skills =
    skills [list]
    Las skills de foo y dónde las lee cada agente (claude-code, opencode, codex, gemini-cli)
cli-help-skills-sync =
    skills sync [--agent a,b]
    Enlaza las skills de foo en esos agentes (sin --agent, en los que ya se usan)
cli-help-power =
    power
    Abre el menú de energía: bloquear, suspender, hibernar, cerrar sesión, reiniciar y apagar (necesita food y la UI)
cli-help-power-menu = power menu [open|close|toggle]
cli-help-power-now =
    power lock|suspend|hibernate|logout|reboot|off
    Lo hace ya, sin preguntar (con systemctl; bloquear y cerrar sesión con loginctl)
cli-help-power-info =
    power info
    Usuario, equipo, tiempo encendido y si se puede hibernar (lo que muestra el menú)
cli-help-welcome =
    welcome [open|close|toggle]
    La bienvenida animada (la UI la muestra sola la primera vez; necesita food y la UI)
cli-help-welcome-check =
    welcome check|reset
    check: dice `first-run` la primera vez y `seen` después; reset: la vuelve a mostrar
cli-help-theme =
    theme
    Tema de colores en uso (y qué colores se pisaron)
cli-help-theme-list =
    theme list
    Los temas disponibles (los de foo y los de ~/.config/foo/themes)
cli-help-theme-set =
    theme set <nombre>
    Elige un tema
cli-help-theme-color =
    theme color <color> <#rrggbb|reset>
    Pisa un color suelto (base, surface, accent, text, dim, danger)
cli-help-theme-auto =
    theme auto [on|off]
    Saca los colores del fondo de pantalla (con matugen) en vez de un tema
cli-help-theme-mode =
    theme mode dark|light|auto
    Claro u oscuro para los colores que salen del fondo
cli-help-theme-font =
    theme font [<familia>|reset]
    La tipografía de la UI (Roboto Flex por defecto)
cli-help-theme-mono-font =
    theme mono-font [list|<familia>|reset]
    La tipografía monoespaciada de las terminales y el código (kitty, neovim); list muestra las instaladas
cli-help-theme-reset =
    theme reset
    Vuelve al tema de foo sin colores pisados
cli-help-theme-radius =
    theme radius [<px>]
    El redondeo de las esquinas de las ventanas (0 a 32; lo aplica niri)
cli-help-theme-export =
    theme export
    Escribe ahora los colores para niri (borde de la ventana activa), Zen Browser, GTK, Qt, kitty y foot
cli-help-theme-color-scheme =
    theme color-scheme
    Pone el esquema claro u oscuro de GNOME (gsettings) según el tema
cli-help-bar =
    bar [layout]
    Qué módulos van en la barra (inicio, centro, fin) y cuáles están ocultos
cli-help-bar-modules =
    bar modules
    Todos los módulos de la barra y dónde está cada uno
cli-help-bar-move =
    bar move <módulo> <start|left|top|center|end|right|bottom|hidden> [posición]
    Mueve un módulo a una parte de la barra (inicio/arriba/izquierda, centro, fin/derecha/abajo; posición desde 1; hidden lo oculta)
cli-help-bar-reset =
    bar reset
    Vuelve al orden por defecto
cli-help-calendar =
    calendar [AAAA-MM|MM]
    El calendario del mes (hoy entre corchetes); semana según calendar.week_start
cli-help-calendar-events =
    calendar events [--from FECHA] [--to FECHA]
    Los eventos (propios y de los .ics); por defecto, los próximos 30 días
cli-help-calendar-add =
    calendar add <título> [--date FECHA] [--time HH:MM] [--repeat daily|weekly|monthly|yearly]
    Agrega un evento propio y escribe su número (FECHA: AAAA-MM-DD, hoy o mañana)
cli-help-calendar-edit =
    calendar edit <id> [--title T] [--date F] [--time HH:MM|--allday] [--end HH:MM] [--place L] [--notes N] [--repeat R]
    Cambia un evento propio (un valor vacío borra el campo)
cli-help-calendar-remove =
    calendar remove <id>
    Quita un evento propio
cli-help-stats =
    stats
    Uso de CPU (total, por núcleo y carga), de memoria y swap y del disco, y el tiempo encendido (mide medio segundo)
cli-help-wallpaper =
    wallpaper
    Estado del fondo de pantalla que dibuja foo
cli-help-wallpaper-set =
    wallpaper set <imagen o carpeta>
    Pone ese fondo (y lo activa)
cli-help-wallpaper-step =
    wallpaper next|previous|random
    Cambia a otra imagen de la carpeta
cli-help-wallpaper-monitor =
    wallpaper set <archivo o carpeta> | next | previous | random [--monitor NOMBRE]
    Un fondo propio para un monitor (sin --monitor, el de todos); unset lo quita
cli-help-wallpaper-auto =
    wallpaper auto <minutos|off> [--order sequential|random]
    Cambia el fondo solo cada tanto (lo hace food)
cli-help-wallpaper-toggle =
    wallpaper on|off
    Activa o apaga el fondo de foo
cli-help-wallpaper-list =
    wallpaper list
    Las imágenes de la carpeta de fondos, con la actual marcada
cli-help-wallpaper-picker =
    wallpaper picker [open|close|toggle]
    El visor de fondos (miniaturas, búsqueda, teclado; necesita food y la UI)
cli-help-media =
    media [players]
    Qué suena en los reproductores de música y video (MPRIS)
cli-help-media-control =
    media play|pause|play-pause|stop|next|previous [--player NOMBRE]
    Controla el reproductor activo (el que suena) o el nombrado
cli-help-media-seek =
    media seek <segundos> [--player NOMBRE]
    Adelanta (o, con signo menos, atrasa) la pista
cli-help-media-position =
    media position <segundos> [--player NOMBRE]
    Salta a ese punto de la pista
cli-help-media-modes =
    media shuffle on|off|toggle | repeat none|track|playlist|cycle [--player NOMBRE]
    Aleatorio y repetición
cli-help-media-volume =
    media volume <0-100|+N|-N> [--player NOMBRE]
    Volumen del reproductor (no el del sistema)
cli-help-media-raise =
    media raise [--player NOMBRE]
    Trae la ventana del reproductor al frente
cli-help-network =
    network
    Conexión en uso
cli-help-network-wifi-toggle =
    network wifi on|off
    Enciende o apaga la radio Wi-Fi
cli-help-network-wifi-list =
    network wifi list
    Redes Wi-Fi a la vista (las ya conocidas por el sistema)
cli-help-network-wifi-scan =
    network wifi scan
    Igual, pero pide un escaneo nuevo (tarda unos segundos)
cli-help-network-wifi-connect =
    network wifi connect <red> [--password-stdin]
    Conecta a una red; la contraseña se lee de la entrada estándar
cli-help-network-wifi-disconnect =
    network wifi disconnect
    Desconecta del Wi-Fi sin apagar la radio
cli-help-network-airplane =
    network airplane [on|off|toggle]
    Modo avión: apaga el Wi-Fi, el módem y el Bluetooth; al salir quedan como estaban
cli-help-network-saved =
    network saved
    Redes guardadas (Wi-Fi, cable, VPN...), las activas primero
cli-help-network-forget =
    network forget <nombre|uuid>
    Olvida una red guardada (borra su perfil)
cli-help-bluetooth =
    bluetooth
    Estado del Bluetooth y dispositivos conectados
cli-help-bluetooth-toggle =
    bluetooth on|off
    Enciende o apaga el adaptador (al apagarlo se cortan las conexiones)
cli-help-bluetooth-devices =
    bluetooth devices
    Dispositivos emparejados
cli-help-bluetooth-connect = bluetooth connect|disconnect <nombre|dirección>
cli-help-bluetooth-scan =
    bluetooth scan [--seconds N]
    Busca dispositivos cercanos (10 s por defecto) y los lista
cli-help-bluetooth-pair =
    bluetooth pair <nombre|dirección> [--pin <código>]
    Empareja un dispositivo visto en una búsqueda reciente
cli-help-bluetooth-forget =
    bluetooth forget <nombre|dirección>
    Olvida un dispositivo emparejado
cli-help-bluetooth-discoverable =
    bluetooth discoverable [on|off|toggle]
    Visible para otros dispositivos (BlueZ lo apaga solo a los 3 minutos)
cli-help-version =
    version
    Versión de foo
cli-help-help =
    help
    Esta ayuda

## Errores y avisos generales

cli-try-help = probá con `foo help`
cli-unknown-command = comando desconocido: { $command }
cli-unknown-option = opción desconocida: { $option }
cli-option-missing-value = { $option } necesita un valor
cli-limit-invalid = --limit necesita un número mayor que 0
cli-food-not-running = food no está corriendo (no hay nada en { $path })
cli-food-unreachable = no pude hablar con food: { $error }
cli-food-no-reply = food no respondió: { $error }
cli-food-bad-reply = respuesta inválida de food: { $error }
cli-file-remove-failed = no pude borrar { $path }: { $error }
cli-dir-create-failed = no pude crear { $path }: { $error }
cli-file-write-failed = no pude escribir { $path }: { $error }
cli-auto-colors-failed = los colores automáticos no se pudieron generar: { $error }

## Compositor: status, workspaces, focus

cli-focus-missing-workspace = falta el workspace: foo focus workspace <ref>
cli-focus-window-id-invalid = el id de la ventana tiene que ser un número (llegó { $value })
cli-focus-missing-window = falta la ventana: foo focus window <id>
cli-workspaces-windows = { $count ->
    [one] 1 ventana
   *[other] { $count } ventanas
}
cli-status-compositor = compositor
cli-status-output = monitor
cli-status-workspace = workspace
cli-status-window = ventana
cli-status-workspace-value = { $count ->
    [one] { $name } (1 ventana)
   *[other] { $name } ({ $count } ventanas)
}

## Configuración

cli-config-unknown-key = clave desconocida: { $key }
cli-config-usage = uso: foo config [get <clave> | set <clave> <valor> | path]

## Aplicaciones, lanzador, emojis y paquetes

cli-launch-usage = uso: foo launch <aplicación>
cli-window-usage = uso: foo window cycle
cli-browser-usage = uso: foo browser
cli-browser-none = no hay un navegador por defecto: elegí uno con xdg-settings set default-web-browser <aplicación>.desktop
cli-edit-usage = uso: foo edit copy|paste|cut
cli-settings-usage = uso: foo settings [open|close|toggle] [pestaña]
cli-settings-unknown-tab = no hay una pestaña «{ $tab }» en los ajustes (las hay: { $tabs })
cli-launcher-tab-invalid = la pestaña tiene que ser apps, emoji, packages, clipboard, windows o files
cli-launcher-usage = uso: foo launcher toggle|open|close [pestaña] | search <texto>
cli-emoji-usage = uso: foo emoji search <texto> | copy <emoji> | paste <emoji>
cli-package-installed = [instalado]
cli-package-install-usage = uso: foo package install [--aur|--flatpak] [--terminal] <nombre>
cli-package-info-usage = uso: foo package info [--flatpak] <nombre>
cli-package-usage = uso: foo package search <texto> | install [--aur|--flatpak] [--terminal] <nombre> | info [--flatpak] <nombre> | remove [--flatpak] <nombre> | status [--remove] <nombre>
cli-package-remove-usage = uso: foo package remove [--flatpak] <nombre>
cli-package-status-usage = uso: foo package status [--remove] <nombre>
cli-package-job-failed = no pude preparar el registro del trabajo: { $error }
cli-clipboard-usage = uso: foo clipboard list [texto] [--limit N] | copy <id> | delete <id>
cli-package-invalid-name = { $name } no es un nombre de paquete válido
cli-package-broker-unreachable = no pude hablar con el ayudante: { $error }
cli-package-broker-needs-pkexec = el ayudante solo se usa a través de pkexec
cli-package-broker-socket-relative = el socket tiene que ser una ruta absoluta
cli-package-broker-failed = el ayudante falló: { $error }
cli-pkexec-failed = no pude correr pkexec: { $error }
cli-open-usage = uso: foo open <ruta>
cli-terminal-usage = uso: foo terminal [--tmux] [-- programa [argumentos]]

## Sistema: batería, volumen, brillo, red y Bluetooth

cli-battery-none = sin batería
cli-battery-usage = uso: foo battery
cli-battery-status = { $percent }% { $state ->
    [charging] cargando
    [discharging] descargando
    [full] llena
    [idle] enchufada, sin cargar
   *[unknown] estado desconocido
}
cli-battery-status-to-full = { $percent }% cargando, faltan { $time } para cargarse
cli-battery-status-left = { $percent }% { $state ->
    [charging] cargando
    [discharging] descargando
    [full] llena
    [idle] enchufada, sin cargar
   *[unknown] estado desconocido
}, quedan { $time }
cli-duration-hours-minutes = { $hours } h { $minutes } min
cli-duration-minutes = { $minutes } min
cli-duration-days-hours = { $days } d { $hours } h
cli-volume-invalid = el volumen tiene que ser un número de 0 a 150 (llegó { $value })
cli-volume-unavailable = audio no disponible
cli-volume-status = { $volume }% { $device }
cli-volume-status-muted = { $volume }% (silenciado) { $device }
cli-volume-usage = uso: foo volume [set <0-150> | up|down [N] | mute | unmute | toggle-mute]
cli-mic-unavailable = micrófono no disponible
cli-mic-status = micrófono { $volume }%
cli-mic-status-muted = micrófono { $volume }% (silenciado)
cli-mic-usage = uso: foo mic [set <0-150> | up|down [N] | mute | unmute | toggle-mute]
cli-keyboard-none = el compositor no informa las distribuciones del teclado
cli-keyboard-usage = uso: foo keyboard [next]
cli-step-invalid = el paso tiene que ser un número de 1 a 100 (llegó { $value })
cli-brightness-invalid = el brillo tiene que ser un número de 1 a 100 (llegó { $value })
cli-brightness-no-displays = sin monitores externos con brillo regulable
cli-brightness-display-invalid = --display necesita el número de un monitor (de `foo brightness displays`), llegó { $value }
cli-brightness-display-usage = uso: foo brightness set <1-100> | up|down [N]  --display <monitor>
cli-brightness-unavailable = brillo no disponible
cli-brightness-usage = uso: foo brightness [set <1-100> | up|down [N] | displays] [--display <n>]
cli-wifi-password-unreadable = no pude leer la contraseña
cli-wifi-open = abierta
cli-wifi-saved = (guardada)
cli-network-usage = uso: foo network [wifi on|off|list|scan|connect <red>|disconnect | airplane [on|off|toggle] | saved | forget <red>]
cli-network-unavailable = red no disponible
cli-network-active = { $kind } { $name } ({ $device }) conectividad: { $connectivity }
cli-network-active-signal = { $kind } { $name } ({ $device }) conectividad: { $connectivity }, señal { $signal }%
cli-network-disconnected = { $wifi ->
    [on] sin conexión (wifi encendido)
   *[off] sin conexión (wifi apagado)
}
cli-bluetooth-seconds-invalid = --seconds tiene que ser un número de 1 a 60
cli-bluetooth-scan-usage = uso: foo bluetooth scan [--seconds N]
cli-bluetooth-scan-none = no encontré dispositivos nuevos (¿está en modo de emparejamiento?)
cli-bluetooth-pair-usage = uso: foo bluetooth pair <dispositivo> [--pin <código>]
cli-bluetooth-usage = uso: foo bluetooth [on | off | devices | scan | pair | forget | connect <dispositivo> | disconnect <dispositivo> | discoverable [on|off|toggle]]
cli-bluetooth-unavailable = bluetooth no disponible
cli-bluetooth-off = bluetooth apagado
cli-bluetooth-no-devices = bluetooth encendido, sin dispositivos conectados

## Agentes (`foo agent`)

cli-agent-usage = uso: foo agent set <estado> [--agent NOMBRE] [--session ID] [--activity TIPO --target QUÉ] [--parent ID] [--project NOMBRE] | clear [--agent NOMBRE] [--session ID] | status | focus [--agent NOMBRE] [--session ID] | hook claude | install-hooks [--settings RUTA] [--dry-run]
cli-agent-activity-needs-target = `--activity` y `--target` van juntos (por ejemplo `--activity editing --target main.rs`)
cli-agent-hook-unknown = hook desconocido: { $hook } (el único es `claude`)
cli-agent-focus-not-found = no encontré la ventana del agente: no hay ninguno corriendo, o su terminal no está entre las ventanas (por ejemplo, si corre adentro de tmux)
cli-agent-not-on-path = aviso: `foo` no está en el PATH, así que los hooks no van a poder avisarles a los foodies. Ponelo en un directorio del PATH (por ejemplo `ln -s "$(command -v foo || echo RUTA/AL/foo)" ~/.local/bin/foo`).
cli-agent-hooks-already-installed = Los hooks de los foodies ya estaban instalados en { $path }.
cli-agent-hooks-dry-run = Se agregarían hooks a { $events } en { $path } (no se escribió nada).
cli-agent-hooks-installed = Hooks de los foodies instalados en { $path }: { $events }.
cli-agent-hooks-backup = Copia del archivo original: { $path }

## Barra (`foo bar`)

cli-bar-usage = uso: foo bar [layout | modules | move <módulo> <start|left|top|center|end|right|bottom|hidden> [posición] | reset]
cli-bar-position-invalid = la posición es un número desde 1 (llegó { $value })
cli-bar-section-start = inicio
cli-bar-section-center = centro
cli-bar-section-end = fin
cli-bar-section-hidden = ocultos
cli-bar-section-invalid = «{ $section }» no es una parte de la barra (start, left, top, center, end, right, bottom o hidden)

## Calendario y estadísticas (`foo calendar`, `foo stats`)

cli-calendar-usage = uso: foo calendar [AAAA-MM | MM] | foo calendar events [--from FECHA] [--to FECHA] | foo calendar add <título> [--date FECHA] [--time HH:MM] [--end HH:MM] [--place LUGAR] [--notes TEXTO] [--repeat daily|weekly|monthly|yearly] | foo calendar edit <id> [--title T] [--date FECHA] [--time HH:MM|--allday] [--end HH:MM] [--place L] [--notes N] [--repeat R] | foo calendar remove <id> | foo stats [--processes]   (FECHA: AAAA-MM-DD, hoy o mañana)
cli-calendar-month-invalid = el mes tiene que ser AAAA-MM o MM (llegó { $value }); { $usage }
cli-calendar-title = { $month ->
    [1] enero
    [2] febrero
    [3] marzo
    [4] abril
    [5] mayo
    [6] junio
    [7] julio
    [8] agosto
    [9] septiembre
    [10] octubre
    [11] noviembre
   *[12] diciembre
} { $year }
# $day: 1 es lunes y 7 domingo. Dos letras, para que la grilla quede alineada.
cli-calendar-weekday = { $day ->
    [1] lu
    [2] ma
    [3] mi
    [4] ju
    [5] vi
    [6] sá
   *[7] do
}
cli-calendar-date-invalid = la fecha es AAAA-MM-DD, hoy o mañana (llegó { $value })
cli-calendar-repeat-invalid = --repeat es daily, weekly, monthly o yearly (llegó { $value })
cli-calendar-repeat-invalid-edit = --repeat es none, daily, weekly, monthly o yearly (llegó { $value })
cli-calendar-ics-read-only = ese evento viene de un archivo .ics y acá no se toca
cli-calendar-ics-read-only-remove = ese evento viene de un archivo .ics y acá no se toca: borralo en el programa que lo creó
cli-calendar-event-not-found = no hay un evento propio con el número { $id } (mirá `foo calendar events`)
cli-calendar-range-invalid = el rango tiene que ser de 1 a 400 días
cli-calendar-no-events = sin eventos del { $from } al { $to }
cli-calendar-repeat-daily = [todos los días]
cli-calendar-repeat-weekly = [cada semana]
cli-calendar-repeat-monthly = [cada mes]
cli-calendar-repeat-yearly = [cada año]
cli-calendar-all-day = todo el día
cli-stats-proc-unreadable = no pude leer /proc (¿otra plataforma?)
cli-stats-label-cpu = cpu
cli-stats-label-cores = núcleos
cli-stats-label-memory = memoria
cli-stats-label-swap = swap
cli-stats-label-temperature = temperatura
cli-stats-label-disk = disco
cli-stats-label-uptime = encendido
cli-stats-cpu = { $percent }%  (carga { $load1 } { $load5 } { $load15 })
cli-stats-memory = { $used } de { $total } GiB  ({ $percent }%)
cli-stats-disk = { $used } de { $total } GiB  ({ $percent }%)  { $path }
cli-stats-temperature-cpu = { $celsius } °C (procesador)
cli-stats-temperature-gpu = { $celsius } °C (placa de video)
cli-stats-top-cpu = más CPU:
cli-stats-top-memory = más memoria:

## Música y video (`foo media`)

cli-media-usage = uso: foo media [players] | play | pause | play-pause | stop | next | previous | seek <segundos> | position <segundos> | shuffle on|off|toggle | repeat none|track|playlist|cycle | volume <0-100|+N|-N> | raise (todos aceptan --player NOMBRE)
cli-media-player-missing = --player necesita el nombre de un reproductor
cli-media-position-negative = la posición no puede ser negativa
cli-media-volume-invalid = el volumen tiene que ser un número de 0 a 100 (o +N, -N), llegó { $value }
cli-media-volume-negative = el volumen no puede ser negativo
cli-media-seconds-invalid = los segundos tienen que ser un número (por ejemplo 10 o -5), llegó { $value }
cli-media-no-answer = los reproductores no contestan
cli-media-untitled = (sin título)
cli-media-no-players = sin reproductores
cli-media-state = { $state ->
    [playing] reproduciendo
    [paused] en pausa
   *[stopped] detenido
}
cli-media-status = { $state ->
    [playing] reproduciendo
    [paused] en pausa
   *[stopped] detenido
}: { $title }  ({ $player })
cli-media-also = también: { $player } ({ $state ->
    [playing] reproduciendo
    [paused] en pausa
   *[stopped] detenido
})
cli-media-shuffle = { $on ->
    [yes] aleatorio sí
   *[no] aleatorio no
}
cli-media-repeat = { $mode ->
    [track] repetir la pista
    [playlist] repetir la lista
   *[none] repetir no
}
cli-media-volume = volumen { $percent }%

## Notificaciones (`foo notify`)

cli-notify-usage = uso: foo notify list | send <resumen> [cuerpo] [--app NOMBRE] [--icon ÍCONO] [--urgency low|normal|critical] [--timeout MS] [--action CLAVE=TEXTO]... [--transient] [--resident] [--progress 0-100] [--replace ID] [--sound NOMBRE] [--action-icons] | dismiss <id> | clear | dnd [on|off|toggle] | action <id> <clave> | hold <id> | release <id> | apps | mute <aplicación> | unmute <aplicación> | center [open|close|toggle]
cli-osd-usage = uso: foo osd show volume|brightness|mic [0-150] | show layout | show caps [on|off]
cli-notify-id-invalid = { $value } no es un identificador de notificación (un número)
cli-notify-inactive = (las notificaciones de foo no están activas: { $reason })
cli-notify-dnd-on = (no molestar activado)
cli-notify-urgency-critical = [crítica]
cli-notify-urgency-low = [baja]
cli-notify-on-screen = (en pantalla)
cli-notify-empty = (sin notificaciones)
cli-notify-timeout-invalid = --timeout necesita milisegundos, llegó { $value }
cli-notify-action-invalid = --action necesita CLAVE=TEXTO, llegó { $value }
cli-notify-progress-invalid = --progress necesita un número de 0 a 100, llegó { $value }
cli-notify-missing-summary = falta el resumen: foo notify send <resumen> [cuerpo]
cli-notify-too-many-words = sobran palabras: el cuerpo va entre comillas
cli-notify-dnd-invalid = { $value } no es on, off ni toggle
cli-network-airplane-usage = uso: foo network airplane [on|off|toggle]
cli-network-forget-usage = uso: foo network forget <nombre|uuid>
cli-bluetooth-discoverable-usage = uso: foo bluetooth discoverable [on|off|toggle]
cli-audio-usage = uso: foo audio [default <id|nombre> | app <id> volume <0-150> | app <id> mute|unmute|toggle-mute]
cli-audio-app-id-invalid = { $value } no es el id de una aplicación (un número, ver foo audio)
cli-audio-unavailable = el mezclador no está disponible (falta pactl)
cli-audio-outputs = Salidas:
cli-audio-inputs = Entradas:
cli-audio-apps = Aplicaciones:
cli-notify-app-muted = (silenciada)

## Energía (`foo power`)

cli-power-usage = uso: foo power [menu [open|close|toggle]] | info | lock | suspend | hibernate | logout | reboot | off
cli-power-info = { $user }@{ $host } · encendido hace { $uptime }
cli-power-no-hibernate = Este equipo no puede hibernar (hace falta un swap con lugar y que el sistema lo permita).
cli-power-uptime-minutes = { $minutes } min
cli-power-uptime-hours = { $hours } h { $minutes } min
cli-power-uptime-days = { $days } d { $hours } h
cli-power-no-session = no sé qué sesión cerrar (falta $XDG_SESSION_ID)
cli-power-run-failed = no pude correr `{ $program }`: { $error }
cli-power-command-failed = `{ $command }` salió con error ({ $code }): puede que no tengas permiso para esto
cli-power-command-killed = `{ $command }` terminó por una señal: puede que no tengas permiso para esto

## Dock, capturas y bloqueo (`foo dock`, `foo screenshot`, `foo lock`)

cli-dock-usage = uso: foo dock [list] | dock pin <aplicación> | dock unpin <aplicación>
cli-dock-pinned = { $app } quedó fijada en el dock
cli-dock-unpinned = { $app } ya no está fijada en el dock
cli-screenshot-usage = uso: foo screenshot [toggle|open|close|folder] | screenshot region|window|screen [--delay <segundos>] [--copy-only] [--dir <carpeta>]
cli-screenshot-delay-invalid = --delay tiene que ser un número de segundos entre 0 y { $max }
# La carpeta dentro de Imágenes donde se guardan las capturas.
cli-screenshot-folder = Capturas
cli-screenshot-saved = Captura copiada y guardada en { $path }
cli-screenshot-copied = Captura copiada al portapapeles
cli-lock-usage = uso: foo lock | lock status
cli-lock-status-locked = La pantalla está bloqueada
cli-lock-status-unlocked = La pantalla no está bloqueada

## Skills (`foo skills`)

cli-skills-usage = uso: foo skills [list] | sync [--agent claude-code,opencode,codex,gemini-cli]
cli-skills-source = carpeta de skills: { $path }
cli-skills-none = (todavía no hay skills)
cli-skills-agent-unused = (no se usa todavía)
cli-skills-linked = enlazada { $name }
cli-skills-skipped = se dejó { $name }: ya existe algo con ese nombre
cli-skills-pruned = borrada { $name } (ya no está en foo)
cli-skills-no-changes = sin cambios (no hay skills en { $path } o ningún agente que las lea)
cli-skills-some-failed = no se pudieron enlazar todas las skills

## Temas (`foo theme`)

cli-theme-usage = uso: foo theme [list | set <nombre> | color <color> <#rrggbb|reset> | auto [on|off] | mode dark|light|auto | font [<familia>|reset] | mono-font [list|<familia>|reset] | style [list|material|glass|pixel] | radius [<px>] | export | color-scheme | reset]
cli-theme-color-invalid = «{ $key }» no es un color (los hay: { $keys })
cli-theme-export-unchanged = sin cambios: los archivos ya tenían estos colores
cli-theme-export-written = escrito { $file }
cli-theme-export-write-failed = no pude escribir { $error }
cli-theme-export-some-failed = no se pudieron escribir todos los archivos
cli-theme-export-reloaded = recargué { $app }
cli-theme-color-scheme-set = esquema de GNOME: { $scheme }
cli-theme-color-scheme-failed = no pude cambiar el esquema de GNOME con gsettings: { $error }
cli-theme-from-wallpaper = { $name } (colores de { $image })
cli-theme-font = tipografía { $font }
cli-theme-mono-font = tipografía monoespaciada { $font }
cli-theme-mono-font-unset = sin elegir: cada app usa la suya
cli-theme-overridden = (pisado)
cli-theme-fallback = se usa el tema de foo porque: { $error }
cli-theme-custom = (propio)
cli-theme-style = estilo { $style }
cli-theme-style-material = Material 3, el del diseño
cli-theme-style-glass = vidrio: paneles translúcidos con lo de atrás desenfocado
cli-theme-style-pixel = pixel art: esquinas rectas, bordes duros y letra de píxeles
cli-theme-style-invalid = «{ $value }» no es un estilo (los hay: { $styles })

## Fondo de pantalla (`foo wallpaper`)

cli-wallpaper-usage = uso: foo wallpaper [set <archivo o carpeta> | next | previous | random | unset] [--monitor NOMBRE] | on | off | auto <minutos|off> [--order sequential|random] | list [--colors] | favorite <imagen> | unfavorite <imagen> | favorites | picker [open|close|toggle]
cli-wallpaper-monitor-invalid = --monitor necesita el nombre de un monitor (por ejemplo DP-4)
cli-wallpaper-open-failed = no pude abrir { $path }: { $error }
cli-wallpaper-folder-empty = { $path } no tiene imágenes ni videos ({ $formats })
cli-wallpaper-not-usable = { $path } no es un fondo que pueda usar (formatos: { $formats })
cli-wallpaper-no-favorites = sin favoritos (marcá uno con `foo wallpaper favorite <imagen>` o con Ctrl+F en el visor)
cli-wallpaper-unset-needs-monitor = unset necesita --monitor NOMBRE
cli-wallpaper-monitor-has-none = el monitor «{ $monitor }» no tiene un fondo propio
cli-wallpaper-no-folder = no hay una carpeta de fondos (probá `foo wallpaper set <carpeta>`)
cli-wallpaper-no-images = { $path } no tiene imágenes
cli-wallpaper-minutes-invalid = los minutos son un número de 1 a 1440 (o off), llegó { $value }
cli-wallpaper-order-invalid = --order es sequential o random, llegó { $value }
cli-wallpaper-list-empty = sin imágenes ni videos (carpeta: { $path })
cli-wallpaper-list-empty-no-folder = sin imágenes ni videos (no hay una carpeta de fondos)
cli-wallpaper-kind-animated = [animado]
cli-wallpaper-kind-video = [video]
cli-wallpaper-enabled = activado
cli-wallpaper-disabled = apagado (foo no dibuja el fondo)
cli-wallpaper-none = (ninguna)
cli-wallpaper-label-image = imagen
cli-wallpaper-label-folder = carpeta
cli-wallpaper-label-fit = ajuste
cli-wallpaper-label-changes = cambia
cli-wallpaper-label-colors = colores
cli-wallpaper-interval = { $order ->
    [random] cada { $minutes } min, al azar
   *[sequential] cada { $minutes } min, en orden
}
cli-wallpaper-interval-manual = solo cuando se pide
cli-wallpaper-colors-auto = salen del fondo
cli-wallpaper-colors-theme = del tema

## Bienvenida (`foo welcome`)

cli-welcome-usage = uso: foo welcome [open|close|toggle] | check | reset
cli-welcome-reset-done = la bienvenida volverá a mostrarse en el próximo inicio de la shell

## Pantalla y luz nocturna (`foo display`, `foo night`)

cli-help-display =
    display
    Monitores (modos, escala, rotación, posición) y luz nocturna
cli-help-display-set =
    display set <monitor> <ajuste> <valor>
    Cambia enabled on|off, scale 1.25|125%, mode 1920x1080@60, transform normal|90|180|270|flipped…, position X Y
cli-help-display-revert =
    display revert
    Vuelve los monitores a como estaban antes del último set
cli-help-display-keep =
    display keep
    Confirma el último cambio (descarta lo guardado para revert)
cli-help-display-power =
    display off|on
    Apaga o prende todos los monitores (lo usa la inactividad)
cli-help-dock =
    dock [pin|unpin <aplicación>]
    Los íconos del dock (fijadas y abiertas), o fija y saca una aplicación
cli-help-screenshot =
    screenshot [toggle|open|close]
    Abre o cierra la barra de capturas
cli-help-screenshot-take =
    screenshot region|window|screen [--delay <s>] [--copy-only] [--dir <carpeta>]
    Captura, la copia al portapapeles y la guarda en Imágenes/Capturas
cli-help-lock =
    lock [status]
    Bloquea la pantalla ya (o dice si está bloqueada)
cli-help-night =
    night
    Estado de la luz nocturna
cli-help-night-switch =
    night on|off|toggle
    Enciende o apaga la luz nocturna
cli-help-night-temp =
    night temp <K>
    Temperatura de noche, de 2500 a 6500 K
cli-help-night-auto =
    night auto on|off
    Automática: del atardecer al amanecer
cli-display-usage = uso: foo display | display set <monitor> enabled|scale|mode|transform|position <valor> | display revert | display keep | display off|on
cli-display-none = no hay monitores
cli-display-off = apagado
cli-display-primary = (principal)
cli-display-line = { $mode } a { $refresh } Hz, { $scale } %, rotación { $transform }, en { $x },{ $y }
cli-display-changed = { $output }: { $setting } { $from } → { $to } (foo display revert lo vuelve atrás)
cli-display-nothing-to-revert = no hay un cambio de monitores para volver atrás
cli-display-reverted = { $count ->
    [0] los monitores ya estaban como antes
    [one] listo: se volvió atrás 1 ajuste
   *[other] listo: se volvieron atrás { $count } ajustes
}
cli-night-usage = uso: foo night [on|off|toggle] | night temp <K> | night auto on|off
cli-night-temperature-invalid = la temperatura es un número de { $min } a { $max } K, llegó «{ $value }»
cli-night-on = luz nocturna: encendida, { $temperature } K
cli-night-off = luz nocturna: apagada ({ $temperature } K al encenderla)
cli-night-auto-location = automática: del atardecer al amanecer en { $latitude }, { $longitude } (ubicación de { $source ->
    [weather] el clima
   *[night] la luz nocturna
})
cli-night-auto-fixed = automática: sin ubicación, de 19:00 a 7:00 (poné night.latitude y night.longitude)
cli-night-tool = la aplica { $tool }
cli-night-no-tool = no hay wlsunset, gammastep ni hyprsunset instalado: no se puede aplicar

## Lo que muestra Ajustes: clima, este equipo, perfil de energía, atajos, terminales e inicio de sesión

cli-help-system-info =
    system info
    Este equipo: procesador, placas de video, memoria, placa madre, sistema y kernel
cli-help-weather =
    weather
    El clima de la ciudad configurada, de Open-Meteo (apagado por defecto)
cli-help-weather-search =
    weather search <texto>
    Busca una ciudad en Open-Meteo (manda solo ese texto)
cli-help-weather-set-city =
    weather set-city <texto>
    Elige la primera ciudad que encuentra y enciende el clima
cli-help-launcher-terminals =
    launcher terminals
    Los terminales que conoce foo y cuáles están instalados
cli-help-power-profile =
    power profile
    El perfil de energía: ahorro, equilibrado o rendimiento (powerprofilesctl)
cli-help-power-profile-set = power profile set power-saver|balanced|performance
cli-help-greeter =
    greeter
    El inicio de sesión de foo (SDDM): si está instalado, si se usa y si SDDM corre
cli-help-greeter-test =
    greeter test
    Abre el inicio de sesión en modo de prueba, en una ventana
cli-help-greeter-sync =
    greeter sync
    Copia los colores, la tipografía y el fondo de foo al inicio de sesión (pide la contraseña)
cli-help-keys =
    keys
    Los atajos de foo que tiene el compositor (lanzador, capturas, volumen...)
cli-weather-usage = uso: foo weather | weather search <texto> | weather set-city <texto>
cli-weather-off = el clima está apagado o no tiene ciudad (foo weather set-city <ciudad>)
cli-weather-now = { $city }: { $temperature }, { $description } (máx. { $high }, mín. { $low })
cli-weather-no-results = no encontré ningún lugar con ese nombre
cli-weather-city-set = listo: el clima es el de { $place }
cli-keys-usage = uso: foo keys
cli-keys-none = no encontré atajos de foo en el compositor
cli-system-info-cpu = Procesador
cli-system-info-gpu = Video
cli-system-info-memory = Memoria
cli-system-info-board = Placa madre
cli-system-info-distro = Sistema
cli-system-info-kernel = Kernel
cli-system-info-compositor = Compositor
cli-system-info-hostname = Equipo
cli-power-profile-usage = uso: foo power profile | power profile set power-saver|balanced|performance
cli-power-profile-unavailable = no hay perfiles de energía (falta power-profiles-daemon)
cli-greeter-usage = uso: foo greeter | greeter test | greeter sync
cli-greeter-yes = sí
cli-greeter-no = no
cli-greeter-installed = tema de foo instalado: { $value }
cli-greeter-current = tema de SDDM: { $value }
cli-greeter-running = SDDM corriendo: { $value }
cli-greeter-no-theme = no encuentro el tema de foo para SDDM (instalalo con foo-sddm enable)
cli-greeter-run-failed = no pude abrir { $program }: { $error }
cli-greeter-not-installed = el tema de foo no está instalado en SDDM: corré primero foo-sddm enable
cli-greeter-sync-failed = no pude copiar el tema a SDDM ({ $error })
cli-greeter-synced = listo: el inicio de sesión usa ahora los colores y el fondo de foo
cli-terminals-installed = instalado
cli-terminals-missing = no instalado

## Luces RGB (`foo rgb`)

cli-rgb-usage = uso: foo rgb | rgb set <id> [--mode <modo>] [--color RRGGBB[,RRGGBB…]] [--brightness 0-100] | rgb apply | rgb forget
cli-rgb-backend-missing = OpenRGB no está instalado: se ve lo detectado, pero para cambiar las luces hace falta (paquete openrgb)
cli-rgb-backend-failed = OpenRGB no pudo listar los componentes: { $error }
cli-rgb-none = no se encontró ningún componente con luces RGB
cli-rgb-blocked-backend-missing = detectado (falta OpenRGB)
cli-rgb-blocked-not-listed = detectado (OpenRGB no lo reconoce)
cli-rgb-applied = { $count ->
    [0] no había nada guardado para los componentes de ahora
    [one] listo: se aplicó lo guardado a 1 componente
   *[other] listo: se aplicó lo guardado a { $count } componentes
}
