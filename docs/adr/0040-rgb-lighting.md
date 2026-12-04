# 0040 — Luces RGB: detectar con foo, controlar con OpenRGB

- Estado: aceptada
- Fecha: 2026-12-03

## Contexto

Se pidió que Ajustes detecte todos los componentes con luces RGB de la máquina y permita configurarlos. En la máquina de desarrollo hay una controladora de la placa (ASRock, `26ce:01a2`), un hub de ventiladores (Corsair iCUE LINK, `1b1c:0c3f`), un teclado inalámbrico (Keychron Link, `3434:d030`) y dos placas de video AMD; OpenRGB no está instalado y los `/dev/hidraw*` son solo de root.

Cada fabricante habla un protocolo propio (HID, I2C/SMBus, USB). Escribir controladores para cada uno es un proyecto en sí: OpenRGB ya reconoce cientos y está en los repositorios de Arch (`extra/openrgb`), con sus reglas de udev para que un usuario común pueda usar los dispositivos.

## Decisión

- **Detectar lo hace foo, controlar lo hace OpenRGB** (por su CLI, como `ddcutil` en el brillo de monitores). `foo-system::rgb` junta tres fuentes:
  - `openrgb --list-detailed` (OpenRGB 1.0 o más nuevo; en la 1.1, `--list-devices` da solo los nombres): los componentes que se controlan, con sus modos (el activo, entre corchetes), zonas y LEDs.
  - `/sys/bus/usb/devices`: una tabla de fabricantes de RGB conocidos (ASRock, Corsair, Razer, SteelSeries, Logitech G, Keychron, NZXT, Lian Li…), con filtros por nombre de producto para los que hacen también otras cosas (el receptor Bolt de Logitech no cuenta). Sirve para mostrar qué hay aunque falte OpenRGB o aunque no lo reconozca; si OpenRGB ya muestra algo del mismo fabricante, el de USB no se repite.
  - `/sys/class/leds` con `multi_index` rojo/verde/azul (LEDs multicolor del kernel, el teclado de muchas notebooks): se controlan escribiendo `multi_intensity` y `brightness`, sin OpenRGB, si hay permiso.
- **Ids estables:** `openrgb:<nombre>` (repetidos: `… #2`), `kernel:<led>` y `usb:<vid>:<pid>`. A OpenRGB se le pasa **siempre el número** del componente, que sale de listar justo antes: con un nombre, `--device` busca el texto y cambia a todos los que lo contienen (probado: `--device "ENE DRAM"` cambió los cuatro módulos de RAM).
- **`food` deja corriendo el servidor de OpenRGB** (`openrgb --server --noautoconnect`) si OpenRGB está instalado y no hay otro escuchando en el puerto 6742 (la app abierta, por ejemplo). Sin servidor, cada llamada al CLI revisa todo el hardware: **25 s** en la máquina de desarrollo; con el servidor, **0,04 s** listar y 0,07 s cambiar. El servidor muere con `food` (`PR_SET_PDEATHSIG`); si se cierra enseguida se espera 2 min para reintentar, y si OpenRGB se instala con `food` andando, arranca solo en menos de 10 s.
- **Qué se cambia:** modo, colores (`RRGGBB`) y brillo. La velocidad y las zonas por separado quedan afuera: el CLI de OpenRGB no informa qué modos las aceptan. Si un modo usa colores se deduce del nombre (`Off`, `Rainbow`, `Spectrum Cycle`… no).
- **Se guarda y se vuelve a poner:** cada `foo rgb set` suma lo elegido a `rgb.json`, junto a `config.json` (el modo, con el nombre exacto de OpenRGB), y `food` lo aplica al arrancar, en otro hilo. Recién arrancado, el servidor tarda unos 20 s en detectar todo y mientras tanto lista una parte (se vio: primero solo la RAM): `food` espera a que abra el puerto (para no tener dos procesos en el bus I2C) y hasta 90 s a que aparezca todo lo guardado, y aplica lo que haya. Muchas controladoras olvidan los colores al apagarse. `foo rgb apply` lo aplica a mano y `foo rgb forget` lo borra. No es una clave de `config.json`: es estado de hardware, con ids que dependen de la máquina.
- **La página «RGB» es extra** ([ADR 0009](0009-identical-to-design.md)): el artboard «Configuración» no la tiene, así que aparece con `settings.extra_pages`, después de Sistema. Usa los componentes del diseño (tarjetas, desplegable, stepper) y `foo rgb --json`. Sin OpenRGB ofrece instalarlo (`foo package install openrgb --terminal`). Los pedidos van de a uno y, por componente, solo el último (OpenRGB sin servidor no aguanta dos a la vez).
- **El contrato `--json`** de `foo rgb`: `{ backend: { program, installed, error, i2c }, devices: [{ id, name, kind, source, controllable, blocked?, index?, location, modes: [{ name, colors }], active_mode, zones, leds, color, brightness }] }`. `kind` es uno de 19 valores en kebab-case (`motherboard`, `cooler`, `led-strip`… u `other`); `blocked` es `backend-missing` o `not-listed`.

## Consecuencias

- Sin OpenRGB, la página muestra lo detectado por USB y el botón para instalarlo; las reglas de udev de OpenRGB se aplican después de reiniciar (o de volver a enchufar).
- La RAM y muchas placas de video y madre van por I2C: OpenRGB necesita el módulo `i2c-dev`. La página lo avisa cuando no hay `/dev/i2c-*`.
- Con OpenRGB instalado, siempre hay un proceso `openrgb --server` mientras corre `food`, que tiene tomados los dispositivos. La app de OpenRGB, si se abre, se conecta a él.
- Sin `food` (o antes de que arranque el servidor), `foo rgb` tarda lo que tarda OpenRGB en revisar el hardware.
- `foo settings rgb` abre la página; la lista de pestañas pasa de 17 a 18.

## Cómo se probó

- `cargo test -p foo-system rgb::` (14 pruebas) con un `openrgb` de mentira que anota sus argumentos y un `/sys` de mentira: la lista de OpenRGB (nombres con espacios, el modo activo con corchetes por fuera o por dentro de las comillas, nombres repetidos, tipos desconocidos), la tabla USB con los nombres reales de esta máquina, la mezcla OpenRGB + USB, un OpenRGB que falla, todos los cambios en una sola llamada, lo que se rechaza sin correr nada, los LEDs del kernel leídos y escritos, y lo guardado que vuelve al arrancar. `cargo test -p foo-cli rgb` (2) para las opciones de `set`.
- `foo rgb` y `foo rgb --json` en esta máquina, sin OpenRGB: detecta el Keychron, la placa ASRock y el hub Corsair (y no la cámara Elgato, el receptor Logitech ni la pantalla del gabinete DeepCool).
- Con OpenRGB 1.1 instalado (sin reiniciar: sus reglas de udev ya le dieron permiso sobre `/dev/hidraw*`, y con `i2c-dev`): `foo rgb` lista los cuatro módulos de RAM (ENE, `#2` a `#4`), el hub Corsair y la placa ASRock como controlables, y el Keychron como `not-listed`. Tardó **25 s** sin el servidor de OpenRGB. Su salida real quedó como prueba (`fixtures/openrgb-1.1-list-detailed.txt`).
- Con un servidor de OpenRGB a mano: `foo rgb` en 0,04 s; los primeros segundos lista solo la RAM. `foo rgb set 'openrgb:ENE DRAM' --mode static --color 00ff00 --brightness 50` cambió solo el primer módulo (0,07 s) y se guardó `Static`; después volvió a `Rainbow` con `foo rgb set` y `foo rgb forget` borró lo guardado (con `FOO_CONFIG` en una carpeta de prueba). Antes de pasar a números, la misma prueba por nombre cambió los cuatro módulos.
- La página, con `tools/settings-sheet.sh` (qml6 offscreen) en español y en inglés, con datos de ejemplo como los vería OpenRGB en esta máquina: nada se corta.

**No se probó:**
- El supervisor de `food` (arrancar el servidor, reintentar, restaurar al iniciar sesión): no se corrió un `food` de prueba, para no pisar el de la sesión real. Lo que hace se probó por partes: el servidor a mano y `restore_in` con espera en las pruebas.
- Otros componentes que no sean la RAM (la placa ASRock, el hub Corsair).
- Lo que hace `food` al arrancar en una sesión real.
- Un LED multicolor del kernel real (esta máquina no tiene) ni sus permisos.
- La página en Quickshell dentro de un niri anidado (solo en la hoja offscreen), ni en `en-XA`, ni sus estados sin OpenRGB o buscando (solo el de los datos de ejemplo).
