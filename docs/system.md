# Audio, red, Bluetooth, batería y brillo

Decisión: [ADR 0007](adr/0007-modulos-del-system.md). Los comandos no necesitan `food` ni un compositor.

```sh
foo volume                  # 45% JBL Flip 6   (--json para scripts)
foo volume set 60           # fija el volumen, 0 a 150
foo volume up 5             # sube (por defecto 5 puntos); down baja
foo volume mute             # también unmute y toggle-mute
foo network                 # ethernet Wired connection 1 (enp9s0) conectividad: full
foo network wifi on         # enciende la radio Wi-Fi; off la apaga
foo network wifi list       # redes a la vista, de más a menos señal (* es la conectada)
foo network wifi scan       # igual, pero pide un escaneo nuevo (tarda unos segundos)
foo network wifi connect Casa                       # a una red abierta o ya guardada
printf '%s\n' "$CLAVE" | foo network wifi connect Casa --password-stdin   # con contraseña
foo network wifi disconnect # se desconecta sin apagar la radio
foo bluetooth               # dispositivos conectados
foo bluetooth on            # enciende el adaptador; off lo apaga y corta las conexiones
foo bluetooth devices       # dispositivos emparejados (* son los conectados)
foo bluetooth connect "JBL Flip 6"      # por nombre o por dirección; disconnect desconecta
foo bluetooth scan                      # busca dispositivos nuevos (10 s por defecto; --seconds N)
foo bluetooth pair "Mi mouse"           # empareja uno visto en la búsqueda (--pin 0000 si lo pide)
foo bluetooth forget "Mi mouse"         # lo olvida
foo battery                 # 66% descargando, quedan 3 h 00 min   (--json para scripts)
foo brightness              # 50% intel_backlight                  (--json para scripts)
foo brightness set 70       # fija el brillo, de 1 a 100 (nunca 0: la pantalla no se apaga)
foo brightness up 5         # sube (por defecto 5 puntos); down baja
foo brightness displays     # monitores externos con brillo regulable (DDC/CI; lento)
foo brightness set 60 --display 1   # el brillo de un monitor externo (up y down también)
foo system                  # todo junto, siempre JSON
```

Un valor fuera de rango, un dispositivo que no existe o que se nombra ambiguo salen con código 2. Si falta la herramienta, o la operación falla (por ejemplo `Already Connected`), salen con código 1 y el motivo real. Las lecturas nunca fallan: informan `available: false`.

## JSON

```json
{
  "audio":     { "available": true, "volume": 45, "muted": false, "device": "JBL Flip 6" },
  "network":   { "available": true, "connectivity": "full", "wifi_present": true, "wifi_enabled": true,
                 "active": { "kind": "ethernet", "name": "Wired connection 1", "device": "enp9s0", "signal": null } },
  "battery":   { "available": true, "percent": 66, "state": "discharging", "minutes": 180, "ac_online": false },
  "brightness": { "available": true, "percent": 50, "device": "intel_backlight" },
  "bluetooth": { "available": true, "powered": true,
                 "connected": [ { "name": "JBL Flip 6", "address": "AA:BB:CC:DD:EE:FF", "icon": "audio-card",
                                  "battery": null, "connected": true } ],
                 "paired":    [ { "name": "JBL Flip 6", "address": "AA:BB:CC:DD:EE:FF", "icon": "audio-card",
                                  "battery": null, "connected": true, "paired": true, "rssi": null } ],
                 "discovered": [ { "name": "Mi mouse", "address": "11:22:33:44:55:66", "icon": "input-mouse",
                                   "battery": null, "connected": false, "paired": false, "rssi": -52 } ] }
}
```

`foo network wifi list --json` devuelve una lista de `{ "ssid", "signal", "security", "in_use", "known" }` (`known`: el sistema ya tiene un perfil guardado y no hace falta la contraseña); `foo bluetooth devices --json`, la de `paired`.

Notas:

```

- `battery.state`: `charging`, `discharging`, `full` (cargada y enchufada), `idle` (enchufada pero sin cargar, por ejemplo con el límite de carga del equipo) o `unknown`. `minutes` son los que faltan para descargarse (si descarga) o para cargarse (si carga), y es `null` si el equipo no informa el consumo. `ac_online`: hay un cargador conectado. Sin batería (equipos de escritorio): `available: false`.
- `brightness.percent` va de 1 a 100. `device` es el de `/sys/class/backlight` que se usa.
- `network.wifi_present`: hay un adaptador Wi-Fi. `wifi_enabled`: la radio está encendida.
- `network.active`: la conexión Ethernet si hay una, y si no la Wi-Fi (`signal` es el porcentaje y solo existe en Wi-Fi). `kind` es `ethernet` o `wifi`.
- `network.connectivity`: `full`, `limited`, `portal`, `none` o `unknown`.
- `bluetooth.connected`: solo los conectados ahora. `paired`: todos los emparejados, también los conectados. `discovered`: dispositivos cercanos con nombre que todavía no están emparejados, de mayor a menor señal (`rssi`, en dBm); solo hay algo si hubo una búsqueda hace poco. `battery` aparece si el dispositivo lo informa.
- Un módulo sin herramienta o sin servicio devuelve `"available": false` y valores vacíos.

## En la barra

Pastillas de red (la conexión por cable), Wi-Fi, Bluetooth y volumen a la derecha (en barras verticales, abajo y solo con íconos). No aparecen las de módulos no disponibles.

- **Volumen:** clic silencia o quita el silencio; rueda sube o baja 5 puntos.
- **Wi-Fi:** clic abre un menú. Con la radio apagada la pastilla muestra el ícono tachado y atenuado; encendida y sin conexión dice `Wi-Fi`; conectada muestra el nombre de la red.
- **Bluetooth:** clic abre un menú. Si hay un dispositivo conectado, la pastilla muestra su nombre.
- **Red por cable:** solo informa, no tiene acción.
- **Ajustes rápidos:** la pastilla con el ícono de controles, al final. Abre un panel (ver abajo). Solo aparece si hay algo más que ajustar.
- **Batería:** ícono según el nivel (de a 10 %, con variante de carga), porcentaje y, si hay lugar, el tiempo restante. Se pone **roja con 15 % o menos** mientras descarga y turquesa mientras carga. No aparece en equipos sin batería.

El reloj del centro se adapta al espacio: con fecha si sobra lugar, solo la hora si hay menos, y se oculta si no entra sin pisar las pastillas. En barras angostas (menos de 900 px de largo) van sin texto, salvo el porcentaje del volumen.

Los íconos son glifos de una fuente Nerd Font (se busca `Symbols Nerd Font`); sin ella se ven como cuadritos.

### Menús

Se abren pegados a la pastilla, del lado de adentro de la pantalla, y se cierran con un clic afuera o con Esc.

- **Wi-Fi:** interruptor de la radio; redes a la vista con su señal (se escanea al abrir); clic en una red la conecta. Si pide clave y el sistema no la tiene guardada, aparece un campo de contraseña (Enter conecta, Esc cancela). Clic en la red conectada la desconecta. "Buscar redes" repite el escaneo.
- **Bluetooth:** interruptor del adaptador (**apagarlo corta los dispositivos conectados**); dispositivos emparejados, y un clic conecta o desconecta. Con el mouse encima aparece una papelera para **olvidar** el dispositivo (pide un segundo clic para confirmar, dentro de 3 segundos).
- **Emparejar** (Bluetooth): "Buscar dispositivos" mira alrededor 12 segundos. Con el dispositivo en **modo de emparejamiento** (suele ser mantener apretado un botón hasta que parpadea) aparece en "Cercanos" con qué tan cerca está, y un clic lo empareja y lo deja de confianza. Si pide un PIN, el menú lo pide (suele ser `0000` o `1234`). Los dispositivos que exigen comparar o escribir un código de seis cifras todavía no se pueden emparejar desde foo.
- Los errores de la herramienta (`Already Connected`, clave incorrecta...) se muestran en rojo dentro del menú.

### Ajustes rápidos

Un panel con lo que más se toca, pegado a la pastilla como los menús:

- **Volumen y brillo:** barras que se arrastran (el brillo no baja de 1 %). Un clic en el ícono del volumen lo silencia y quita el silencio; debajo se ve el nombre de la salida de audio.
- **Wi-Fi, Bluetooth y No molestar:** baldosas que se encienden y apagan con un clic y dicen su estado (la red conectada, el dispositivo conectado...).
- Solo se muestra lo que el equipo tiene. Mientras está abierto, el OSD se calla.

Todo pasa por `foo` (`foo volume set`, `foo brightness set`, `foo network wifi`, `foo bluetooth`, `foo notify dnd`). Decisiones: [ADR 0021](adr/0021-ajustes-rapidos.md).

### Seguridad de la contraseña

`nmcli` recibe la contraseña como argumento, así que durante el instante en que corre la puede leer cualquier proceso del mismo usuario (`/proc/<pid>/cmdline`). foo se la pasa a `foo` por entrada estándar (`--password-stdin`) para que no quede en *su* línea de comandos ni en el historial del shell, pero no puede evitar ese instante con `nmcli`. No se guarda en ningún archivo de foo.

## Brillo

Se lee de `/sys/class/backlight`: es la pantalla interna. Los monitores externos se manejan aparte, por DDC/CI (ver abajo). Si el equipo no tiene una pantalla con brillo regulable (un escritorio con monitor externo, una VM), `available` es `false` y `foo brightness up` sale con un error claro. Con varios dispositivos se elige el de tipo `raw`, después `platform` y al final `firmware`.

Cambiarlo no pide ser root: se le pide a `logind` (`busctl`, `SetBrightness`), y si no puede se escribe directo en `sysfs` (con una regla de `udev`). **Nunca baja de 1 %**: con 0 muchos paneles quedan negros. Con `FOO_BACKLIGHT_DIR` se usa un árbol simulado, que es lo que usan los tests. Decisiones: [ADR 0020](adr/0020-osd.md).

Verificación: **no se probó contra una pantalla real** (ni el host ni la VM tienen). Los parsers, los comandos y el OSD se probaron con árboles de `sysfs` simulados. La llamada a `logind` tampoco se probó con un dispositivo real.

### OSD

Cuando cambia el volumen, el silencio o el brillo (lo haga una tecla, otra aplicación o la barra), aparece un cartel un instante, centrado arriba o abajo: un ícono, una barra y el número. Se configura con `osd.enabled`, `osd.position` y `osd.timeout` (ver [config.md](config.md#osd)). Para que las teclas de medios de tu teclado llamen a foo, mirá `compositors/`.

## Batería

Se lee directo de `/sys/class/power_supply` (la interfaz del kernel), sin herramientas externas. Se suman todas las baterías del equipo, ponderadas por su capacidad; las de periféricos (mouse, auriculares), que el kernel marca con `scope = Device`, no cuentan. `FOO_POWER_SUPPLY_DIR` cambia la ruta, y sirve para probar con un árbol simulado.

El tiempo restante sale de la energía (o la carga) y del consumo que informa el equipo. Se descarta si el equipo no informa el consumo, si las baterías miden en unidades distintas o si da más de 99 horas.

Verificación: **no se probó contra una batería real** (ni el host ni la VM de pruebas tienen). Los parsers y la barra se probaron con árboles de `sysfs` simulados siguiendo el formato documentado del kernel (`energy_*`/`power_*` y `charge_*`/`current_*`).
