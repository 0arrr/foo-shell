# 0012 — Pantalla: monitores en caliente con «revertir», y luz nocturna mantenida por `food`

- Estado: aceptada
- Fecha: 2026-11-30

## Contexto

La página «Pantalla» del artboard de Ajustes muestra la distribución de los monitores (arrastrable), y para el elegido: activado, resolución, frecuencia, escala (100/125/150/200 %) y rotación; después de un cambio, el aviso «¿Mantener esta configuración? Se revierte en 15 s» con Revertir y Mantener. Abajo, la luz nocturna: encendida, temperatura de 2500 a 6500 K y «Automática» (del atardecer al amanecer). La UI solo dibuja: el núcleo tenía que dar los datos y hacer los cambios, en niri y en Hyprland.

Lo que había: `foo outputs` (nombre, enfocado, descripción) y nada para cambiar un monitor ni la temperatura de color.

## Decisión

- **Modelo aparte, `DisplayOutput`** (`foo-compositor/src/display/`): nombre, marca, modelo, descripción, encendido, posición y tamaño lógicos, frecuencia, escala, rotación, principal, enfocado y la lista de modos. No reemplaza a `Output` (que sigue chico, en el `Snapshot` y los eventos): se pide solo cuando hace falta. Dos métodos nuevos del trait `Compositor`, `displays()` y `configure_output()`, con una implementación por defecto que dice que el compositor no lo permite (Umbriel, por ahora). Sin compositor, la lista está vacía.
- **niri:** se lee con el pedido `Outputs` del socket y se cambia con `niri msg output <nombre> …` (la interfaz documentada; se le pasa el mismo `NIRI_SOCKET`). La posición va con `--` para que una coordenada negativa no parezca una opción.
- **Hyprland:** se lee `j/monitors all` (incluye los apagados) y cada cambio manda la regla completa con `keyword monitor`, armada con el estado actual más el cambio, porque Hyprland no cambia un ajuste suelto. Encender uno apagado: `preferred,auto,1`.
- **Validación en el núcleo, no en la UI:** el monitor tiene que existir; nunca se apaga el último encendido; uno apagado solo se puede encender; el modo tiene que estar en la lista del monitor (se elige la frecuencia exacta más cercana a menos de 0.5 Hz, y sin frecuencia el actual, el preferido o el de más Hz); escala de 0.5 a 4.
- **Revertir:** antes de cada `set` exitoso se guarda el estado de todos los monitores en `$XDG_RUNTIME_DIR/foo/display-revert.json`. `foo display revert` calcula los cambios para volver a eso en un orden que nunca deja la sesión sin pantalla (encender, después modo, escala, rotación y posición, y al final apagar) y borra lo guardado; `foo display keep` lo descarta. Cada `set` devuelve en `--json` el valor anterior (`previous`) con la misma forma que el nuevo. Se guarda lo de antes del **último** `set` (lo pedido); si la UI encadena dos cambios sin confirmar, `revert` deshace solo el segundo.
- **«Principal»** no existe en niri ni en Hyprland: foo llama principal al encendido que está en (0, 0) o, si ninguno, al de más arriba a la izquierda.
- **Los cambios de monitor son temporales**, como los de `niri msg output`: no se escriben en `~/.config/niri` ni en la configuración de Hyprland. Persistirlos (un archivo incluido que escriba foo) queda para otra decisión.
- **Luz nocturna:** la configuración (`night.enabled`, `temperature` 4500, `auto`, `latitude`/`longitude`) dice qué se quiere; `foo night` solo la cambia, y un hilo de **`food`** mantiene corriendo la herramienta (mira la configuración cada segundo y reinicia el proceso si el comando que corresponde cambió). Se usa la primera instalada: **wlsunset** (anda en cualquier compositor con `wlr-gamma-control` y calcula el atardecer), **gammastep** (también lo calcula) o **hyprsunset** (solo Hyprland, no lo calcula). Con la luz fija, wlsunset y gammastep reciben casi la misma temperatura de día y de noche. Con «Automática», se usa el modo de ubicación propio de la herramienta (`wlsunset -l/-L`, `gammastep -l lat:lon`); cuando la herramienta no puede (hyprsunset, o gammastep sin ubicación), `food` decide si es de noche con la ecuación del amanecer. Sin ubicación, el horario fijo es de 19:00 a 7:00. La ubicación sale de `night.latitude/longitude` o, si falta, de `weather.latitude/longitude` (leídas del JSON por nombre de clave, así no dependen de cómo se defina la sección del clima).
- El proceso muere con `food` (`PR_SET_PDEATHSIG`, desde el hilo de la luz nocturna, que vive lo que `food`); al terminar, el compositor vuelve la gamma a la normalidad. Una herramienta que se cierra en menos de 10 s se reintenta recién a los 30 s.

## Consecuencias

- La UI arma la página con `foo display --json` (monitores y luz nocturna juntos) y usa `set` → 15 s → `keep` o `revert`. Contrato en [display.md](../display.md).
- Si la persona ya corre su propio wlsunset o gammastep (por ejemplo desde la configuración de niri), van a pelear por la gamma: el segundo no consigue el control. Hay que apagar uno de los dos.
- Cada temperatura nueva reinicia la herramienta: la UI tiene que mandarla al soltar el control deslizante, no mientras se arrastra.
- Después de un `niri msg action load-config-file` o un reinicio del compositor, los monitores vuelven a lo que diga su configuración.
- `foo display set` en Hyprland usa la sintaxis clásica de `keyword`; si Hyprland ≥ 0.57 con configuración en Lua no la acepta, devuelve el error de Hyprland (`protocol`, código 1).

## Cómo se probó

- `cargo test --workspace` (fuera de dos pruebas de catálogos que fallan por textos de la ventana de Ajustes que está a medio hacer en `shell/settings/`, de otro cambio): lectura de monitores con el JSON **real** de un niri 26.04 anidado (`fixtures/display/niri-nested.json`) y con dos JSON armados con la forma de niri 26.04 y de `hyprctl monitors all -j` (tres monitores: uno con escala, uno rotado con un modo a medida, uno apagado); argumentos de `niri msg output` y reglas de `keyword monitor` para cada ajuste; validaciones (último monitor, modo inexistente, escala fuera de rango); plan de revertir; detección de herramientas con ejecutables de mentira en un `PATH` temporal; comandos de las tres herramientas en cada caso; amanecer y atardecer en Buenos Aires (±10 min), noche y día polar y horario fijo; el supervisor de `food` con `sleep` y `true` en lugar de una herramienta (arranca, reemplaza, apaga, espera antes de reintentar).
- **Contra un niri 26.04 anidado y aislado** (su propio socket, `XDG_RUNTIME_DIR` y `HOME` temporales): `foo display`, `set` de escala (125 %), posición (−100, 50, con coordenada negativa), modo y rotación, el error al apagar el último monitor, un monitor inexistente, `revert` (volvió la escala de 2 a 1.25) y `keep`. La rotación la acepta niri pero el backend winit no la aplica (sigue en `flipped-180`), así que no se vio un monitor rotado.
- **`food` aislado** (`dbus-run-session`, `HOME` y `XDG_RUNTIME_DIR` temporales, sin compositor) con un `wlsunset` de mentira en el `PATH` que anota sus argumentos y duerme: arrancó con `-t 3500 -T 3501 …`, `foo night temp 2800` lo reemplazó, `off` lo terminó, `on` lo volvió a arrancar, y al cerrarse `food` el proceso murió con él.
- `foo night`, `foo config set night.latitude …` y los errores de rango, con configuración temporal.
- Contra el niri **real** de la sesión, solo lectura: `foo display --json` (en ese momento no había ningún monitor conectado y dio `outputs: []`).

**No se probó:**
- Ningún cambio contra la sesión real (niri) ni contra un Hyprland real: no hay Hyprland en la máquina de desarrollo, así que `j/monitors all` y `keyword monitor` (clásica y con configuración Lua de 0.57) quedan sin verificar; el JSON de Hyprland es armado a mano.
- Varios monitores físicos en niri, apagar y encender uno de verdad, y cambiar entre modos reales (el niri anidado tiene un solo monitor `winit` con un solo modo).
- Ninguna herramienta de gamma de verdad: wlsunset, gammastep y hyprsunset no están instalados; sus argumentos salen de su documentación (que wlsunset pida la temperatura de día mayor que la de noche, que `gammastep -l 0:0 -t T:T` deje la temperatura fija y que hyprsunset acepte `-t`).
- La UI de la página «Pantalla» (la hace otro cambio).
