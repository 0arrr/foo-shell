# 0011 — Lo que necesitan las páginas Red, Bluetooth, Sonido y Notificaciones de la configuración

- Estado: aceptada
- Fecha: 2026-11-30

## Contexto

La ventana de configuración se está rehaciendo igual al artboard «Settings.dc.html». Sus páginas de Red, Bluetooth, Sonido y Notificaciones muestran cosas que el núcleo no tenía:

- **Red:**
  - el interruptor «Modo avión»;
  - la fila del cable («Cableado · enp5s0 — Conectado · 1 Gb/s · IP 192.168.1.20»);
  - «Redes guardadas» con «Olvidar»;
  - un botón «Detalles».
- **Bluetooth:** «Visible para otros dispositivos». Buscar, emparejar y la lista de cercanos ya existían (`foo bluetooth scan|pair`, `pairing.rs`).
- **Sonido:**
  - «Dispositivos de salida» con «Usar» / «En uso»;
  - «Aplicaciones», con el volumen de cada una y «Silenciar».
- **Notificaciones:**
  - «Mostrar las críticas igual» con «no molestar»;
  - «Aplicaciones que notificaron», con «Silenciar»;
  - la posición «arriba al centro».

La UI solo dibuja: todo tiene que salir de `foo … --json`.

## Decisión

### Red (`foo-system`: `network.rs`, `airplane.rs`, `connections.rs`)

- **Campos nuevos en `foo network --json`** (y en `system.network`, que `food` relee cada 3 s):
  - `wired`: los adaptadores Ethernet, con `device`, `state`, `connected`, `connection`, `speed` e `ipv4`. La velocidad sale de `/sys/class/net/<dev>/speed` y no lanza nada. La IPv4 sale de `nmcli -t -g IP4.ADDRESS device show <dev>`, solo si está conectado.
  - `airplane`.
  - `connection_editor`: si `nm-connection-editor` está en el `PATH`. La UI lo abre ella misma; no hay comando para eso.
  - La radio se lee con `nmcli -t radio all` en vez de `nmcli radio wifi`: es una sola llamada y trae también el módem.
- **Modo avión: está activo cuando hay al menos una radio y todas (Wi-Fi, módem, Bluetooth) están apagadas.** No es un estado guardado: si la persona apaga todo a mano, también cuenta.
  - El Bluetooth se consulta (un `busctl get-property`) solo cuando el Wi-Fi y el módem ya están apagados, así el sondeo de `food` no suma una llamada.
- **`foo network airplane on|off|toggle`:**
  - entra con `nmcli radio all off` y apagando el Bluetooth por BlueZ (`Powered`);
  - antes de entrar recuerda cómo estaban el Wi-Fi y el Bluetooth en `$XDG_RUNTIME_DIR/foo/airplane.json`, y al salir los deja así;
  - sin memoria (por ejemplo, después de reiniciar la sesión), al salir prende todo;
  - salir cuando ya no está activo no toca nada.
  - **No se usa `rfkill`.** Un adaptador bloqueado por `rfkill` no se puede prender desde BlueZ, y el interruptor del Bluetooth tiene que seguir andando con el modo avión activo.
- **`foo network saved`** lista los perfiles de NetworkManager que son redes de verdad: `wifi`, `ethernet`, `vpn`, `wireguard`, `mobile` y `bluetooth`. Cada uno trae `{name, uuid, type, autoconnect, active, device}`, los activos primero.
  - `lo`, los puentes de Docker y los `tun` no aparecen.
- **`foo network forget <nombre|uuid>`** borra el perfil por UUID (`nmcli connection delete uuid …`).
  - Solo acepta los que lista `saved`, así un perfil interno no se borra por error.
  - Si dos perfiles tienen el mismo nombre, pide el UUID.

### Bluetooth (`bluetooth.rs`)

- `foo bluetooth --json` suma `discoverable` y `discovering`, que salen de `Adapter1`.
- `foo bluetooth discoverable [on|off|toggle]` cambia `Discoverable` con `busctl set-property`.
  - **No se toca `DiscoverableTimeout`:** BlueZ lo vuelve a esconder a los 3 minutos (lo dice `/etc/bluetooth/main.conf`), así el equipo no queda visible para siempre por olvido.
  - Con el adaptador apagado da un error de uso.
- La búsqueda de 15 s es `foo bluetooth scan --seconds 15 --json`, que ya existía (de 1 a 60 s). Mientras corre, `foo bluetooth --json` muestra `discovering: true` y los cercanos van apareciendo en `discovered`.
- Los emparejados (`paired`, con `connected` y `battery` si el dispositivo la informa) ya estaban.

### Sonido (`mixer.rs`, comando `foo audio`)

- **El mezclador habla con `pactl -f json`** (`info`, `list sinks`, `list sources`, `list sink-inputs`), no con `wpctl`: `wpctl` solo da texto para personas.
  - En un escritorio con PipeWire, `pactl` lo atiende `pipewire-pulse`.
  - El volumen y el silencio generales y del micrófono siguen en `wpctl` (`foo volume`, `foo mic`): no cambian.
- `foo audio --json` → `{available, outputs, inputs, apps}`.
  - `outputs` e `inputs` son `{id, name, description, default, volume, muted}`. Las entradas no incluyen los «monitores» de las salidas.
  - `apps` son `{id, name, icon, binary, media, volume, muted, output}`.
  - `id` es el índice de PulseAudio/PipeWire (cambia si el dispositivo o la aplicación vuelve a aparecer); `name` es el del nodo y no cambia.
- `foo audio default <id|nombre>` busca el dispositivo entre las salidas y las entradas y llama a `pactl set-default-sink|source <nombre>`. Va por nombre porque el índice puede haber cambiado.
- `foo audio app <id> volume <0-150>` y `foo audio app <id> mute|unmute|toggle-mute` usan `pactl set-sink-input-volume|mute`.

### Notificaciones (`foo-config`, `foo-notify`, `food`)

- **`notifications.position` acepta `top-center`.**
  - Es un tipo nuevo, `NotificationPosition`, y no un valor más de `Corner`: así los foodies no pueden ir «arriba al centro».
  - El JSON no cambia: los valores de antes siguen iguales.
  - `foo notify list --json` (el `Snapshot`) trae `position`, para que la UI no tenga que leer la configuración aparte.
- **`notifications.critical_in_dnd`** (por defecto `true`, como hasta ahora): con «no molestar», las críticas se muestran solo si está prendido.
- **`notifications.muted_apps`** (lista; hasta 200 nombres de hasta 128 caracteres): lo que mandan esas aplicaciones va directo al historial, sin tarjeta ni sonido, **aunque sea crítico**. Silenciar es una decisión explícita de la persona.
  - Se reconocen por el nombre de la aplicación o por su `.desktop`, sin distinguir mayúsculas.
  - Una transitoria silenciada se descarta, como pasa con «no molestar».
  - `food` lee la configuración en cada notificación, así que el cambio vale desde la siguiente.
- **`foo notify apps --json`** → `[{app, icon, count, last, muted}]`. Es un pedido nuevo a `food`, `notify_apps`: el historial vive en la memoria de `food`.
  - El orden: la aplicación que notificó último primero. Al final van las silenciadas que no tienen nada en el historial (`count: 0`, `last: null`), para poder quitarles el silencio.
- **`foo notify mute|unmute <app>`** cambia la configuración con `foo_config::modify_in` y no necesita `food`.

### Código

Lo nuevo va en módulos propios para no pisar a quien edita los archivos compartidos:

- `foo-system`: `airplane.rs`, `connections.rs` y `mixer.rs`;
- `foo-cli`: `connectivity.rs` y `sound.rs`.

En `main.rs` solo se sumaron los `mod`, una línea que los llama antes de `system_command` y las entradas de la ayuda.

## Consecuencias

- **`--json` solo suma campos.**
  - `network`: `wired`, `airplane` y `connection_editor`.
  - `bluetooth`: `discoverable` y `discovering`.
  - El estado de las notificaciones: `position`.
  - Todos tienen `#[serde(default)]`, así un `food` viejo se sigue leyendo.
  - Nada cambió de forma ni se quitó.
- **Costo del sondeo de `food`:** con un cable conectado, `network::read` suma un `nmcli` cada 3 s, el de la IPv4.
- **«Aplicaciones que notificaron» solo ve el historial en memoria:** lo descartado o lo de antes de reiniciar `food` no cuenta. Si hiciera falta más, habría que guardar un resumen por aplicación en disco (hoy, a propósito, nada de las notificaciones se escribe).
- **Los `id` del mezclador cambian:** la UI tiene que releer `foo audio --json` después de cada acción, y cuando aparezca o desaparezca un dispositivo.
- **Sin `pactl`** (PipeWire sin `pipewire-pulse`), el mezclador queda como no disponible. El volumen general sigue andando con `wpctl`.

## Cómo se probó

- **Automático:** `cargo test --workspace` con pruebas nuevas sobre salidas reales o con la misma forma:
  - **Red:**
    - las filas Ethernet de `nmcli device`;
    - la velocidad de `sysfs`: `1000`, y `-1`, `0` y `4294967295` como «no se sabe»;
    - las IPv4 de `nmcli -g IP4.ADDRESS`, una o varias;
    - `nmcli -t radio all`, con y sin módem;
    - que un `food` viejo sin los campos nuevos se siga leyendo.
  - **Modo avión:**
    - cuándo está activo;
    - qué hace al entrar y al salir, con y sin memoria;
    - que no se pisa lo recordado si ya estaba activo;
    - que salir cuando ya no está activo no toca nada;
    - cómo encuentra el adaptador en `/sys/class/bluetooth`.
  - **Redes guardadas:**
    - qué tipos se muestran y en qué orden;
    - la forma del JSON;
    - olvidar por nombre o por UUID;
    - que `lo` y `docker0` no se pueden olvidar;
    - que un nombre repetido pide el UUID.
  - **Bluetooth:**
    - `Discoverable` y `Discovering` en la respuesta de `GetManagedObjects`;
    - los argumentos de `busctl set-property`.
  - **Mezclador:**
    - salidas y entradas sin el monitor;
    - aplicaciones, con lo que pasa cuando les falta el nombre;
    - la forma del JSON;
    - elegir la predeterminada por `id` o por nombre;
    - los argumentos de `pactl`, con el tope de 150 %.
    - La salida y el monitor de prueba son los reales de la máquina de desarrollo.
  - **Notificaciones:**
    - `critical_in_dnd` prendido y apagado;
    - aplicaciones silenciadas, por nombre y por `.desktop`, críticas y transitorias;
    - el resumen por aplicación con las silenciadas sin historial;
    - `top-center`, y que los foodies no lo aceptan;
    - la validación de `muted_apps`;
    - que `mute` y `unmute` escriben la configuración, probado sobre un archivo temporal.
  - **CLI:** los errores de uso de `network airplane|forget`, `bluetooth discoverable` y `audio app` fallan antes de tocar nada.
- **Lecturas reales** en la máquina de desarrollo, con un programa aparte que solo llama a las funciones de lectura (`network::read`, `connections::saved`, `bluetooth::read`, `mixer::read`, `airplane::bluetooth_powered`), sin `foo` ni `food`:
  - el cable `enp9s0`, conectado, a 1000 Mb/s y con su IPv4;
  - `airplane: false` y `connection_editor: false`, porque no está instalado;
  - la red guardada `Wired connection 1`, sin `lo`;
  - el Bluetooth prendido, no visible y sin buscar;
  - la salida «Dummy Output» como predeterminada, sin entradas ni aplicaciones.

**No se probó**, porque la persona está en su sesión real y nada de esto podía cambiarla:

- entrar o salir del modo avión;
- olvidar una red;
- cambiar la visibilidad del Bluetooth;
- cambiar la salida predeterminada;
- el volumen o el silencio de una aplicación.

Solo se probaron los argumentos que se arman. Tampoco se probaron:

- `foo notify apps` contra un `food` andando: solo el `Store` y el pedido, en pruebas.
- Un `pactl -f json list sink-inputs` real: no había nada sonando. El fixture tiene la forma que documenta `libpulse` 17.
- Una red Wi-Fi guardada real (la máquina no tiene ninguna), ni un módem.
- Que NetworkManager guarde el estado de la radio entre reinicios con el modo avión activo.
- La UI: la hace otra persona, en `shell/settings/`.
