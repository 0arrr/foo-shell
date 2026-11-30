# Configuración

Archivo: `~/.config/foo/config.json` (o `$XDG_CONFIG_HOME/foo/config.json`; `FOO_CONFIG` usa otra ruta). Si no existe, rigen los valores por defecto. El archivo puede tener solo las claves que querés cambiar. Decisión: [ADR 0006](adr/0006-configuracion-de-foo.md).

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
| `bar.style` | `"fill"` \| `"notch"` | `"notch"` | Estilo de la barra (ver abajo). |
| `bar.position` | `"bottom"` \| `"top"` \| `"left"` \| `"right"` | `"bottom"` | Borde de la pantalla donde va la barra. |
| `bar.height` | número, 24 a 80 | `40` | Grosor de la barra en píxeles lógicos: su alto arriba o abajo, su ancho en un costado. Se llama `height` por compatibilidad. |
| `bar.width` | número, 10 a 100 | `34` | Largo en % del borde de la pantalla. Solo cuenta en `notch`. |

### Módulos de la barra

`bar.layout` dice qué módulos van en cada parte de la barra y en qué orden. Se cambia arrastrando en la ventana de ajustes ([settings.md](settings.md)) o con `foo bar`.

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
| `launcher.results` | número, 3 a 15 | `8` | Cuántos resultados muestra. |
| `launcher.files.enabled` | `true` \| `false` | `true` | Apagarlo desactiva la búsqueda de archivos: no se recorre ninguna carpeta. |
| `launcher.files.roots` | lista de rutas | `[]` | Carpetas donde buscar archivos. Vacío: la carpeta del usuario. `~` al principio vale por esa carpeta. Se cambia con JSON: `foo config set launcher.files.roots '["~/Documentos", "/mnt/datos"]'`. |

### Foodies

Los foodies muestran qué hace cada agente de IA: uno por agente, con las crías de sus subagentes (ver [agents.md](agents.md)). Cuándo se duerme cada uno lo decide `food`, no la configuración.

| Clave | Tipo | Por defecto | Significado |
|---|---|---|---|
| `foodies.enabled` | `true` \| `false` | `true` | Apagarlo esconde a todos los foodies. `food` guarda el estado de los agentes igual. |
| `foodies.dock` | `true` \| `false` | `true` | Los foodies parados en una esquina de la pantalla, sobre el dock (y sobre la barra si está en ese borde), con un globo al cambiar de estado. Solo se ven si hay algún agente. |
| `foodies.corner` | `"top-left"` \| `"top-right"` \| `"bottom-left"` \| `"bottom-right"` | `"bottom-right"` | La esquina de los foodies del dock. |
| `foodies.size` | número, 48 a 160 | `96` | Tamaño de un foodie del dock, en píxeles lógicos. Las crías miden el 72 %. |
| `foodies.bar` | `true` \| `false` | `true` | Los mini-foodies en la barra (el módulo `foodies`) y el panel de agentes que abren con un clic. |
| `foodies.connect_agents` | `true` \| `false` | `true` | Al arrancar, `food` conecta con los foodies los agentes que ya se usan (tienen su carpeta de configuración): agrega los hooks a `~/.claude/settings.json` (con copia en `settings.json.foo-backup`) y enlaza el plugin en `~/.config/opencode/plugins/`. No pisa un `foo-agent.js` propio. En `false` no toca nada; lo ya conectado no se quita. |

Una configuración de Fu con `companion` (la de Fugy) se sigue leyendo: `enabled`, `corner` y `connect_agents` pasan a `foodies`, lo demás (`mode`, `scale`, `skin`, `sleep_after`) se ignora, y al guardar queda como `foodies`.

### Notificaciones

| Clave | Tipo | Por defecto | Significado |
|---|---|---|---|
| `notifications.position` | `"top-left"` \| `"top-right"` \| `"bottom-left"` \| `"bottom-right"` | `"top-right"` | Esquina donde se apilan las tarjetas. |
| `notifications.timeout` | número, 1 a 120 | `7` | Segundos que se muestra una tarjeta normal. Las de urgencia baja duran 6/10 de eso; las críticas no vencen solas. |
| `notifications.max_visible` | número, 1 a 8 | `4` | Cuántas tarjetas se ven a la vez; la más vieja pasa al historial. |
| `notifications.history` | número, 10 a 500 | `100` | Cuántas notificaciones guarda el historial. |
| `notifications.monitors` | `"focused"` \| `"all"` | `"focused"` | En qué monitores se muestran las tarjetas: solo en el enfocado o en todos. |
| `notifications.sound` | `true` \| `false` | `true` | Suena el sonido que pide una notificación (necesita `pw-play`, `paplay` o `canberra-gtk-play`). |
| `notifications.sound_volume` | número, 0 a 100 | `100` | Volumen de esos sonidos (propio: no cambia el volumen del sistema). |
| `notifications.default_sound` | nombre de un sonido del tema | `""` | Sonido para las notificaciones que no piden ninguno (las de urgencia baja no suenan). Vacío: ninguno. |
| `notifications.group` | `true` \| `false` | `true` | Agrupar en pantalla las tarjetas de una misma aplicación: se ve la más nueva y «N más». |

Ver [notifications.md](notifications.md). Los cambios valen desde la notificación siguiente.

### Animaciones

Las transiciones de la interfaz (se cambian en Ajustes › Animaciones, [ADR 0041](adr/0041-animaciones.md)).

| Clave | Tipo | Por defecto | Significado |
|---|---|---|---|
| `animations.enabled` | `true` \| `false` | `true` | Interruptor general. Apagadas, todo aparece y desaparece de golpe. |
| `animations.speed` | 50 a 200 | `100` | Qué tan rápidas, en porcentaje (200 es el doble de rápido). |
| `animations.menus` | `true` \| `false` | `true` | Los menús de la barra (calendario, Wi-Fi, Bluetooth, música...). |
| `animations.launcher` | `true` \| `false` | `true` | El lanzador. |
| `animations.wallpaper_picker` | `true` \| `false` | `true` | El visor de fondos. |
| `animations.notifications` | `true` \| `false` | `true` | Las tarjetas de notificación. |
| `animations.polkit` | `true` \| `false` | `true` | El diálogo de autorización. |
| `animations.welcome` | `true` \| `false` | `true` | La bienvenida del primer inicio (apagada, las páginas cambian de golpe). |

### Bandeja del sistema

| Clave | Tipo | Por defecto | Significado |
|---|---|---|---|
| `tray.enabled` | `true` \| `false` | `true` | Apagarla no muestra ningún ícono de bandeja en la barra (por ejemplo, si ya usás otra). Las aplicaciones siguen funcionando. Ver [tray.md](tray.md). |

### OSD

El cartel que aparece un instante al cambiar el volumen o el brillo (ver [system.md](system.md#osd)).

| Clave | Tipo | Por defecto | Significado |
|---|---|---|---|
| `osd.enabled` | `true` \| `false` | `true` | Apagarlo no muestra ningún cartel; el volumen y el brillo se cambian igual. |
| `osd.position` | `"top"` \| `"bottom"` | `"bottom"` | Borde donde va, centrado. Se corre para no quedar debajo de la barra si está en ese borde. |
| `osd.timeout` | número, 500 a 5000 | `1500` | Milisegundos que se queda a la vista después del último cambio. |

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
| `theme.name` | texto | `"foo"` | El tema: uno de los que vienen con foo o un archivo propio de `~/.config/foo/themes/`. Si no existe se usa `foo`. |
| `theme.auto` | `true` \| `false` | `false` | Sacar los colores del fondo de pantalla (con `matugen`) en vez de usar `theme.name`. |
| `theme.mode` | `"dark"` \| `"light"` \| `"auto"` | `"dark"` | Claro u oscuro para los colores del fondo. `auto`: según qué tan clara es la imagen. |
| `theme.font` | texto | `"Adwaita Mono"` | La tipografía de la UI: el nombre de una familia instalada (si no está, Qt usa la de por defecto). |
| `theme.apps` | booleano | `true` | Escribir los colores también para otras apps (el borde de las ventanas de niri y Zen Browser, ver [themes.md](themes.md#otras-apps-niri-y-zen-browser)). Apagado, foo no toca nada fuera de su carpeta. |
| `theme.radius` | entero | `12` | El redondeo de las esquinas de las ventanas de niri, en píxeles (0 a 32; 0 las deja rectas). También en Ajustes › Tema › Ventanas y con `foo theme radius <px>`. |
| `theme.scheme` | texto | `"tonal-spot"` | El esquema de `matugen`: `tonal-spot`, `content`, `expressive`, `fidelity`, `fruit-salad`, `monochrome`, `neutral`, `rainbow`, `vibrant` o `smart`. |
| `theme.base`, `theme.surface`, `theme.accent`, `theme.text`, `theme.dim`, `theme.danger` | `#rrggbb` o `""` | `""` | Pisan un color del tema. Vacío: el del tema. |

### Fondo de pantalla

El fondo que dibuja foo (ver [wallpaper.md](wallpaper.md)). Se maneja con `foo wallpaper`.

| Clave | Tipo | Por defecto | Significado |
|---|---|---|---|
| `wallpaper.enabled` | `true` \| `false` | `false` | foo dibuja el fondo. Apagado, no dibuja nada (sirve si ya usás `swww`, `swaybg`...). |
| `wallpaper.image` | ruta | `""` | La imagen actual. |
| `wallpaper.dir` | ruta | `""` | La carpeta de donde salen `next`, `previous` y `random`. |
| `wallpaper.fit` | `"fill"` \| `"fit"` \| `"stretch"` \| `"center"` | `"fill"` | Cómo se acomoda: llena recortando, entra entera con franjas, deforma, o tamaño original centrada. |
| `wallpaper.monitors` | objeto monitor → ruta | `{}` | Un fondo propio para algunos monitores (`{"DP-4": "/ruta/a.png"}`); los que no están usan `wallpaper.image`. Se maneja con `foo wallpaper … --monitor`. |
| `wallpaper.favorites` | lista de rutas | `[]` | Los fondos favoritos (hasta 500): el visor los marca con ★ y los filtra. Se maneja con `foo wallpaper favorite`. |
| `wallpaper.video_on_battery` | `true` \| `false` | `false` | Un video de fondo sigue reproduciéndose con la computadora a batería. Apagado, se pausa mientras no esté enchufada. |
| `wallpaper.interval` | número, 0 a 1440 | `0` | Cada cuántos minutos cambia el fondo solo (lo hace `food`). 0: no cambia solo. |
| `wallpaper.order` | `"sequential"` \| `"random"` | `"sequential"` | En qué orden cambia solo: uno tras otro (por nombre) o al azar. |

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
