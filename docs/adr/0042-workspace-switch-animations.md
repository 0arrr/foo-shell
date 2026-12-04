# 0042 — Animaciones al cambiar de workspace en la barra

- Estado: aceptada
- Fecha: 2026-12-04

## Contexto

Se pidió que el módulo de workspaces de la barra se anime al pasar de uno a otro, y que una de las animaciones sea «como de explosión». Ajustes › Animaciones ya lo tenía como idea («la pastilla de color se desliza de un espacio al siguiente»).

El artboard «Topbar» no dice cómo se anima el cambio. Además, el módulo de la barra del diseño (TopBarContent.qml) tenía `Behavior` en el ancho de las pastillas que nunca se veían: el `Repeater` recibía la lista de workspaces, que llega nueva con cada instantánea de `food`, y rehacía todos los delegados en cada cambio.

## Decisión

- Una clave nueva, **`animations.workspace`**: `slide`, `pop`, `explode` (por defecto) u `off`. Con `animations.enabled` apagado vale `off`. Se elige en Ajustes › Animaciones › «Cambio de espacio de trabajo» (reemplaza a la idea).
  - `slide`: una pastilla aparte (`marker`) viaja hasta el workspace nuevo; el borde que va adelante tarda 200 ms y el de atrás 380 ms, así se estira en el camino. Con números va debajo de las cifras.
  - `pop`: el nuevo aparece con un rebote (escala de 0,2 a 1, `OutBack`).
  - `explode`: el que se deja se infla, desaparece y se vuelve a armar apagado; en su centro hay un destello, una onda que se abre y 18 chispas con los colores del tema (primary, onPrimaryContainer y onTertiaryContainer) que salen volando, más lejos en el sentido de la barra (donde hay lugar) y caen un poco. Después, el nuevo aparece con el mismo rebote de `pop`.
- Las duraciones pasan por `Motion.ms`, así `animations.speed` las cambia.
- El `Repeater` recibe la **cantidad** de workspaces y cada delegado lee el suyo de la lista: los delegados ya no se rehacen y sus animaciones (también la del ancho) se ven.
- Solo en la barra del diseño (`modular` y `solid`, la de por defecto). La de antes (`fill` y `notch`, Bar.qml) queda como estaba.
- La hoja de pruebas de la barra suma `--TOPBAR_WS_ANIM=<estilo> --TOPBAR_WS_AT=<ms>`: pasa del workspace 2 al 6 y captura esos milisegundos después.

## Consecuencias

- `foo config --json` suma `animations.workspace` (un campo nuevo, el contrato lo permite).
- Las chispas pueden salir unos píxeles de la cápsula; siguen dentro de la franja de la barra.
- Si un workspace se agrega antes del activo, el índice del activo cambia y se anima como un cambio.

## Cómo se probó

- `the_workspace_animation_can_be_chosen` en `foo-config`: el valor por defecto (`explode`), los cuatro valores y que uno inválido se rechace sin guardarse. `cargo test --workspace` completo en verde (778 pasadas, 1 ignorada que pide las bases reales de pacman), con `the_qml_module_is_up_to_date`: `shell/i18n/catalogs.js` regenerado con `tools/i18n-export.sh`.
- `qmllint` sin errores nuevos en los tres archivos QML.
- Con la hoja de la barra (qml6 offscreen): capturas de `slide`, `pop` y `explode` a los 0, 60, 140, 260 y 600 ms del cambio; en las tres se ve la animación y al final queda el workspace 6 activo, igual que sin animación.
- **No se probó** en una sesión real de niri, con la barra a un costado o abajo, en el notch (isla), con el estilo `numbers` o `dots` ni en Ajustes (solo el código de la opción).
