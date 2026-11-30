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

## Menú de energía

power-title = Energía
power-shutdown = Apagar
power-reboot = Reiniciar
power-suspend = Suspender
power-logout = Cerrar sesión
power-hints = ← → elegir · Enter confirmar · Esc cancelar

## Notificaciones (tarjetas)

notifications-group-collapse = Ver menos de { $app }
notifications-group-more = { $count ->
    [one] y 1 más de { $app }
   *[other] y { $count } más de { $app }
}
notifications-group-dismiss-all = descartar todas

## Pedido de autorización (polkit)

polkit-title = Se necesita autorización
polkit-password-prompt = Contraseña:
polkit-wrong-password = Contraseña incorrecta. Probá de nuevo.
polkit-authorize = Autorizar

## Menú de notificaciones

notifications-dnd = No molestar
notifications-empty = Sin notificaciones
notifications-saved = { $count ->
    [one] 1 guardada
   *[other] { $count } guardadas
}
notifications-dnd-hint = Las notificaciones llegan en silencio: acá quedan guardadas.
notifications-all-caught-up = Todo al día.
# Encabezado de un grupo: la aplicación y cuántas notificaciones tiene.
notifications-group-header = { $app } · { $count }
notifications-clear-all = Limpiar todo
# Hace cuánto llegó una notificación.
notifications-time-now = ahora
notifications-time-minutes = hace { $minutes } min
notifications-time-hours = hace { $hours } h
notifications-time-days = { $days ->
    [one] hace 1 día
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

launcher-tab-apps = Aplicaciones
launcher-tab-windows = Ventanas
launcher-tab-files = Archivos
launcher-tab-emoji = Emojis
launcher-tab-packages = Paquetes
launcher-search-apps = Buscar aplicaciones…
launcher-search-windows = Buscar ventanas abiertas…
launcher-search-files = Buscar archivos y carpetas…
launcher-search-emoji = Buscar emojis (nombre o palabra clave)…
launcher-search-packages = Buscar paquetes (repositorios, AUR y Flatpak)…
# Qué es un resultado (las aplicaciones no llevan etiqueta).
launcher-kind-window = ventana
launcher-kind-file = archivo
launcher-kind-folder = carpeta
launcher-kind-command = comando
launcher-hints = Tab: pestañas · >: comando
launcher-no-apps = No hay aplicaciones.
launcher-no-match = Nada coincide con “{ $query }”.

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
