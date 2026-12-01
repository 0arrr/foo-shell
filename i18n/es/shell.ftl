# Textos de shell (ver la tabla de la skill foo-i18n).

## Barra

bar-status-offline = food sin conexión
# El nombre completo del espacio de trabajo y cuántas ventanas tiene (globo de la pastilla).
bar-workspace-tooltip = { $name } · { $count ->
    [one] 1 ventana
   *[other] { $count } ventanas
}
# Tiempo restante de la batería.
bar-duration-hours = { $hours } h { $minutes } min
bar-duration-minutes = { $minutes } min
# La pastilla de la batería: el porcentaje y el tiempo restante (bar-duration-*).
bar-battery-with-time = { $percent }% · { $time }
bar-network-none = Sin red
bar-network-ethernet = Ethernet
bar-wifi-name = Wi-Fi

## Música

media-untitled = (sin título)
# El reproductor y su estado (state: playing, paused o stopped).
media-player-status = { $player } · { $state ->
    [playing] reproduciendo
    [paused] en pausa
   *[other] detenido
}

## Cartel de volumen y brillo

osd-muted = mudo
# La distribución activa, por ejemplo «Spanish (ES)».
osd-keyboard = Teclado: { $layout }
osd-caps-on = Bloq Mayús activado
osd-caps-off = Bloq Mayús desactivado

## Menú de energía

power-title = Menú de energía
power-subtitle = { $user }@{ $host } · encendido hace { $uptime }
power-uptime-minutes = { $minutes } min
power-uptime-hours = { $hours } h { $minutes } min
power-uptime-days = { $days } d { $hours } h
power-lock = Bloquear
power-suspend = Suspender
power-hibernate = Hibernar
power-hibernate-unavailable = Este equipo no puede hibernar
power-logout = Cerrar sesión
power-reboot = Reiniciar
power-off = Apagar
# La tecla de cada acción: una letra, la inicial en este idioma. Tienen que coincidir con `power-hints`.
power-key-lock = B
power-key-suspend = S
power-key-hibernate = H
power-key-logout = C
power-key-reboot = R
power-key-off = A
power-hints = Atajos: B · S · H · C · R · A — Esc para cerrar
power-confirm-title-hibernate = ¿Hibernar el equipo?
power-confirm-body-hibernate = Se guarda todo en disco y se apaga automáticamente en { $seconds } s.
power-confirm-cta-hibernate = Hibernar
power-confirm-title-logout = ¿Cerrar sesión?
power-confirm-body-logout = Se cerrarán todas tus aplicaciones automáticamente en { $seconds } s.
power-confirm-cta-logout = Cerrar sesión
power-confirm-title-reboot = ¿Reiniciar el equipo?
power-confirm-body-reboot = El equipo se reiniciará automáticamente en { $seconds } s.
power-confirm-cta-reboot = Reiniciar
power-confirm-title-off = ¿Apagar el equipo?
power-confirm-body-off = El equipo se apagará automáticamente en { $seconds } s.
power-confirm-cta-off = Apagar ahora
power-running-lock = Bloqueando la sesión…
power-running-suspend = Suspendiendo…
power-running-hibernate = Hibernando…
power-running-logout = Cerrando sesión…
power-running-reboot = Reiniciando…
power-running-off = Apagando…
power-back = Volver al menú

## Notificaciones (tarjetas)

notifications-group-collapse = Ver menos de { $app }
notifications-group-more = { $count ->
    [one] y 1 más de { $app }
   *[other] y { $count } más de { $app }
}
notifications-group-dismiss-all = Descartar todas
notifications-close = Cerrar

## Pedido de autorización (polkit)

polkit-title = Se necesita autorización
polkit-password-prompt = Contraseña:
polkit-wrong-password = Contraseña incorrecta. Probá de nuevo.
polkit-authorize = Autorizar

## Menú de notificaciones

notifications-title = Notificaciones
notifications-dnd = No molestar
notifications-center-empty = No hay notificaciones
notifications-dismiss = Descartar
notifications-clear-all = Borrar todo
# Hace cuánto llegó una notificación.
notifications-time-now = ahora
notifications-time-minutes = hace { $minutes } min
notifications-time-hours = hace { $hours } h
notifications-time-days = { $days ->
    [one] ayer
   *[other] hace { $days } días
}

## Ajustes rápidos, Wi-Fi y Bluetooth

bar-quick-all-settings = Todos los ajustes…
bar-quick-off = Apagado
bar-quick-on = Encendido
bar-quick-enabled = Activado
bar-quick-disabled = Desactivado
bar-quick-disconnected = Sin conexión
bar-quick-nothing = No hay nada para ajustar en este equipo.
# El botón de buscar redes o dispositivos mientras busca.
bar-scan-busy = Buscando…
bar-wifi-connected-to = Conectado a { $network }
bar-wifi-turn-on = Encendé el Wi-Fi para ver las redes.
bar-wifi-connecting = conectando…
bar-wifi-status-connected = conectada
bar-wifi-status-saved = guardada
# Una red con contraseña que todavía no se usó.
bar-wifi-status-secured = con clave
bar-wifi-scanning = Buscando redes…
bar-wifi-none-found = No se encontraron redes.
bar-wifi-password-for = Contraseña de { $network }
bar-wifi-password-hints = Enter para conectar · Esc para cancelar
bar-wifi-scan = Buscar redes
bar-bluetooth-name = Bluetooth
bar-bluetooth-connected-count = { $count ->
    [one] 1 conectado
   *[other] { $count } conectados
}
bar-bluetooth-turn-on = Encendé el Bluetooth para ver tus dispositivos.
bar-bluetooth-forget = ¿olvidar?
bar-bluetooth-connecting = conectando…
bar-bluetooth-disconnecting = desconectando…
bar-bluetooth-status-connected = conectado
bar-bluetooth-no-paired = No hay dispositivos emparejados.
bar-bluetooth-nearby = Cercanos
bar-bluetooth-pairing = emparejando…
# Qué tan cerca está un dispositivo (según la señal).
bar-bluetooth-near = cerca
bar-bluetooth-midway = a mitad
bar-bluetooth-far = lejos
bar-bluetooth-pin-hint = Este dispositivo pide un PIN. Suele ser 0000 o 1234.
bar-bluetooth-pin-hints = Enter para emparejar · Esc para cancelar
bar-bluetooth-scanning-hint = Buscando… Poné el dispositivo en modo de emparejamiento.
bar-bluetooth-scan = Buscar dispositivos

## Calendario

# El título del mes: el nombre del mes (ya en el idioma elegido) y el año.
calendar-month-title = { $month } { $year }
calendar-today = Hoy
calendar-view-month = Mes
calendar-view-agenda = Agenda
calendar-agenda-empty = Sin eventos en los próximos 30 días
# Un evento sin hora (dura todo el día). Va en una columna angosta.
calendar-all-day = todo
calendar-day-no-events = { $day } · sin eventos
calendar-more-events = { $count ->
    [one] y 1 más (foo calendar events)
   *[other] y { $count } más (foo calendar events)
}
calendar-input-editing = Editando… (Esc cancela)
calendar-input-placeholder = Agregar… (18:30-19:30 Reunión @ lugar)

## Recursos (CPU, memoria y temperatura)

stats-cpu-title = Procesador
stats-cpu-total = Total
# Los núcleos y la carga promedio (load: tres números ya formateados).
stats-cpu-summary = { $cores ->
    [one] 1 núcleo
   *[other] { $cores } núcleos
} · carga { $load }
stats-memory-title = Memoria
stats-memory-used = En uso
stats-swap = Swap
# used y total ya vienen con los decimales del idioma.
stats-gib-of = { $used } de { $total } GiB
stats-history-title = Últimos minutos
stats-history-cpu = CPU
stats-history-memory = Memoria
stats-history-temperature = Temp.
stats-temperature-title = Temperatura
stats-temperature-cpu = Procesador
stats-temperature-gpu = Placa de video
stats-top-cpu = Procesos que más CPU usan
stats-top-memory = Procesos que más memoria usan
stats-size-gib = { $size } GiB
stats-size-mib = { $size } MiB

## Lanzador

# El lanzador (artboards «Launcher» y «LauncherInstall», ADR 0016).
# @dynamic
launcher-tab-apps = Aplicaciones
# @dynamic
launcher-tab-emoji = Emojis
# @dynamic
launcher-tab-packages = Paquetes
# @dynamic
launcher-tab-clipboard = Portapapeles
# Ventanas y Archivos: solo con launcher.extras.
# @dynamic
launcher-tab-windows = Ventanas
# @dynamic
launcher-tab-files = Archivos
# @dynamic
launcher-search-apps = Buscar aplicaciones
# @dynamic
launcher-search-emoji = Buscar emojis (en español o inglés)
# @dynamic
launcher-search-packages = Buscar paquetes
# @dynamic
launcher-search-clipboard = Buscar en el portapapeles
# @dynamic
launcher-search-windows = Buscar ventanas abiertas
# @dynamic
launcher-search-files = Buscar archivos y carpetas
# El cartelito a la derecha del campo: los prefijos que llevan a otra pestaña.
# @dynamic
launcher-prefix-apps = : emojis · ! paquetes
# @dynamic
launcher-prefix-emoji = :
# @dynamic
launcher-prefix-packages = !
# @dynamic
launcher-prefix-clipboard = ;
# @dynamic
launcher-prefix-windows = w
# @dynamic
launcher-prefix-files = f
# Al lado de la aplicación elegida: la tecla que la abre (es el nombre de la tecla).
launcher-enter = Enter
launcher-no-apps-match = No hay aplicaciones que coincidan
launcher-footer-apps = { $count ->
    [one] 1 aplicación · Enter abre
   *[other] { $count } aplicaciones · Enter abre
}
# $emoji es el emoji elegido y $name su nombre.
# @dynamic
launcher-footer-emoji-copy = { $emoji }  { $name } · Enter copia
# @dynamic
launcher-footer-emoji-type = { $emoji }  { $name } · Enter lo escribe
launcher-footer-emoji-none = Sin resultados
# @dynamic
launcher-footer-packages = Enter instala · se autoriza con polkit
# @dynamic
launcher-footer-packages-busy = Instalando con pkexec · la contraseña la pide polkit
launcher-footer-clipboard = Enter copia · Supr borra · historial de cliphist
launcher-footer-windows = Enter enfoca la ventana
launcher-footer-files = Enter abre
# $keys son los números de las pestañas: 1/2/3.
launcher-footer-keys = Ctrl+{ $keys } cambia de pestaña · Esc cierra
launcher-package-installed = Instalado
launcher-package-remove = Quitar
launcher-package-install = Instalar
launcher-package-busy = En curso…
# @dynamic
launcher-job-install-title = Instalando { $name }
# @dynamic
launcher-job-remove-title = Quitando { $name }
# @dynamic
launcher-job-installed-title = { $name } instalado
# @dynamic
launcher-job-removed-title = { $name } quitado
# @dynamic
launcher-job-install-failed-title = No se pudo instalar { $name }
# @dynamic
launcher-job-remove-failed-title = No se pudo quitar { $name }
launcher-job-waiting = Esperando autorización…
launcher-job-auth = Ingresá tu contraseña para continuar
# @dynamic
launcher-job-installing = Descargando e instalando · { $percent }%
# @dynamic
launcher-job-removing = Quitando · { $percent }%
# @dynamic
launcher-job-installed = Listo. Ya podés abrirlo desde Aplicaciones.
# @dynamic
launcher-job-removed = Listo. Ya no está instalado.
launcher-job-failed = Algo salió mal. Mirá el registro: { $path }
launcher-job-done = Listo
# @dynamic
launcher-job-success-install = { $name } se instaló correctamente
# @dynamic
launcher-job-success-remove = { $name } se quitó correctamente
# $user es el usuario que autoriza.
# @dynamic
launcher-auth-install = Para instalar { $name } como administrador · usuario «{ $user }»
# @dynamic
launcher-auth-remove = Para quitar { $name } como administrador · usuario «{ $user }»
launcher-auth-password = Contraseña
launcher-auth-empty = Ingresá tu contraseña.

## Bienvenida (la guía del primer inicio)

welcome-hello-title = Te damos la bienvenida a foo
welcome-hello-text = Una shell para Wayland, modular y pensada para que la manejen personas y agentes de IA. Te mostramos lo básico en un minuto.
welcome-bar-title = La barra
welcome-bar-text = Arriba tenés los espacios de trabajo, la hora, la música, los recursos, la red, el volumen y las notificaciones. Cada pastilla abre su menú; el orden se cambia en los ajustes.
welcome-launcher-title = El lanzador
welcome-launcher-text = Busca aplicaciones, ventanas, archivos, emojis y paquetes. Escribí y apretá Enter; con Tab pasás de una pestaña a otra.
welcome-settings-title = Los ajustes
welcome-settings-text = Todo se cambia en vivo: la barra, el tema, el fondo, las notificaciones, el idioma y las animaciones. Hay un buscador para llegar rápido a cada opción.
welcome-colors-title = Fondos y colores
welcome-colors-text = Elegí un fondo y foo saca los colores de la imagen, o usá uno de sus temas. También pinta el borde de niri y otras aplicaciones.
welcome-agents-title = Los foodies y los agentes
welcome-agents-text = Los foodies te cuentan en qué anda cada agente de código; el principal es Robotín, un robot. Y todo lo que hace la interfaz también se puede hacer con el comando foo, con salida JSON.
welcome-done-title = Listo, a disfrutarlo
welcome-done-text = Para volver a ver esta guía: foo welcome. Para todo lo demás, foo help o el manual.
welcome-skip = Saltar
welcome-start = Empezar

## Visor de fondos de pantalla

wallpaper-title = Fondos de pantalla
wallpaper-count = { $count ->
    [one] 1 imagen
   *[other] { $count } imágenes
}
# Con un filtro: cuántas se ven de cuántas hay.
wallpaper-count-filtered = { $count ->
    [one] { $shown } de 1 imagen
   *[other] { $shown } de { $count } imágenes
}
# Poner el fondo solo en este monitor (monitor: su nombre, como DP-1).
wallpaper-only-monitor = Solo { $monitor }
wallpaper-random = Al azar
wallpaper-favorites = ★ Favoritos
wallpaper-filter-placeholder = Filtrar por nombre…
wallpaper-color = Color
# Los grupos de color para filtrar.
wallpaper-tint-red = Rojo
wallpaper-tint-orange = Naranja
wallpaper-tint-yellow = Amarillo
wallpaper-tint-green = Verde
wallpaper-tint-cyan = Cian
wallpaper-tint-blue = Azul
wallpaper-tint-purple = Violeta
wallpaper-tint-pink = Rosa
wallpaper-tint-dark = Oscuro
wallpaper-tint-light = Claro
wallpaper-tint-gray = Gris
wallpaper-badge-video = ▶ VIDEO
wallpaper-current = Actual
wallpaper-empty = No hay imágenes en la carpeta de fondos.
wallpaper-empty-folder = No hay imágenes en la carpeta de fondos ({ $folder }).
wallpaper-empty-hint = Elegí una con «foo wallpaper set <carpeta>» o en Ajustes › Fondo.
wallpaper-no-tint-match = Ninguna imagen de ese color.
wallpaper-no-favorites = Todavía no marcaste favoritos: tocá la ☆ de una imagen o usá Ctrl+F.
wallpaper-no-name-match = Ninguna imagen se llama así.
wallpaper-hints = ← ↑ ↓ → elegir  ·  Enter poner y cerrar  ·  Ctrl+Enter poner y seguir  ·  Ctrl+R al azar  ·  Ctrl+F favorito  ·  Esc cerrar
wallpaper-hints-only-monitor = ← ↑ ↓ → elegir  ·  Enter poner y cerrar  ·  Ctrl+Enter poner y seguir  ·  Ctrl+R al azar  ·  Ctrl+F favorito  ·  Esc cerrar  ·  solo en { $monitor }

## La barra del diseño (shell/bar/TopBar.qml, artboard «Topbar»)
topbar-open-launcher = Abrir launcher
topbar-workspace = Workspace { $n }
topbar-workspace-active = Workspace { $n } (activo)
topbar-media = Multimedia
topbar-media-playing = { $artist } · reproduciendo
topbar-media-paused = { $artist } · en pausa
topbar-media-previous = Anterior
topbar-media-play = Reproducir
topbar-media-pause = Pausar
topbar-media-next = Siguiente
topbar-calendar = Calendario
topbar-weekdays = L M M J V S D
topbar-detail-hint = Clic para ver el calendario
topbar-system-monitor = Monitor del sistema
topbar-cpu = CPU
topbar-ram = RAM
topbar-temp = TEMP
topbar-keyboard-layout = Distribución de teclado
topbar-wifi = Wi-Fi
topbar-wifi-off = Apagado
topbar-wifi-disconnected = Sin conectar
topbar-ethernet = Cable
topbar-wifi-connected = Conectada
topbar-wifi-secured = Protegida
topbar-wifi-open = Abierta
topbar-wifi-is-off = El Wi-Fi está apagado
topbar-network-settings = Configuración de red
topbar-bluetooth = Bluetooth
topbar-bluetooth-connected = Conectado
topbar-bluetooth-connected-battery = Conectado · { $battery } %
topbar-bluetooth-paired = Vinculado
topbar-bluetooth-is-off = El Bluetooth está apagado
topbar-bluetooth-settings = Configuración de Bluetooth
topbar-volume = Volumen
topbar-volume-output = Salida
topbar-volume-mic = Micrófono
topbar-volume-down = Bajar volumen
topbar-volume-up = Subir volumen
topbar-mic-down = Bajar micrófono
topbar-mic-up = Subir micrófono
topbar-sound-mixer = Mezclador de sonido
topbar-sys-title = Sistema
topbar-sys-cpu = CPU
topbar-sys-memory = Memoria
topbar-sys-temperature = Temperatura
topbar-sys-disk = Disco { $path }
topbar-sys-uptime = Encendido hace { $uptime }
topbar-sys-load = carga { $load }
topbar-to-island = Cambiar a notch único
topbar-to-split = Cambiar a barra completa
topbar-power-menu = Menú de energía

topbar-weather-degrees = { $temp }°
topbar-weather-range = { $high }° / { $low }°
topbar-today = Hoy
# La fecha numérica debajo de la hora (bar.styles.clock = stacked).
topbar-day-month = { $day }/{ $month }
topbar-battery = Batería: { $percent } %
topbar-detail-hint-weather = { $weather } · sensación térmica { $feels }° · clic para ver el calendario

## Dock, capturas y bloqueo (shell/dock/, shell/screenshot/, shell/lock/, artboard «Dock, capturas y bloqueo»)

# El nombre de un ícono del dock al pasar el mouse, con cuántas ventanas tiene abiertas.
dock-item-windows = { $name } · { $count ->
        [one] 1 ventana
       *[other] { $count } ventanas
    }
dock-item-open = { $name } · abierta
# El menú del clic derecho en el dock y en el launcher.
dock-menu-pin = Fijar en el dock
dock-menu-unpin = Quitar del dock
dock-menu-new-window = Nueva ventana
screenshot-what = Qué capturar
screenshot-mode-region = Región
screenshot-mode-window = Ventana
screenshot-mode-screen = Pantalla
screenshot-delay-now = Ya
screenshot-delay-seconds = { $seconds } s
screenshot-output-both = Copiar y guardar
screenshot-output-copy = Solo copiar
screenshot-shoot = Capturar
screenshot-close = Cerrar
# El aviso al capturar. $target: region, window o screen; $folder: la carpeta (~/Imágenes/Capturas).
screenshot-toast-pick-save = Elegí { $target ->
        [region] la región
        [window] la ventana
       *[screen] la pantalla
    } · se copia y se guarda en { $folder }
screenshot-toast-pick-copy = Elegí { $target ->
        [region] la región
        [window] la ventana
       *[screen] la pantalla
    } · se copia al portapapeles
screenshot-toast-delay-save = En { $delay } s se captura { $target ->
        [region] la región
        [window] la ventana
       *[screen] la pantalla
    } · se copia y se guarda en { $folder }
screenshot-toast-delay-copy = En { $delay } s se captura { $target ->
        [region] la región
        [window] la ventana
       *[screen] la pantalla
    } · se copia al portapapeles
# La fecha de la pantalla de bloqueo: «lunes, 30 de noviembre».
lock-date = { $weekday }, { $day } de { $month }
lock-password = Contraseña
lock-hint = Escribí tu contraseña
lock-wrong-password = Contraseña incorrecta
lock-unlock = Desbloquear
