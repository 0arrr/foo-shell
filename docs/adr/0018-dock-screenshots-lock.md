# 0018 — Dock, capturas, pantalla de bloqueo e inactividad del artboard «Dock, capturas y bloqueo»

- Estado: aceptada
- Fecha: 2026-11-30

## Contexto

La ventana de Ajustes ya guardaba `dock.*`, `lock.*` e `idle.*` (ADR 0014), pero nada los leía: foo no tenía dock, ni pantalla de bloqueo, ni inactividad, y las capturas eran las de niri sin más. El artboard `DockShotLock.dc.html` (1440 × 800) muestra el dock, la barra de capturas con su aviso, la pantalla de bloqueo en sus estados y la tabla de inactividad (que ya está en Ajustes › Bloqueo). Fu no tenía nada de esto. La UI tiene que ser idéntica al artboard (ADR 0009) y solo dibujar.

## Decisión

**Núcleo**

- `foo dock [--json]` y el pedido `dock` de `food` (`foo-apps::dock`): las fijadas y, con `dock.running`, las abiertas sin fijar, con sus ventanas y cuál está enfocada. Una ventana va con su aplicación por `app_id` contra el id del `.desktop`, su última parte, el nombre y el programa de `Exec=`. `foo dock pin|unpin <app>` cambia `dock.pinned`.
- `foo screenshot region|window|screen [--delay] [--copy-only] [--dir]`, en el adaptador de compositor (`Compositor::screenshot`): niri usa sus acciones (`screenshot` con `path`, `screenshot-screen`, `screenshot-window`), que además copian al portapapeles; los demás, `grim` + `slurp` + `wl-copy` (Hyprland da la posición de la ventana con `activewindow`). Se guarda en `~/Imágenes/Capturas` (`xdg-user-dirs` + «Capturas» traducido). Cancelar no es un error. `foo screenshot [toggle|open|close]` abre la barra (evento `screenshot_tool`) y `foo screenshot folder` dice dónde se guarda.
- `foo lock` (evento `lock`), `foo lock status` y el pedido `lock_state`, con el que la UI avisa que el bloqueo quedó puesto. `food` escucha a logind (`foo-system::logind`): la señal `Lock` de la sesión bloquea, y antes de suspender (`lock.before_sleep`) bloquea con un inhibidor «delay» que suelta cuando la UI avisa (3 s como mucho). `FOO_NO_LOGIND=1` lo apaga, para las pruebas.
- `foo display off|on` (`Compositor::power_outputs`: niri `PowerOff/OnMonitors`, Hyprland `dpms`), para `idle.off`.

**UI** (`shell/dock/`, `shell/screenshot/`, `shell/lock/`; cada dibujo en un `*Content.qml` sin Quickshell)

- El dock: capa `top` abajo a 20 px; `dock.autohide` lo baja con la curva del diseño y una franja de 4 px en el borde lo trae; `dock.exclusive` reserva su alto; `dock.size` cambia el lado de los íconos. Los íconos son los del tema; si no hay, la inicial sobre `secondaryContainer`.
- La barra de capturas: en el monitor enfocado, capa `overlay`, con foco de teclado (Tab, Enter, Esc).
- La pantalla de bloqueo: `WlSessionLock` con `LockContent` en cada monitor y PAM (`PamContext`, servicio `foo-lock` si está, si no `login`). El paquete instala `/etc/pam.d/foo-lock` (`auth include login`).
- La inactividad (`Idle.qml`): un `IdleMonitor` por paso (`idle.dim|lock|off|suspend`), respetando a los programas que inhiben; `idle.media_inhibit` no suspende mientras un reproductor MPRIS está en «playing». Atenuar es una capa negra al 50 % (anda con cualquier pantalla, no toca el brillo).
- Atajos de niri: `Impr`, `Ctrl+Impr` y `Alt+Impr` pasan a `foo screenshot region|screen|window`, y se suman `Mod+Shift+S` (la barra) y `Mod+Alt+L` (`foo lock`, la tecla de swaylock que ya se sacaba). Lo mismo en el fragmento de Hyprland.

**Diferencias con el artboard** (lo más parecido posible, a propósito):

- La barra de capturas va en una sola línea. En el artboard, como está centrada con `left: 50%`, el navegador la limita a 720 px: «3 s» y «Copiar y guardar» se parten en dos renglones y el disparador queda angosto. Se tomó la intención (botones de 32 y 48 de alto, disparador redondo).
- El aviso con espera lleva « · » antes de «se copia…» (el artboard lo pega: «…la pantallase copia…»). Con «Ya», el aviso sale después de capturar y no antes, porque si no quedaría en la captura (y la región de niri congela la pantalla al abrirse).
- «Ventana» captura la ventana enfocada; el aviso dice «Elegí la ventana» como el diseño, pero niri no da por IPC dónde está cada ventana para elegirla con el mouse.
- El botón dice «Desbloquear» (el artboard, «Desbloquear (demo)»). El artboard llama «hyprlock» a la pantalla de bloqueo: es la de foo.
- La pantalla de bloqueo ocupa el monitor entero con las medidas del artboard (que la muestra en un recuadro de 720 × 405). El fondo del recuadro (#2E2A44) no es un rol del tema: es `surfaceContainerLow` con un 26 % de `inversePrimary` (#302942 en el tema violeta); el texto de ejemplo del campo es el texto al 54 %, como lo pinta el navegador.
- El nombre al pasar el mouse por el dock (el `title` del artboard, que el navegador muestra como globo del sistema) es un globo de Material 3 (`inverseSurface`).
- La línea del dock va entre las fijadas y las demás (en el artboard, antes de la séptima).
- El brillo al pasar el mouse es `brightness(1.15)` canal por canal, como el CSS.
- La letra: Roboto Flex no está instalada en la máquina de desarrollo; el artboard y la hoja salen con la de reemplazo de cada uno.

## Consecuencias

- `--json` nuevo: `foo dock`, `foo screenshot …`, `foo screenshot folder`, `foo lock status`, `foo display off|on`; pedidos `dock`, `screenshot_tool`, `lock`, `lock_state`; eventos `screenshot_tool` y `lock` (docs/food-protocol.md).
- `Compositor` suma `screenshot` y `power_outputs` (con valor por defecto). `foo-apps` suma `dock`, `foo-system` suma `logind`.
- Dependencias: en niri, ninguna; fuera de niri, `grim`, `slurp` y `wl-clipboard` (opcionales). El paquete instala `/etc/pam.d/foo-lock`.
- Con otra pantalla de bloqueo (hyprlock, swaylock) escuchando a logind, `foo power lock` despierta a las dos: hay que quedarse con una.
- Si la shell se cae con la pantalla bloqueada, la sesión queda bloqueada hasta que la shell vuelve (es el protocolo).

## Cómo se probó

- `tools/dock-lock-sheet.sh` (qml6 offscreen, datos de ejemplo del artboard solo en las hojas) contra el artboard renderizado en el mismo estado con zen-browser headless (sin la fuente de internet). Lado a lado en `docs/media/dock-lock/cmp-*.png`: dock normal, con el mouse encima y escondido; la barra al abrirse, con otra selección, con el mouse sobre el disparador y con el aviso (con y sin espera); el bloqueo con la hora, escribiendo y con la contraseña incorrecta. Medidas, radios, colores (de a un píxel en el fondo del bloqueo), textos y orden coinciden salvo lo dicho arriba. También en inglés y la pantalla de bloqueo a 1920 × 1080.
- Un niri anidado y aislado (HOME, `XDG_RUNTIME_DIR` y D-Bus propios, `food` con `FOO_NO_LOGIND=1` y un `foo` que no deja correr `foo power`): el dock con dos fijadas y una ventana abierta (el puntito), `foo dock --json`, `dock.autohide` (se esconde), `foo screenshot screen` (escribe el archivo con la acción de niri) y `window --copy-only`, la barra y el bloqueo (`foo lock` → niri «locking session» y `foo lock status` → `locked: true`). Capturas en `docs/media/dock-lock/real-nested-*.png`.
- `cargo test`, `cargo clippy -D warnings`, `cargo fmt --check` y `tools/check-niri.py` (sin teclas repetidas, `niri validate` sobre copias).
- **No se probó:** la contraseña con PAM (probarla tocaría el contador de `pam_faillock` del usuario real: no se hizo), desbloquear, la sacudida en vivo, nada de logind de verdad (la señal `Lock` y antes de suspender), suspender ni apagar monitores reales; Hyprland, `grim` y `slurp` (no están instalados); la región de niri (necesita elegir con el mouse); la capa de atenuar en Quickshell real; varios monitores; los íconos reales del tema dentro del dock (el niri aislado no tiene tema de íconos y dibujó las iniciales).

## Confirmado por la persona (2026-11-30)

Quedan `Mod+Alt+L` (bloquear) y `Mod+Shift+S` (la barra de capturas). Los atajos de emojis y portapapeles del diseño (`Super+.`, `Super+V`) no se agregan: esas teclas ya están usadas en la config de niri; `foo launcher toggle emoji|clipboard` sigue disponible.

También pidió fijar aplicaciones con el clic derecho: en el dock, un menú de Material 3 (`shell/ContextMenu.qml`: surfaceContainer, radio 4, opciones de 48) con «Fijar en el dock» / «Quitar del dock» y «Nueva ventana» si está abierta; en el launcher, el mismo menú en cada aplicación. Pasa por `foo dock pin|unpin`. El diseño no tiene este menú: es lo más parecido a los menús del resto del canvas. Para que entre, la ventana del dock tiene 140 px arriba en vez de 56 (transparentes y fuera de la máscara de entrada). Probado en hojas (`dock-menu`, `launcher-menu`); **no** con clics reales en Quickshell.

## Después: el bloqueo en Quickshell real (2026-11-30)

`tools/lock-screens.sh` lo prueba en un niri anidado y aislado. La barra de capturas y el menú de energía ahora sí se dibujan (`docs/media/dock-lock/real-nested-screenshot-toolbar.png`, `docs/media/power/real-niri-power-menu.png`). El bloqueo funciona (`foo lock status`: bloqueada) y se ve como en las hojas: la hora, «Contraseña incorrecta» con Enter y el campo vacío, y los puntos al escribir (`docs/media/dock-lock/real-nested-lock-*.png`). niri no deja capturar la pantalla bloqueada, así que esas capturas las guarda la shell (`FOO_TEST_SHOTS`). En el entorno aislado no hay `USER` y la inicial sale «?». Sigue **sin probarse** una contraseña con PAM y desbloquear. Quickshell en esta máquina sigue siendo el compilado con Qt 6.12.0 (avisa al arrancar).

