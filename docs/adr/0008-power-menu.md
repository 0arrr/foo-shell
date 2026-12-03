# 0008 — El menú de energía del diseño: seis acciones, confirmación con cuenta regresiva

- Estado: aceptada
- Fecha: 2026-11-30

## Contexto

El menú de energía de antes tenía cuatro botones en fila (Apagar, Reiniciar, Suspender, Cerrar sesión), números del 1 al 4 y ninguna confirmación. El diseño (artboard «Main.dc.html») es otra cosa:

- una tarjeta Material 3 de 504 px;
- un encabezado con `usuario@equipo · encendido hace …`;
- seis acciones en una grilla de 3 × 2;
- una confirmación con cuenta regresiva para las que cierran todo, y un estado «…ando»;
- atajos de una letra.

La base visual (colores M3, letra, íconos) ya estaba ([ADR 0007](0007-material-3-base.md)).

## Decisión

- **Núcleo:**
  - `foo power` suma `lock` (`loginctl lock-session`; sin sesión conocida, `lock-sessions`) y `hibernate` (`systemctl hibernate`).
  - Suma también `foo power info`, con `--json` `{user, host, uptime_seconds, can_hibernate}`. El usuario sale de `$USER`, `$LOGNAME` o `id -un`; el equipo y el tiempo encendido, de `/proc`; si se puede hibernar, de logind (`CanHibernate` por `busctl`; `null` si no contesta).
  - Configuración nueva: `power.countdown` (3 a 30, por defecto 10), la cuenta regresiva del diseño (su prop `countdown`).
- **UI:**
  - **Archivos:** `shell/power/PowerMenuCard.qml` es la tarjeta, con las medidas del artboard. `PowerMenu.qml` es la ventana que la contiene y le pasa lo de `foo power info`.
  - **Tarjeta y encabezado:** tarjeta de radio 28 con relleno 24, 20 entre las partes y sombra 0 12 32 al 38 %. Encabezado con un cuadrado de 48 en primaryContainer y el título a 24/32.
  - **Mosaicos:** 120 de alto y radio 20; con el mouse encima, radio 32 con la curva M3 `cubic-bezier(0.2, 0, 0, 1)` en 220 ms y la capa de estado al 8 %. El ícono va en un cuadrado de 56 de radio 18 en secondaryContainer; Apagar, en errorContainer y error.
  - **Confirmación:** caja de radio 20, título a 22/28, texto a 14/20 y barra de 4 px que se llena (en error para Apagar). Botones de texto y relleno de 40 de alto y radio 20.
  - **Pie:** los atajos y Cancelar.
  - **Teclado:** la tecla de cada acción sale del catálogo (`power-key-*`), así cada idioma usa sus iniciales: B·S·H·C·R·A en español, L·S·H·O·R·P en inglés. Las flechas recorren la grilla con un anillo de foco de 3 px que solo se ve usando el teclado. Esc vuelve atrás o cierra.
- **Diferencias con el diseño, a propósito:**
  - Bloquear, Suspender e Hibernar muestran su «…ando» 600 ms, cierran el menú y recién después actúan. En el diseño el «…ando» queda en pantalla, pero en el equipo real se vuelve de esas tres: el menú seguiría abierto encima del bloqueo o al despertar. Hibernar igual pide confirmación, como en el diseño.
  - Hibernar se ve apagado (38 %) y no se puede elegir si logind dice que el equipo no puede hibernar. El diseño no tiene ese caso.
  - El fondo detrás de la tarjeta es el escritorio atenuado (negro al 55 %), no el color liso del artboard.
- **Colores «on…» en la UI:** QML toma una propiedad `onAlgo` como manejador de señal, así que `Theme.qml` deja esos roles (`onPrimary`, `onSecondaryContainer`, …) solo dentro de `colors`. Se descubrió acá: el texto sobre los contenedores salía negro.

## Consecuencias

- `foo power` tiene seis acciones; los atajos y agentes que usaban las cuatro de antes siguen andando.
- `Bloquear` depende de que haya un bloqueador escuchando a logind. foo todavía no trae pantalla de bloqueo (artboard «DockShotLock», pendiente).
- `tools/ui-screens.sh` ahora pone un `systemctl` y un `loginctl` de mentira en el entorno aislado. Además `UI_SCREENS_ONLY=power` captura solo el menú.

## Cómo se probó

- `cargo test --workspace`, clippy y fmt. Pruebas nuevas:
  - qué comando corre cada acción (`lock` con y sin sesión, `hibernate`);
  - cómo se leen `/proc/uptime` y la respuesta de `CanHibernate`, y el texto del tiempo encendido;
  - `power.countdown` con su valor por defecto y su rango.
- `foo power info` en la máquina de desarrollo: `arao@foo`, el tiempo encendido real y `can_hibernate: false`, lo que logind contesta acá.
- `tools/power-sheet.sh` (qml6 offscreen, `foo` de mentira que no ejecuta nada): menú, menú sin hibernar, confirmación de Reiniciar y de Apagar, y «Apagando…», en español y en inglés (`docs/media/power/`). Comparado con el artboard: medidas, colores por rol, textos y orden coinciden.
- En un niri anidado y aislado, con Quickshell de verdad, `systemctl` y `loginctl` de mentira y el menú solo abierto y cerrado: se ve igual que en la hoja, con Hibernar apagado porque logind dice que no (`docs/media/power/real-niri-power-menu.png`).

**No se probó:**
- Ejecutar de verdad ninguna acción desde el menú: el código que las corre es el de antes, más las dos nuevas, probadas solo en su comando.
- El teclado y el mouse dentro de Quickshell: la confirmación y el «…ando» se vieron solo en la hoja offscreen.
- Bloquear con un bloqueador real.
- Hibernar en un equipo que pueda.
- La animación del radio con el mouse.
