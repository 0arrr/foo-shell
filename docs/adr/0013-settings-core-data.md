# 0013 — Clima, este equipo, perfil de energía, atajos, terminales e inicio de sesión para Ajustes

- Estado: aceptada
- Fecha: 2026-11-30

## Contexto

La ventana de Ajustes se está rehaciendo igual al artboard «Settings.dc.html». Varias páginas muestran datos que el núcleo no tenía:

- la tarjeta del **clima** (ciudad, temperatura, estado y pronóstico de 7 días);
- **«Acerca de este equipo»**: procesador, placas de video con su memoria, memoria, placa madre, sistema, kernel, compositor;
- el **perfil de energía** (ahorro, equilibrado, rendimiento) y qué acciones del menú de energía piden confirmación;
- los **atajos** de foo, agrupados en módulos, capturas y multimedia, con las teclas en palabras;
- la lista **«Terminal»**, que solo debería ofrecer terminales instalados;
- el **inicio de sesión** (el tema de SDDM de foo): si está instalado, si se usa, probarlo y pasarle los colores.

La UI solo dibuja: todo sale de `foo … --json`. No hay un cliente HTTP en el workspace.

## Decisión

Cada cosa en su capa y en archivos propios (había otros cambios en paralelo en `main.rs`, `foo-config/src/lib.rs` y `cli.ftl`):

### Clima (`foo-system/src/weather.rs`, `foo-config/src/weather.rs`, `foo-cli/src/weather.rs`, `food/src/weather.rs`)

- **Open-Meteo**, sin clave. Lo único que se manda: el texto buscado (geocoding, con el idioma de la interfaz para que los nombres vengan traducidos) y la latitud y longitud de la ciudad configurada (pronóstico). Nada de ubicar por IP. La persona aprobó mandar su ciudad y coordenadas; **el código de idioma (`es`/`en`) en la búsqueda es lo único extra** y se dice acá para que se pueda revisar.
- **`curl`** con el ayudante de `foo-system` (`exec::run_checked`, límite de tiempo): `-q` (sin `~/.curlrc`), `--proto =https`, `--max-time 12`, y `--get --data-urlencode nombre=valor` para que curl codifique el texto (con `nombre=` delante nunca lo toma como archivo). Sumar `reqwest` o `ureq` traía TLS y decenas de crates para dos pedidos GET.
- **Configuración `weather`** (apagada por defecto): `enabled`, `city`, `latitude`/`longitude` (`null` o rango válido), `units` (`celsius`|`fahrenheit`), `refresh_minutes` (10 a 1440, 30 por defecto). `Config` deriva `Eq`: `weather::Weather` implementa `Eq` a mano (las coordenadas vienen de JSON validado, nunca NaN). Lo mismo `foo_system::weather::Weather` para `System`.
- **Comandos:** `foo weather [--json]`, `foo weather search <texto>`, `foo weather set-city <texto>` (la primera coincidencia, que Open-Meteo ordena por población; guarda `city` = el nombre encontrado, las coordenadas y `enabled = true`).
- **JSON** (contrato): `{available, city, units, temperature, apparent, code, icon, description, is_day, high, low, daily:[{date, code, icon, high, low}] (7), updated}`. `units` e `is_day` son extra a lo pedido (la UI necesita el símbolo °C/°F y sol o luna). `icon` ∈ `clear|partly|cloudy|fog|drizzle|rain|snow|storm`. `updated` en segundos desde 1970. **`description` está traducida** a propósito (es texto para la tarjeta); para lógica están `code` e `icon`, que no cambian.
- **`food`**: un hilo propio mira la configuración cada 5 s; pide el clima al arrancar si el caché no sirve, cada `refresh_minutes`, enseguida al cambiar ciudad o unidades, y con `{"request":"weather_refresh"}` (lo manda `set-city`). Si falla, queda lo último y reintenta a los 5 min. Lo pone en `System.weather` (`#[serde(default)]`), así que la UI lo recibe en el `system` que ya pide, con `system_changed`. El pedido `system` con `fresh: true` conserva el clima (no se relee ahí). La descripción se vuelve a traducir en cada vuelta (si cambia el idioma).
- **Caché** `~/.cache/foo/weather.json` (`$XDG_CACHE_HOME`), compartido por `foo weather` y `food`; guarda para qué coordenadas y unidades es, y se escribe con archivo temporal + `rename`.

### Este equipo (`foo-system/src/machine.rs`, `foo-cli/src/machine.rs`)

- `foo system` ya existía (el estado, siempre JSON): se suma el subcomando **`foo system info`** sin cambiar el otro.
- `{cpu, gpus:[{name, vram_bytes}], memory_bytes, memory_text, board, distro, kernel, compositor, hostname, uptime_seconds}`, todo leído de archivos: `/proc/cpuinfo`, `/sys/class/drm/cardN/device/{vendor,device,mem_info_vram_total}` con `/usr/share/hwdata/pci.ids` (o `lspci -vmm -s <ranura>` si falta), `/sys/class/dmi/id/board_*`, `/etc/os-release`, `/proc/sys/kernel/{osrelease,hostname}`, `/proc/uptime`. El compositor lo completa el CLI con `foo_compositor::detect()`.
- **La memoria** sale de la base de udev (`/run/udev/data/+dmi:id`, que udev llena del DMI al arrancar y cualquiera puede leer): tamaño de cada módulo, tipo (DDR5) y velocidad configurada. Así «64 GB» es lo instalado y no los 60,4 GiB que ve el kernel. Sin udev se usa `MemTotal` **sin redondear a un tamaño de módulo**, que sería inventar.
- Lo que no se lee es `null`; los textos de relleno del fabricante («To be filled by O.E.M.») también.
- `FOO_SYSTEM_ROOT` cambia la raíz (para las pruebas con un árbol de mentira).

### Perfil de energía (`foo-system/src/power_profile.rs`, `foo-cli/src/profile.rs`, `power.confirm`)

- `foo power profile [--json]` → `{available, current, profiles}` de `powerprofilesctl list` (un proceso); `foo power profile set <power-saver|balanced|performance>` → `powerprofilesctl set <perfil>`. Un perfil desconocido o que el equipo no ofrece sale con código 2 **sin ejecutar nada**. Sin `powerprofilesctl`: `available: false`.
- Va en un módulo aparte que se mira antes que `power.rs`, así `power.rs` no cambia.
- `power.confirm.{hibernate, logout, reboot, poweroff}` (todas `true`): qué acciones del menú piden confirmación. Las lee la UI.

### Atajos (`foo-compositor/src/keys.rs`, `foo-cli/src/keys.rs`)

- Es lo de cada compositor, así que va en `foo-compositor`. niri: se **lee** el `foo-binds.kdl` de la persona (`$XDG_CONFIG_HOME/niri/`), si no el del paquete y si no el del repositorio; nunca se escribe. Hyprland: `hyprctl binds -j`.
- `[{group, action, label, combo}]`: se reconocen los `spawn "foo" …` (también `spawn-sh` y `exec` de Hyprland) por una tabla de comandos → acción, y las capturas de niri (`screenshot`, `screenshot-screen`, `screenshot-window`). Lo que no es de foo no aparece. El parser de KDL es mínimo (líneas, llaves, comillas, `//` y `/-`): alcanza para los archivos que escribe foo; no es un parser de KDL completo.
- `label` y `combo` traducidos (`Super + Espacio`, `Tecla de volumen +`), con los mensajes `compositor-keys-*` y `compositor-key-*`. Los modificadores (Super, Ctrl, Alt, Shift) no se traducen. `Mod` de niri se muestra como Super.
- Para emojis, portapapeles, estilo de la barra, centro de notificaciones, bloquear y las capturas de foo **todavía no hay atajos** en `foo-binds.kdl` (y algunos comandos tampoco): la tabla los reconoce por el comando que se espera (`foo launcher toggle emoji|clipboard`, `foo bar style toggle`, `foo notify center`, `foo power lock`, `foo screenshot region|screen|window|tool`). Hoy no salen porque no existen; quien sume el comando o el atajo revisa la tabla.

### Terminales (`foo-apps/src/launch.rs`, `foo-cli/src/terminals.rs`)

- `foo launcher terminals --json` → `[{id, name, installed}]` de la lista `TERMINALS` que ya usa el lanzador, con `installed` si está en el `PATH`. `name` es la marca (`WezTerm`, `GNOME Terminal`): no se traduce.

### Inicio de sesión (`foo-cli/src/greeter.rs`)

- `foo greeter --json` → `{installed, active, sddm_running, current}`: `installed` si está `/usr/share/sddm/themes/foo/Main.qml`; `active` si el `Current=` de `[Theme]` que gana (mismo orden que `foo-sddm`: `/usr/lib/sddm/sddm.conf.d`, `/etc/sddm.conf.d`, `/etc/sddm.conf`) es `foo`; `sddm_running` mirando `/proc/*/comm` (sin lanzar nada); `current` es extra.
- `foo greeter test` → `sddm-greeter-qt6 --test-mode --theme <carpeta>` (o `sddm-greeter`), con la carpeta instalada, la del paquete o la del repositorio.
- `foo greeter sync` → arma `theme.conf.user` (los seis colores del tema resuelto, `font` y `background=background.<ext>` si el fondo es una imagen quieta) y lo copia con **un solo `pkexec`** (`/bin/sh -c '<script fijo>' sh <archivos>`: las rutas son argumentos, nunca parte del script). Con `FOO_SDDM_ROOT` escribe directo en esa raíz (ensayos). Convive con `foo-sddm sync`, que sigue igual.

### Textos

Los nuevos en `system.ftl` (clima, perfil), `core.ftl` (`config-weather-*`, `compositor-keys-*`, `compositor-key-*`) y `cli.ftl` (ayuda y salidas del CLI), en `es` y `en`. `shell/i18n/catalogs.js` regenerado.

## Consecuencias

- La UI tiene todo lo que pide el diseño para esas páginas sin leer archivos ni lanzar programas.
- `foo` y `food` necesitan `curl` para el clima (está en cualquier Arch). Sin `curl`, `foo weather` falla con «falta curl» y `food` deja el clima como no disponible.
- `food` hace un pedido a Open-Meteo cada 30 minutos mientras el clima esté encendido; y relee `config.json` cada 5 s en ese hilo.
- `System` tiene un campo más (`weather`); un `food` viejo no lo manda y la UI lo recibe con su valor por defecto.
- `sddm/foo/Main.qml` no dibuja `background` todavía: `greeter sync` lo deja escrito para cuando la tarjeta lo use.
- Encontrado de paso, **sin tocar**: `packaging/bin/foo-sddm enable` cambiaba `Current=` de `/etc/sddm.conf` a un nombre de tema que no era `foo` (el `sed`); ahora escribe `foo`.

## Cómo se probó

- `cargo test --workspace`: pruebas nuevas con JSON de Open-Meteo guardado (`crates/foo-system/src/fixtures/`, de un pedido real con «Madrid»), los códigos WMO, los argumentos de `curl`, el caché, cuándo pide `food` (`next_step`); un árbol de mentira para `system info` (y el `pci.ids`, la base de udev y `lspci`); la salida de `powerprofilesctl list` y el comando de `set`; el `foo-binds.kdl` del repositorio, KDL con comentarios, `/-`, varias líneas y `spawn-sh`, y un `hyprctl binds -j` armado a mano; la lista de terminales con un `PATH` de mentira; el estado de SDDM con una raíz de mentira, el comando de `test` y el plan y el comando de `sync`; la configuración `weather` y `power.confirm` (valores por defecto, rangos, lo inválido no se guarda).
- A mano, con `HOME`, `XDG_CONFIG_HOME`, `XDG_CACHE_HOME` y `XDG_RUNTIME_DIR` temporales: `foo weather search Madrid`, `foo weather set-city Madrid` y `foo weather` contra Open-Meteo de verdad (Madrid, una ciudad de ejemplo; nunca la ubicación de la persona); `foo system info`, `foo power profile` (en esta máquina no hay `powerprofilesctl`: dio `available: false`), `foo keys` (el archivo del repositorio: la persona no tiene `foo-binds.kdl` instalado), `FOO_COMPOSITOR=hyprland foo keys` (sin `hyprctl`: lista vacía), `foo launcher terminals`, `foo greeter` y `foo greeter sync` con `FOO_SDDM_ROOT` en una carpeta temporal.

**No se probó:**

- `powerprofilesctl set` de verdad ni con power-profiles-daemon instalado (no está en esta máquina, y no se cambia el estado real): solo el parseo de una salida de ejemplo y el comando armado.
- `hyprctl binds -j` real (no hay Hyprland): el JSON de la prueba está armado según la documentación de Hyprland.
- `food` con el clima encendido en una sesión (no se corre `food` en la sesión de la persona): el hilo se probó por partes (`next_step`, caché, `fetch` a mano desde el CLI).
- `foo greeter test` y `foo greeter sync` con `pkexec` de verdad: nunca se ejecutaron; solo el argv y, `sync`, en una raíz de mentira.
- `system info` en otro hardware (NVIDIA, Intel, portátiles con DMI de relleno, sin udev): cubierto con árboles de mentira, no con equipos reales.
- La UI que muestra todo esto (la hace otro cambio, en `shell/settings/`).

## Confirmado por la persona (2026-11-30)

Que la búsqueda de la ciudad mande a Open-Meteo, además del texto, el código del idioma de la interfaz (para que los nombres vengan en ese idioma) está bien.
