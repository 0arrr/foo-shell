# Configuración

Archivo: `~/.config/foo/config.json` (o `$XDG_CONFIG_HOME/foo/config.json`; `FOO_CONFIG` usa otra ruta). Si no existe, rigen los valores por defecto. El archivo puede tener solo las claves que querés cambiar.

```sh
foo config                      # muestra todo (--json para scripts)
foo config get bar.style
foo config set bar.style fill   # valida y guarda; la barra se actualiza sola
foo config path
```

Un valor inválido o una clave desconocida no escribe nada y sale con código 2.

## Claves

| Clave | Tipo | Por defecto | Significado |
|---|---|---|---|
| `bar.enabled` | `true` \| `false` | `true` | Si se muestra la barra. Apagada no hay ninguna (ni la del diseño ni la de antes) y no reserva lugar. En Ajustes › Barra, «Mostrar la barra». [ADR 0037](adr/0037-bar-toggle-and-edges.md). |
| `bar.style` | `"modular"` \| `"solid"` \| `"fill"` \| `"notch"` | `"modular"` | Estilo de la barra. `modular` y `solid` son la barra del diseño ([bar.md](bar.md)): cápsulas sueltas, o sobre una franja. `fill` y `notch` son las de antes, con los módulos de `bar.layout` (ver abajo). |
| `bar.position` | `"bottom"` \| `"top"` \| `"left"` \| `"right"` | `"top"` | Borde de la pantalla donde va la barra, también la del diseño: abajo, espejada; a un costado, con las cápsulas apiladas y solo íconos ([bar.md](bar.md), [ADR 0037](adr/0037-bar-toggle-and-edges.md)). |
| `bar.island` | `true` \| `false` | `false` | En la barra del diseño: todo adentro del notch («isla») en vez de cápsulas a los costados. El botón de las tres cápsulas lo cambia. |
| `bar.height` | número, 24 a 80 | `40` | Grosor de la barra en píxeles lógicos: su alto arriba o abajo, su ancho en un costado. Se llama `height` por compatibilidad. |
| `bar.width` | número, 10 a 100 | `34` | Largo en % del borde de la pantalla. Solo cuenta en `notch`. |

### Módulos de la barra

Solo en los estilos de antes (`fill` y `notch`). `bar.layout` dice qué módulos van en cada parte de la barra y en qué orden. Se cambia arrastrando en la ventana de ajustes ([settings.md](settings.md)) o con `foo bar` (que con la barra del diseño edita `bar.modules`: [bar.md](bar.md)).

| Clave | Tipo | Por defecto | Significado |
|---|---|---|---|
| `bar.layout.start` | lista de módulos | `["launcher", "workspaces", "title"]` | La parte de la izquierda (arriba, en una barra vertical). |
| `bar.layout.center` | lista de módulos | `["clock"]` | El centro. Si no entra sin pisar a las otras dos partes, sus módulos pasan a continuación del inicio. |
| `bar.layout.end` | lista de módulos | `["foodies", "tray", "notifications", "media", "cpu", "memory", "network", "wifi", "bluetooth", "volume", "battery", "settings", "status"]` | La derecha (abajo, en una barra vertical). |

Los módulos son: `launcher`, `workspaces`, `title`, `clock`, `foodies`, `tray`, `notifications`, `media`, `cpu`, `memory`, `network`, `wifi`, `bluetooth`, `volume`, `battery`, `settings` y `status`. Cada uno va en un solo lugar; uno que no está en ninguna lista queda **oculto**. Un módulo sin nada para mostrar (la batería en una PC) no ocupa lugar. Ejemplo: `foo config set bar.layout.start '["launcher","clock"]'`. El módulo `foodies` se llamaba `companion`: un diseño guardado con el nombre viejo se lee con el nuevo.

### Lanzador

| Clave | Tipo | Por defecto | Significado |
|---|---|---|---|
| `launcher.terminal` | texto | `""` | Terminal para las aplicaciones que lo piden. Vacío: `$TERMINAL` y, si no, el primero instalado. Un solo programa (`kitty`) corre con `-e`; con varias palabras (`foot -a foo -e`) se usa tal cual como prefijo. |
| `launcher.results` | número, 3 a 60 | `8` | Cuántos resultados muestra. |
| `launcher.tab` | `apps` \| `emoji` \| `packages` \| `clipboard` (\| `windows` \| `files` con `extras`) | `apps` | La pestaña con la que se abre la primera vez. |
| `launcher.emoji` | `copy` \| `type` | `copy` | Qué hace Enter sobre un emoji: copiarlo, o copiarlo y escribirlo en la ventana de antes (con `wtype`). |
| `launcher.packages.aur` | `true` \| `false` | `true` | Buscar paquetes también en el AUR (con `yay` o `paru`). |
| `launcher.packages.flatpak` | `true` \| `false` | `true` | Buscar paquetes también en Flatpak. |
| `launcher.packages.min_chars` | número, 1 a 5 | `2` | Cuántas letras hacen falta para buscar paquetes. |
| `launcher.clipboard` | `true` \| `false` | `true` | La pestaña Portapapeles (el historial de `cliphist`, si está instalado). |
| `launcher.extras` | `true` \| `false` | `false` | Lo que foo tiene y el diseño no: las pestañas Ventanas y Archivos, los prefijos `w ` `f ` `e ` `p ` y `>`, los íconos de las aplicaciones y la información de un paquete instalado ([launcher.md](launcher.md)). |
| `launcher.files.enabled` | `true` \| `false` | `true` | Apagarlo desactiva la búsqueda de archivos: no se recorre ninguna carpeta. |
| `launcher.files.roots` | lista de rutas | `[]` | Carpetas donde buscar archivos. Vacío: la carpeta del usuario. `~` al principio vale por esa carpeta. Se cambia con JSON: `foo config set launcher.files.roots '["~/Documentos", "/mnt/datos"]'`. |

### Foodies

Los foodies muestran qué hace cada agente de IA: uno por agente, con las crías de sus subagentes (ver [agents.md](agents.md)). Cuándo se duerme cada uno lo decide `food`, no la configuración.

| Clave | Tipo | Por defecto | Significado |
|---|---|---|---|
| `foodies.enabled` | `true` \| `false` | `true` | Apagarlo esconde a todos los foodies. `food` guarda el estado de los agentes igual. |
| `foodies.dock` | `true` \| `false` | `true` | Los foodies parados en una esquina de la pantalla, sobre el dock (y sobre la barra si está en ese borde), con un globo al cambiar de estado. Solo se ven si hay algún agente. |
| `foodies.corner` | `"top-left"` \| `"top-right"` \| `"bottom-left"` \| `"bottom-right"` | `"bottom-right"` | La esquina de los foodies del dock. |
| `foodies.size` | número, 48 a 160 | `96` | Tamaño de un foodie del dock, en píxeles lógicos. Las crías miden el 72 %. Cambia en vivo. |
| `foodies.bar` | `true` \| `false` | `true` | Los mini-foodies en la barra (el módulo `foodies`) y el panel de agentes que abren con un clic. |
| `foodies.connect_agents` | `true` \| `false` | `true` | Al arrancar, `food` conecta con los foodies los agentes que ya se usan (tienen su carpeta de configuración): agrega los hooks a `~/.claude/settings.json` (con copia en `settings.json.foo-backup`) y enlaza el plugin en `~/.config/opencode/plugins/`. No pisa un `foo-agent.js` propio. En `false` no toca nada; lo ya conectado no se quita. |
| `foodies.extras` | `true` \| `false` | `false` | Lo que foo tiene y el artboard de los foodies no ([ADR 0020](adr/0020-foodies-from-design.md)): Robotín durmiendo en la barra cuando no hay agentes (sin el resumen), el aviso «Ningún agente trabajando» en el panel y las horas en «hace cuánto» (sin esto, minutos). |

Una configuración vieja con `companion` (la mascota de antes) se sigue leyendo: `enabled`, `corner` y `connect_agents` pasan a `foodies`, lo demás (`mode`, `scale`, `skin`, `sleep_after`) se ignora, y al guardar queda como `foodies`.

### Notificaciones

| Clave | Tipo | Por defecto | Significado |
|---|---|---|---|
| `notifications.position` | `"top-left"` \| `"top-center"` \| `"top-right"` \| `"bottom-left"` \| `"bottom-right"` | `"top-right"` | Dónde se apilan las tarjetas: una esquina o arriba al centro. `foo notify list --json` la trae como `position`. |
| `notifications.timeout` | número, 1 a 120 | `7` | Segundos que se muestra una tarjeta normal. Las de urgencia baja duran 6/10 de eso; las críticas no vencen solas. |
| `notifications.max_visible` | número, 1 a 8 | `4` | Cuántas tarjetas se ven a la vez; la más vieja pasa al historial. |
| `notifications.history` | número, 10 a 500 | `100` | Cuántas notificaciones guarda el historial. |
| `notifications.monitors` | `"focused"` \| `"all"` | `"focused"` | En qué monitores se muestran las tarjetas: solo en el enfocado o en todos. |
| `notifications.sound` | `true` \| `false` | `true` | Suena el sonido que pide una notificación (necesita `pw-play`, `paplay` o `canberra-gtk-play`). |
| `notifications.sound_volume` | número, 0 a 100 | `100` | Volumen de esos sonidos (propio: no cambia el volumen del sistema). |
| `notifications.default_sound` | nombre de un sonido del tema | `""` | Sonido para las notificaciones que no piden ninguno (las de urgencia baja no suenan). Vacío: ninguno. |
| `notifications.group` | `true` \| `false` | `false` | Agrupar en pantalla las tarjetas de una misma aplicación: se ve la más nueva y «y N más». Apagado por defecto: el diseño no agrupa. |
| `notifications.critical_in_dnd` | `true` \| `false` | `true` | Con «no molestar», las notificaciones críticas (batería baja...) se muestran igual. Apagado, van directo al historial como las demás. |
| `notifications.muted_apps` | lista de nombres | `[]` | Aplicaciones silenciadas (por su nombre o su `.desktop`, sin distinguir mayúsculas; hasta 200, de hasta 128 caracteres): lo que mandan va directo al historial, sin tarjeta ni sonido, aunque sea crítico. Se cambia con `foo notify mute\|unmute <aplicación>`. |

Ver [notifications.md](notifications.md). Los cambios valen desde la notificación siguiente.

### Animaciones

Las transiciones de la interfaz (se cambian en Ajustes › Animaciones).

| Clave | Tipo | Por defecto | Significado |
|---|---|---|---|
| `animations.enabled` | `true` \| `false` | `true` | Interruptor general. Apagadas, todo aparece y desaparece de golpe. |
| `animations.speed` | 50 a 200 | `100` | Qué tan rápidas, en porcentaje (200 es el doble de rápido). |
| `animations.menus` | `true` \| `false` | `true` | Los menús de la barra (calendario, Wi-Fi, Bluetooth, música...). |
| `animations.launcher` | `true` \| `false` | `true` | El lanzador. |
| `animations.wallpaper_picker` | `true` \| `false` | `true` | El visor de fondos. |
| `animations.notifications` | `true` \| `false` | `true` | Las tarjetas de notificación: entran desde el borde y, al irse, vuelven hacia él y se achican. |
| `animations.polkit` | `true` \| `false` | `true` | El diálogo de autorización. |
| `animations.welcome` | `true` \| `false` | `true` | La bienvenida del primer inicio (apagada, las páginas cambian de golpe). |
| `animations.tabs` | `true` \| `false` | `true` | El cambio de pestaña en el lanzador y de página en los ajustes: un fundido corto. |
| `animations.lists` | `true` \| `false` | `true` | Las filas que entran o salen de una lista (redes, dispositivos Bluetooth, eventos del día) crecen o se achican en vez de saltar. |
| `animations.bar` | `true` \| `false` | `true` | La barra al arrancar: sube desde su borde. |
| `animations.theme` | `true` \| `false` | `true` | El cambio de tema o de fondo: los colores se funden. |
| `animations.workspace` | `slide` \| `pop` \| `explode` \| `off` | `explode` | El cambio de workspace en la barra: la pastilla viaja estirándose (`slide`), el nuevo aparece con un rebote (`pop`), el que se deja estalla en chispas (`explode`) o cambia de golpe (`off`). |

### Bandeja del sistema

| Clave | Tipo | Por defecto | Significado |
|---|---|---|---|
| `tray.enabled` | `true` \| `false` | `true` | Apagarla no muestra ningún ícono de bandeja en la barra (por ejemplo, si ya usás otra). Las aplicaciones siguen funcionando. Ver [tray.md](tray.md). |

### OSD

El cartel que aparece un instante al cambiar el volumen o el brillo (ver [system.md](system.md#osd)).

| Clave | Tipo | Por defecto | Significado |
|---|---|---|---|
| `osd.enabled` | `true` \| `false` | `true` | Apagarlo no muestra ningún cartel (volumen, brillo, micrófono, teclado y Bloq Mayús); se cambian igual. |
| `osd.position` | `"top"` \| `"bottom"` | `"bottom"` | Borde donde va, centrado, a 84 px del borde (como en el diseño). |
| `osd.timeout` | número, 500 a 5000 | `1500` | Milisegundos que se queda a la vista después del último cambio. |
| `power.countdown` | número, 3 a 30 | `10` | Segundos de la cuenta regresiva del menú de energía antes de hibernar, cerrar sesión, reiniciar o apagar ([power.md](power.md)). |
| `power.confirm.hibernate` · `power.confirm.logout` · `power.confirm.reboot` · `power.confirm.poweroff` | `true` \| `false` | `true` | Si el menú de energía pide confirmación (con la cuenta regresiva) antes de esa acción. Apagada, se hace apenas se elige. |

### Dock, bloqueo e inactividad

Las lee la UI ([dock.md](dock.md), [lock.md](lock.md)); se cambian en Ajustes › Dock y Ajustes › Bloqueo.

| Clave | Tipo | Por defecto | Significado |
|---|---|---|---|
| `dock.enabled` | `true` \| `false` | `true` | Muestra el dock abajo, en cada monitor. |
| `dock.autohide` | `true` \| `false` | `false` | Se esconde hacia abajo y vuelve al llevar el mouse al borde. |
| `dock.exclusive` | `true` \| `false` | `false` | Reserva su lugar: las ventanas no lo tapan (no vale con `autohide`). |
| `dock.running` | `true` \| `false` | `true` | Muestra también las aplicaciones abiertas que no están fijadas. |
| `dock.size` | número, 32 a 72 | `48` | El lado de los íconos, en píxeles. |
| `dock.pinned` | lista de ids de `.desktop` | `[]` | Las fijadas, en orden (`foo dock pin <app>` / `unpin`). |
| `lock.theme` | `true` \| `false` | `true` | La pantalla de bloqueo con las manchas de color del tema. |
| `lock.blur` | `true` \| `false` | `true` | Con el fondo de pantalla desenfocado (si foo dibuja el fondo). |
| `lock.before_sleep` | `true` \| `false` | `true` | Bloquear antes de suspender (food demora la suspensión hasta que el bloqueo está puesto, 3 s como mucho). |
| `idle.dim` · `idle.lock` · `idle.off` · `idle.suspend` | número de minutos, 0 a 60 (0 es nunca) | `4` · `5` · `10` · `30` | Sin usar la computadora: atenuar la pantalla, bloquear, apagar los monitores y suspender. |
| `idle.media_inhibit` | `true` \| `false` | `true` | No suspender mientras suena algo (un reproductor MPRIS en «playing»). |

### Clima

El clima de [Open-Meteo](https://open-meteo.com), sin clave ni cuenta ([weather.md](weather.md), [ADR 0012](adr/0013-settings-core-data.md)). **Apagado por defecto:** hasta que se enciende no se manda nada. Lo único que sale de la máquina son las coordenadas de la ciudad (y el texto que buscás con `foo weather search`).

| Clave | Tipo | Por defecto | Significado |
|---|---|---|---|
| `weather.enabled` | `true` \| `false` | `false` | `food` pide el clima y lo pone en el estado del sistema (`system.weather`). |
| `weather.city` | texto, hasta 200 caracteres | `""` | El nombre que se muestra. `foo weather set-city <texto>` lo completa junto con las coordenadas. |
| `weather.latitude` · `weather.longitude` | número (−90 a 90, −180 a 180) o `null` | `null` | Las coordenadas que se le mandan a Open-Meteo. Sin ellas no se pide nada. |
| `weather.units` | `"celsius"` \| `"fahrenheit"` | `"celsius"` | En qué vienen las temperaturas. |
| `weather.refresh_minutes` | número, 10 a 1440 | `30` | Cada cuántos minutos se vuelve a pedir. |

### Calendario y recursos

El calendario se abre con un clic en el reloj de la barra y las pastillas de CPU y memoria muestran el uso del equipo (ver [calendar.md](calendar.md)).

| Clave | Tipo | Por defecto | Significado |
|---|---|---|---|
| `calendar.week_start` | `"monday"` \| `"sunday"` | `"monday"` | Con qué día empieza la semana. |
| `calendar.week_numbers` | `true` \| `false` | `false` | Muestra el número de semana ISO a la izquierda de cada fila. |
| `calendar.ics` | lista de rutas | `[]` | Archivos `.ics` y carpetas con `.ics` de donde leer eventos (`~` vale por tu carpeta; se leen, no se tocan). |
| `calendar.remind_minutes` | número, 0 a 120 | `10` | Cuántos minutos antes de un evento con hora llega la notificación. 0: no avisa. |
| `stats.enabled` | `true` \| `false` | `true` | Muestra las pastillas de CPU y memoria. Apagado, no se mide nada. |
| `stats.warn` | número, 50 a 100 | `90` | Desde qué porcentaje la pastilla se pone en alerta. |

### Idioma

El idioma de la interfaz de la shell (barra, menús, ajustes, lanzador). Se cambia en Ajustes › Sistema o con `foo config set language en`. Por ahora hay español e inglés.

| Clave | Tipo | Por defecto | Significado |
|---|---|---|---|
| `language` | `"auto"` \| `"es"` \| `"en"` | `"auto"` | Idioma de la interfaz. `auto`: el del sistema (`LANGUAGE`, `LC_ALL`, `LC_MESSAGES` o `LANG`): español si empieza con `es`, inglés en cualquier otro caso. |

### Tema

Los colores de toda la UI (ver [themes.md](themes.md)). Se manejan con `foo theme`.

| Clave | Tipo | Por defecto | Significado |
|---|---|---|---|
| `theme.name` | texto | `"foo-green"` | El tema: uno de los que vienen con foo o un archivo propio de `~/.config/foo/themes/`. Si no existe se usa `foo-green` (el verde, [ADR 0024](adr/0024-green-by-default.md)). |
| `theme.style` | `"material"` \| `"glass"` \| `"pixel"` | `"material"` | El estilo visual de toda la UI, aparte de los colores: Material 3, vidrio (paneles translúcidos con lo de atrás desenfocado por niri) o pixel art (esquinas rectas, bordes y sombras duras, letra de píxeles). También en Ajustes › Tema › Estilo y con `foo theme style`. [ADR 0045](adr/0045-glass-and-pixel-styles.md). |
| `theme.auto` | `true` \| `false` | `false` | Sacar los colores del fondo de pantalla (con `matugen`) en vez de usar `theme.name`. |
| `theme.mode` | `"dark"` \| `"light"` \| `"auto"` | `"dark"` | Claro u oscuro para los colores del fondo. `auto`: según qué tan clara es la imagen. |
| `theme.font` | texto | `"Roboto Flex"` | La tipografía de la UI: el nombre de una familia instalada (si no está: Roboto Flex, Roboto o la sans-serif del sistema). |
| `theme.mono_font` | texto | `""` | La tipografía monoespaciada, la de las terminales y el código: el nombre de una familia instalada. Vacío: foo no opina y cada app sigue con la suya. Elegida, va a kitty (`font_family`) y a neovim (`guifont`, ver [themes.md](themes.md#tipografía-de-terminal-y-código)). La UI no la usa: es `theme.font`. También en Ajustes › Tema y con `foo theme mono-font`. |
| `theme.apps` | booleano | `true` | Escribir los colores también para otras apps (niri, Zen Browser, GTK, Qt y las terminales, ver [themes.md](themes.md#otras-apps)). Es el interruptor «Aplicar a GTK, Qt y terminal» de Ajustes › Temas. Apagado, foo no toca nada fuera de su carpeta y no escribe ninguno de `theme.targets`. |
| `theme.targets.gtk` | booleano | `true` | GTK 3 y 4 (libadwaita): escribe `~/.config/gtk-3.0/foo.css` y `~/.config/gtk-4.0/foo.css`. |
| `theme.targets.qt` | booleano | `true` | Qt 5 y 6: escribe el esquema `foo` de qt5ct y qt6ct (`~/.config/qt5ct/colors/foo.conf`, `~/.config/qt6ct/colors/foo.conf`). |
| `theme.targets.kitty` | booleano | `true` | Kitty: escribe `~/.config/kitty/foo-theme.conf` y recarga las kitty abiertas. |
| `theme.targets.foot` | booleano | `false` | Foot: escribe `~/.config/foot/foo-theme.ini`. |
| `theme.targets.nvim` | booleano | `true` | Neovim: escribe `~/.config/foo/export/nvim.lua` con la tipografía monoespaciada para sus interfaces gráficas (Neovide, nvim-qt). Es un archivo de la carpeta de foo: no toca tu configuración de neovim hasta que lo cargás. |
| `theme.targets.borders` | booleano | `true` | El borde de 1 px de la ventana activa en niri, con el color primario. Apagado, `niri.kdl` sigue con la separación y las esquinas pero no dice nada de bordes (quedan los de tu configuración de niri). |
| `theme.radius` | entero | `12` | El redondeo de las esquinas de las ventanas de niri, en píxeles (0 a 32; 0 las deja rectas). También en Ajustes › Tema › Ventanas y con `foo theme radius <px>`. |
| `theme.scheme` | texto | `"tonal-spot"` | El esquema de `matugen`: `tonal-spot`, `content`, `expressive`, `fidelity`, `fruit-salad`, `monochrome`, `neutral`, `rainbow`, `vibrant` o `smart`. |
| `theme.base`, `theme.surface`, `theme.accent`, `theme.text`, `theme.dim`, `theme.danger` | `#rrggbb` o `""` | `""` | Pisan un color del tema. Vacío: el del tema. |

### Fondo de pantalla

El fondo que dibuja foo (ver [wallpaper.md](wallpaper.md)). Se maneja con `foo wallpaper`.

| Clave | Tipo | Por defecto | Significado |
|---|---|---|---|
| `wallpaper.enabled` | `true` \| `false` | `true` | foo dibuja el fondo; sin imagen, las luces de la bienvenida ([ADR 0023](adr/0023-welcome-wallpaper-by-default.md)). Apagado, no dibuja nada (sirve si ya usás `swww`, `swaybg`...). |
| `wallpaper.image` | ruta | `""` | La imagen actual. |
| `wallpaper.dir` | ruta | `""` | La carpeta de donde salen `next`, `previous` y `random`. |
| `wallpaper.fit` | `"fill"` \| `"fit"` \| `"stretch"` \| `"center"` | `"fill"` | Cómo se acomoda: llena recortando, entra entera con franjas, deforma, o tamaño original centrada. |
| `wallpaper.monitors` | objeto monitor → ruta | `{}` | Un fondo propio para algunos monitores (`{"DP-4": "/ruta/a.png"}`); los que no están usan `wallpaper.image`. Se maneja con `foo wallpaper … --monitor`. |
| `wallpaper.favorites` | lista de rutas | `[]` | Los fondos favoritos (hasta 500): el visor los marca con ★ y los filtra. Se maneja con `foo wallpaper favorite`. |
| `wallpaper.video_on_battery` | `true` \| `false` | `false` | Un video de fondo sigue reproduciéndose con la computadora a batería. Apagado, se pausa mientras no esté enchufada. |
| `wallpaper.interval` | número, 0 a 1440 | `0` | Cada cuántos minutos cambia el fondo solo (lo hace `food`). 0: no cambia solo. |
| `wallpaper.order` | `"sequential"` \| `"random"` | `"sequential"` | En qué orden cambia solo: uno tras otro (por nombre) o al azar. |

### Luz nocturna

La pantalla más cálida de noche (Ajustes › Pantalla). La aplica `food`, que mantiene corriendo la primera herramienta instalada: `wlsunset`, `gammastep` o (solo en Hyprland) `hyprsunset`. Se maneja con `foo night`; detalles en [display.md](display.md).

| Clave | Tipo | Por defecto | Significado |
|---|---|---|---|
| `night.enabled` | `true` \| `false` | `false` | Encendida. |
| `night.temperature` | número, 2500 a 6500 | `4500` | Temperatura de noche, en kelvin (6500: sin cambio). |
| `night.auto` | `true` \| `false` | `false` | Automática: se enciende al atardecer y se apaga al amanecer (además de `enabled`). Sin ubicación, de 19:00 a 7:00. |
| `night.latitude`, `night.longitude` | número o `null` | `null` | Dónde estás, para el atardecer (−90 a 90 y −180 a 180). Si falta alguna, se usan `weather.latitude` y `weather.longitude`. `foo config set night.latitude -34.6`; `null` la borra. |

### Estilos de la barra

- **`notch`**: pestaña centrada sobre el borde, como la de Taurus. Las esquinas del lado de adentro quedan redondeadas y, en la base, los costados se abren en arco hacia afuera, con las puntas siguiendo el borde de la pantalla.
- **`fill`**: franja a lo largo de todo el borde. En los extremos se abre un arco contra los bordes vecinos de la pantalla, así la zona de ventanas queda con las esquinas redondeadas.

### Posiciones

Los dos estilos funcionan en los cuatro bordes. Arriba y abajo, los workspaces y el título van a la izquierda, la hora al centro y el estado de `food` a la derecha. En los costados el orden es el mismo, de arriba hacia abajo: workspaces, hora en dos líneas y el estado de `food` con el texto girado.

El título de la ventana enfocada solo se muestra en barras horizontales de 700 px o más de largo.

### Nombres de workspace largos

- **Horizontal:** la pastilla crece con el nombre hasta 150 px; si es más largo se corta con `…`.
- **Vertical:** la pastilla tiene un ancho fijo (el grosor de la barra menos 14 px). Si el nombre no entra, se abrevia con las iniciales de sus palabras (`navegador-web` → `nw`) o con las dos primeras letras (`mensajeria` → `me`).
- En los dos casos, al dejar el puntero 350 ms sobre una pastilla recortada aparece un cartelito con el nombre completo y la cantidad de ventanas. El clic enfoca el workspace igual.
