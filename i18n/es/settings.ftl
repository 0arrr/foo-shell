# Textos de la ventana de Ajustes y de su búsqueda (ver la tabla de la skill foo-i18n).
# Los títulos de sección van en minúscula: SectionTitle los muestra en mayúsculas.

## La ventana

settings-window-title = { -brand } · Ajustes
settings-sidebar-title = Ajustes
settings-search-placeholder = Buscar ajuste…  ( / )
settings-search-no-results = Ningún ajuste se llama así.
# Debajo de cada resultado: la pestaña y la sección donde está el ajuste.
settings-search-result-place = { $tab } › { $section }
settings-footer-hint = Los cambios se aplican al instante · Esc cierra

## Las pestañas

settings-tab-bar = Barra
settings-tab-theme = Tema
settings-tab-wallpaper = Fondo
settings-tab-launcher = Lanzador
settings-tab-notifications = Notificaciones
settings-tab-foodies = Foodies
settings-tab-system = Sistema
settings-tab-animations = Animaciones

## Los controles

settings-color-from-theme = del tema
settings-color-remove = Quitar
# @dynamic Lo que muestra una barra deslizable al lado del número (SettingSlider, `unitId`).
settings-unit-percent = { $value } %
# @dynamic
settings-unit-pixels = { $value } px
# @dynamic
settings-unit-seconds = { $value } s
# @dynamic
settings-unit-milliseconds = { $value } ms
# @dynamic
settings-unit-minutes = { $value } min

## Barra

settings-bar-section-shape = Forma
settings-bar-style = Estilo
settings-bar-style-hint = Pestaña centrada sobre el borde, o una franja a lo largo de todo el borde.
settings-bar-style-notch = Pestaña
settings-bar-style-fill = Franja
settings-bar-position = Posición
settings-bar-position-bottom = Abajo
settings-bar-position-top = Arriba
settings-bar-position-left = Izquierda
settings-bar-position-right = Derecha
settings-bar-height = Grosor
settings-bar-height-hint = Alto de la barra (o ancho, si va a un costado).
settings-bar-width = Largo
settings-bar-width-hint = Cuánto del borde ocupa. Solo cuenta con el estilo «pestaña».
settings-bar-section-modules = Módulos
# @dynamic Solo en la búsqueda (SearchIndex.js): el editor del orden no tiene título.
settings-bar-layout = Orden de los módulos
settings-bar-layout-help = Arrastrá cada módulo a donde quieras: inicio, centro o fin (en una barra vertical, arriba, medio y abajo). Los ocultos no se muestran. Con el teclado: elegí un módulo con un clic; ← → lo pasan de una parte a otra, ↑ ↓ lo mueven dentro de la suya y Supr lo oculta.
settings-bar-layout-reset = Restablecer el orden
settings-bar-layout-start = Inicio
settings-bar-layout-start-hint = izquierda / arriba
settings-bar-layout-center = Centro
settings-bar-layout-end = Fin
settings-bar-layout-end-hint = derecha / abajo
settings-bar-layout-hidden = Ocultos
settings-bar-layout-hidden-hint = no se muestran
# Los nombres cortos de los módulos, en los chips del editor del orden.
settings-bar-module-launcher = Lanzador
settings-bar-module-workspaces = Espacios de trabajo
settings-bar-module-title = Título de la ventana
settings-bar-module-clock = Reloj y calendario
settings-bar-module-foodies = Foodies
settings-bar-module-tray = Bandeja
settings-bar-module-notifications = Notificaciones
settings-bar-module-media = Música
settings-bar-module-cpu = Procesador
settings-bar-module-memory = Memoria
settings-bar-module-network = Red
settings-bar-module-wifi = Wi-Fi
settings-bar-module-bluetooth = Bluetooth
settings-bar-module-volume = Volumen
settings-bar-module-battery = Batería
settings-bar-module-settings = Ajustes rápidos
settings-bar-module-status = Estado de food

## Tema

settings-theme-section-theme = Tema
# @dynamic Solo en la búsqueda (SearchIndex.js): la grilla de temas no tiene título.
settings-theme-name = Tema
settings-theme-auto-on-hint = Los colores salen del fondo de pantalla: apagá esa opción para usar uno de estos temas.
settings-theme-section-wallpaper-colors = Colores del fondo de pantalla
settings-theme-auto = Sacar los colores del fondo
settings-theme-auto-hint = Necesita matugen. Cambian solos al cambiar de fondo (pestaña Fondo).
settings-theme-mode = Claro u oscuro
settings-theme-mode-dark = Oscuro
settings-theme-mode-light = Claro
settings-theme-mode-auto = Según la imagen
settings-theme-scheme = Esquema
settings-theme-scheme-hint = Qué tan vivos salen los colores (tonal-spot es el más suave; vibrant, el más fuerte).
settings-theme-section-windows = Ventanas
settings-theme-radius = Esquinas redondeadas
settings-theme-radius-hint = Cuánto se redondean las esquinas de las ventanas (0 las deja rectas). Lo aplica niri: hace falta que su configuración incluya el archivo de { -brand }.
settings-theme-section-typography = Tipografía
settings-theme-font = Familia de letra
settings-theme-font-hint = El nombre de una familia instalada. Por defecto Adwaita Mono, la de Taurus. Se ve al instante.
settings-theme-section-colors = Colores sueltos
settings-theme-colors-help = Pisan un color del tema (o del fondo). Se escriben como #rrggbb; vacío usa el del tema.
settings-theme-color-base = Fondo
settings-theme-color-surface = Superficie
settings-theme-color-accent = Acento
settings-theme-color-text = Texto
settings-theme-color-dim = Texto apagado
settings-theme-color-danger = Peligro
settings-theme-reset = Volver al tema de { -brand }

## Fondo

settings-wallpaper-section-wallpaper = Fondo de pantalla
settings-wallpaper-enabled = Que { -brand } dibuje el fondo
settings-wallpaper-enabled-hint = Apagado, no dibuja nada (por si usás otro programa de fondos).
settings-wallpaper-video-on-battery = Video de fondo con batería
settings-wallpaper-video-on-battery-hint = Apagado, un video de fondo se pausa mientras la computadora no esté enchufada (gasta menos batería).
settings-wallpaper-no-image = Sin imagen
settings-wallpaper-previous = Anterior
settings-wallpaper-next = Siguiente
settings-wallpaper-random = Al azar
# @dynamic Solo en la búsqueda (SearchIndex.js): lleva al botón de abajo.
settings-wallpaper-pick = Elegir de la carpeta
settings-wallpaper-pick-button = Elegir de la carpeta…
settings-wallpaper-dir = Carpeta de fondos
settings-wallpaper-dir-hint = De acá salen anterior, siguiente y al azar.
settings-wallpaper-dir-placeholder = ~/Imágenes/Fondos
settings-wallpaper-dir-use = Usar esta carpeta
settings-wallpaper-section-auto = Cambiar solo
settings-wallpaper-interval = Cambiar el fondo cada
settings-wallpaper-interval-hint = Minutos. En 0 no cambia solo. Lo hace food, aunque la shell se reinicie.
settings-wallpaper-order = En qué orden
settings-wallpaper-order-sequential = Uno tras otro
settings-wallpaper-order-random = Al azar
settings-wallpaper-section-monitors = Fondo por monitor
# @dynamic Solo en la búsqueda (SearchIndex.js): las filas llevan el nombre de cada monitor.
settings-wallpaper-monitors = Fondo por monitor
settings-wallpaper-monitors-help = Cada monitor puede tener su propio fondo; los que no, usan el de todos (y de ese salen los colores del tema).
settings-wallpaper-monitor-shared = usa el fondo de todos
settings-wallpaper-monitor-unset = Usar el de todos
settings-wallpaper-fit = Ajuste
settings-wallpaper-fit-fill = Llenar
settings-wallpaper-fit-fit = Entera
settings-wallpaper-fit-stretch = Estirar
settings-wallpaper-fit-center = Centrada

## Lanzador

settings-launcher-section-launcher = Lanzador
settings-launcher-terminal = Terminal
settings-launcher-terminal-hint = Para las aplicaciones que la piden. Vacío: la de $TERMINAL o la primera instalada.
settings-launcher-results = Resultados
settings-launcher-results-hint = Cuántos se muestran a la vez.
settings-launcher-section-files = Búsqueda de archivos
settings-launcher-files = Buscar archivos
settings-launcher-files-hint = Con el prefijo «f » en el lanzador. Apagado, no se recorre ninguna carpeta.
settings-launcher-files-roots = Carpetas
settings-launcher-files-roots-hint = Separadas por comas. Vacío: tu carpeta personal.
settings-launcher-files-roots-placeholder = ~/Documentos, /mnt/datos

## Notificaciones

settings-notifications-section-cards = Tarjetas
settings-notifications-position = Esquina
settings-notifications-position-top-left = Arriba izq.
settings-notifications-position-top-right = Arriba der.
settings-notifications-position-bottom-left = Abajo izq.
settings-notifications-position-bottom-right = Abajo der.
settings-notifications-monitors = Monitores
settings-notifications-monitors-hint = En cuáles se muestran las tarjetas.
settings-notifications-monitors-focused = El enfocado
settings-notifications-monitors-all = Todos
settings-notifications-group = Agrupar por aplicación
settings-notifications-group-hint = Se ve la tarjeta más nueva de cada aplicación y «N más» para abrir el resto.
settings-notifications-timeout = Duración
settings-notifications-timeout-hint = Segundos que se ve una tarjeta normal.
settings-notifications-max-visible = A la vez
settings-notifications-max-visible-hint = Cuántas tarjetas se ven juntas.
settings-notifications-section-history = Historial y sonido
settings-notifications-history = Historial
settings-notifications-history-hint = Cuántas notificaciones se guardan.
settings-notifications-sound = Sonido
settings-notifications-sound-hint = El que pide la aplicación. Necesita pw-play, paplay o canberra-gtk-play.
settings-notifications-sound-volume = Volumen del sonido
settings-notifications-sound-volume-hint = Propio de las notificaciones: no cambia el volumen del sistema.
settings-notifications-default-sound = Sonido por defecto
settings-notifications-default-sound-hint = Un sonido del tema (por ejemplo message-new-instant) para las que no piden ninguno. Vacío: ninguno.

## Foodies

settings-foodies-section-foodies = Foodies
settings-foodies-enabled = Mostrar los foodies
settings-foodies-enabled-hint = Un foodie por agente de IA que corre; sus subagentes son las crías.
settings-foodies-connect-agents = Conectar los agentes solos
settings-foodies-connect-agents-hint = Al arrancar, food suma los hooks de Claude Code y el plugin de OpenCode.
settings-foodies-section-dock = Sobre el dock
settings-foodies-dock = En una esquina de la pantalla
settings-foodies-dock-hint = Parados sobre el dock, con un globo cuando cambian de estado.
settings-foodies-corner = Esquina
settings-foodies-corner-top-left = Arriba izq.
settings-foodies-corner-top-right = Arriba der.
settings-foodies-corner-bottom-left = Abajo izq.
settings-foodies-corner-bottom-right = Abajo der.
settings-foodies-size = Tamaño
settings-foodies-size-hint = Las crías miden un poco menos.
settings-foodies-section-bar = En la barra
settings-foodies-bar = Mini-foodies y panel de agentes
settings-foodies-bar-hint = El módulo «Foodies» de la barra; un clic abre la lista de agentes.

## Sistema

settings-system-section-language = Idioma
settings-system-language = Idioma
settings-system-language-hint = El de la interfaz de { -brand }. «Del sistema» sigue el idioma de la sesión.
settings-system-language-auto = Del sistema
settings-system-section-osd = Cartel de volumen y brillo
settings-system-osd = Mostrar el cartel
settings-system-osd-position = Dónde
settings-system-osd-position-bottom = Abajo
settings-system-osd-position-top = Arriba
settings-system-osd-timeout = Duración
settings-system-osd-timeout-hint = Milisegundos que se queda a la vista.
settings-system-section-tray = Bandeja del sistema
settings-system-tray = Mostrar la bandeja
settings-system-tray-hint = Los íconos de las aplicaciones abiertas. Apagala si ya usás otra bandeja.
settings-system-section-calendar = Calendario
settings-system-week-start = La semana empieza el
settings-system-week-start-monday = Lunes
settings-system-week-start-sunday = Domingo
settings-system-week-numbers = Números de semana
settings-system-remind = Avisar antes de un evento
settings-system-remind-hint = Minutos antes de la hora de cada evento con hora. En 0 no avisa.
settings-system-ics = Archivos de calendario (.ics)
settings-system-ics-hint = Archivos o carpetas con .ics, separados por comas (los que sincronizan khal, vdirsyncer o Thunderbird). Se leen, no se tocan.
settings-system-section-stats = Procesador y memoria
settings-system-stats = Mostrar el uso
settings-system-stats-hint = Las pastillas de CPU y memoria. Apagado, no se mide nada.
settings-system-stats-warn = Alerta desde el
settings-system-stats-warn-hint = Porcentaje desde el que la pastilla se pone en rojo.

## Animaciones

settings-animations-soon = pronto
settings-animations-try = Probar
settings-animations-section-general = General
settings-animations-enabled = Animaciones
settings-animations-enabled-hint = Las transiciones al abrir y cerrar menús, el lanzador y las notificaciones. Apagadas, todo aparece de golpe.
settings-animations-speed = Velocidad
settings-animations-speed-hint = 100 % es lo normal; más es más rápido (200 % es el doble).
settings-animations-section-animated = Qué se anima
settings-animations-menus = Menús de la barra
settings-animations-menus-hint = Calendario, Wi-Fi, Bluetooth, música, notificaciones, recursos y ajustes rápidos: salen de su pastilla con un fundido.
settings-animations-launcher = Lanzador
settings-animations-launcher-hint = La tarjeta baja y crece un poco al abrir; el fondo se oscurece de a poco.
settings-animations-wallpaper-picker = Visor de fondos
settings-animations-wallpaper-picker-hint = Entra con un fundido y un leve deslizamiento.
settings-animations-notifications = Notificaciones
settings-animations-notifications-hint = Cada tarjeta nueva entra deslizándose desde el borde; las demás se acomodan.
settings-animations-notifications-demo-title = Así entra una tarjeta
settings-animations-notifications-demo-body = Una notificación de prueba.
settings-animations-polkit = Pedido de autorización
settings-animations-polkit-hint = El diálogo de contraseña (polkit) entra con un fundido y se achica al cerrarse.
settings-animations-welcome = Bienvenida
settings-animations-welcome-hint = La guía del primer inicio: cada página entra con un fundido y un deslizamiento.
settings-animations-section-ideas = Se pueden agregar
settings-animations-idea-tabs = Cambio de pestaña
settings-animations-idea-tabs-hint = Un fundido corto al pasar de una pestaña a otra en el lanzador y en los ajustes.
settings-animations-idea-rows = Filas que aparecen y se van
settings-animations-idea-rows-hint = Las redes, dispositivos y eventos que entran o salen de una lista se deslizan en vez de saltar.
settings-animations-idea-workspace = Espacio de trabajo activo
settings-animations-idea-workspace-hint = La pastilla de color se desliza de un espacio al siguiente.
settings-animations-idea-notifications-exit = Salida de las notificaciones
settings-animations-idea-notifications-exit-hint = Las tarjetas se van deslizándose hacia el borde en vez de desaparecer.
settings-animations-idea-bar-startup = La barra al arrancar
settings-animations-idea-bar-startup-hint = Sube desde el borde de la pantalla cuando se inicia la sesión.
settings-animations-idea-theme-change = Cambio de tema
settings-animations-idea-theme-change-hint = Los colores pasan de uno a otro en un fundido al cambiar de tema o de fondo.

## Palabras de la búsqueda
## Otras palabras que también encuentran cada ajuste (SearchIndex.js, campo `words`). Se buscan en
## todos los idiomas a la vez, así que no hace falta repetir el nombre del ajuste.

# @dynamic
settings-search-bar-style = pestaña franja notch fill barra
# @dynamic
settings-search-bar-position = abajo arriba izquierda derecha borde lugar barra
# @dynamic
settings-search-bar-height = alto ancho tamaño altura barra
# @dynamic
settings-search-bar-width = ancho porcentaje barra
# @dynamic
settings-search-bar-layout = mover arrastrar reordenar inicio centro fin ocultar ocultos reloj bandeja pastillas teclado
# @dynamic
settings-search-theme-name = colores paleta nord gruvbox catppuccin tokyo rose-pine claro oscuro
# @dynamic
settings-search-theme-auto = matugen automático wallpaper material you
# @dynamic
settings-search-theme-mode = modo dark light tema
# @dynamic
settings-search-theme-scheme = vibrant tonal-spot expressive fidelity matugen vivos
# @dynamic
settings-search-theme-radius = radio radius redondeo borde ventanas niri esquinas
# @dynamic
settings-search-theme-font = fuente font tipografía texto letra
# @dynamic
settings-search-theme-color-base = color base
# @dynamic
settings-search-theme-color-surface = color
# @dynamic
settings-search-theme-color-accent = color accent
# @dynamic
settings-search-theme-color-text = color
# @dynamic
settings-search-theme-color-dim = color dim
# @dynamic
settings-search-theme-color-danger = color rojo error danger
# @dynamic
settings-search-wallpaper-enabled = wallpaper imagen activar
# @dynamic
settings-search-wallpaper-video-on-battery = pausa pausar energía video animado laptop gif
# @dynamic
settings-search-wallpaper-pick = visor miniaturas anterior siguiente al azar wallpaper
# @dynamic
settings-search-wallpaper-dir = directorio wallpapers imágenes
# @dynamic
settings-search-wallpaper-fit = llenar entera estirar centrada fit fill
# @dynamic
settings-search-wallpaper-interval = automático solo minutos slideshow presentación rotar intervalo wallpaper
# @dynamic
settings-search-wallpaper-order = azar aleatorio secuencial presentación wallpaper
# @dynamic
settings-search-wallpaper-monitors = pantalla monitor propio distinto wallpaper
# @dynamic
settings-search-launcher-terminal = kitty foot alacritty comando aplicaciones
# @dynamic
settings-search-launcher-results = cantidad lista
# @dynamic
settings-search-launcher-files = archivos carpetas búsqueda
# @dynamic
settings-search-launcher-files-roots = archivos raíces rutas directorios
# @dynamic
settings-search-notifications-position = posición arriba abajo izquierda derecha notificaciones
# @dynamic
settings-search-notifications-monitors = pantallas enfocado todos notificaciones
# @dynamic
settings-search-notifications-group = grupos tarjetas notificaciones
# @dynamic
settings-search-notifications-timeout = segundos tiempo notificaciones
# @dynamic
settings-search-notifications-max-visible = cantidad visibles notificaciones
# @dynamic
settings-search-notifications-history = guardadas notificaciones
# @dynamic
settings-search-notifications-sound = audio avisos notificaciones
# @dynamic
settings-search-notifications-sound-volume = audio avisos notificaciones
# @dynamic
settings-search-notifications-default-sound = audio avisos notificaciones message-new-instant
# @dynamic
settings-search-foodies-enabled = mascotas agentes robotín ia claude codex mostrar
# @dynamic
settings-search-foodies-connect-agents = claude opencode hooks plugin automático agentes
# @dynamic
settings-search-foodies-dock = dock esquina flotando mascotas pantalla
# @dynamic
settings-search-foodies-corner = posición arriba abajo izquierda derecha dock mascotas
# @dynamic
settings-search-foodies-size = tamaño grande chico píxeles mascotas
# @dynamic
settings-search-foodies-bar = barra panel agentes mini mascotas resumen
# @dynamic
settings-search-animations-enabled = transiciones movimiento efectos fundido desactivar apagar
# @dynamic
settings-search-animations-speed = rápido lento duración transiciones porcentaje
# @dynamic
settings-search-animations-menus = calendario wifi bluetooth música popup menú pastilla transición
# @dynamic
settings-search-animations-launcher = aplicaciones abrir transición
# @dynamic
settings-search-animations-wallpaper-picker = wallpaper miniaturas transición
# @dynamic
settings-search-animations-notifications = tarjetas avisos entrada transición
# @dynamic
settings-search-animations-welcome = guía inicio tutorial primer inicio get started transición
# @dynamic
settings-search-animations-polkit = polkit contraseña diálogo permiso transición
# @dynamic
settings-search-animations-idea-tabs = ideas pronto futuro fundido lanzador ajustes
# @dynamic
settings-search-animations-idea-rows = ideas pronto futuro listas redes dispositivos eventos
# @dynamic
settings-search-animations-idea-workspace = ideas pronto futuro workspaces pastilla deslizar
# @dynamic
settings-search-animations-idea-notifications-exit = ideas pronto futuro tarjetas salir
# @dynamic
settings-search-animations-idea-bar-startup = ideas pronto futuro inicio sesión subir
# @dynamic
settings-search-animations-idea-theme-change = ideas pronto futuro colores fundido fondo
# @dynamic
settings-search-system-language = language locale inglés español english spanish traducción sistema
# @dynamic
settings-search-system-osd = osd volumen brillo
# @dynamic
settings-search-system-osd-position = osd arriba abajo posición
# @dynamic
settings-search-system-osd-timeout = osd milisegundos
# @dynamic
settings-search-system-tray = tray íconos aplicaciones
# @dynamic
settings-search-system-week-start = lunes domingo calendario
# @dynamic
settings-search-system-week-numbers = calendario iso
# @dynamic
settings-search-system-remind = recordatorio notificación minutos eventos agenda calendario
# @dynamic
settings-search-system-ics = eventos agenda khal vdirsyncer thunderbird google calendario
# @dynamic
settings-search-system-stats = cpu memoria recursos pastillas
# @dynamic
settings-search-system-stats-warn = cpu memoria porcentaje rojo recursos
