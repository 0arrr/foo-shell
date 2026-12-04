# 0044 — Un solo menú de la barra a la vez

- Estado: aceptada
- Fecha: 2026-12-04

## Contexto

Con la barra de antes (`bar.style` `fill` o `notch`, `shell/bar/Bar.qml`) y un menú abierto (por ejemplo el calendario), un clic en otra pastilla (por ejemplo Bluetooth) se perdía: no cerraba el menú abierto ni abría el otro. Clicar la misma pastilla sí lo cerraba. Cada clic perdido dejaba en niri `surface missing from known popups` y en Quickshell `Creating a popup with a parent, ProxiedWindow(...) which does not match the current topmost grabbing popup`.

Cada menú es un `MenuPopup` (`PopupWindow` con `grabFocus: true`): un `xdg_popup` con grab, hijo de la ventana de la barra. El protocolo pide que un popup con grab nuevo cuelgue del popup que tiene el grab en ese momento; el segundo menú colgaba de la barra mientras el primero seguía con el grab, así que el compositor lo rechazaba, y el primero quedaba abierto porque nadie le bajaba `open`. Pasaba lo mismo con un clic justo después de cerrar un menú: la ventana sigue en pantalla mientras sale la tarjeta animada, y con ella el grab.

La barra del diseño (`modular`, `solid`) usa paneles propios y no tenía el problema.

## Decisión

- Un singleton nuevo, `shell/OpenMenu.qml`, guarda el `MenuPopup` que tiene la ventana en pantalla (abierto o saliendo).
- Cuando un `MenuPopup` se abre y hay otro en pantalla, el nuevo espera (`menuWaiting`) y le pide al otro que se cierre de golpe (`closeNow()`): el otro avisa a su dueño (`dismissed`) y saca la ventana sin la animación de salida (`menuCut`). Cuando esa ventana se va, `OpenMenu.released()` deja mostrarse al que esperaba, un tic después.
- Las propiedades internas de `MenuPopup` pasan a llevar `menu` adelante (`menuReveal` en vez de `shown`): `CalendarMenu` declara su propio `shown` (el mes que muestra) y tapaba el de la animación.
- Vale para todo lo que es `MenuPopup`: los menús de las pastillas, el calendario, el panel de agentes y los menús de la bandeja.

## Consecuencias

- Un clic en otra pastilla con un menú abierto cierra ese menú y abre el nuevo al primer intento.
- El menú que se reemplaza desaparece de golpe; el nuevo entra con su animación de siempre.
- Hay un solo menú de la barra en pantalla a la vez, también entre monitores.

## Cómo se probó

En un niri anidado y aislado (HOME, configuración, `XDG_RUNTIME_DIR` y bus propios), con `bar.style fill`, clics con un puntero virtual del niri anidado y la UI corrida desde una copia de `shell/`, antes y después del cambio:

- Calendario abierto → clic en Bluetooth, 3 veces: antes, Bluetooth se abría encima del calendario, que quedaba abierto; después, el calendario se cierra y Bluetooth se abre con ese clic, las 3 veces.
- Cerrar el calendario y clicar Bluetooth ~110 ms después, mientras la tarjeta sale, 3 veces: antes no se abría nada (y el clic siguiente tampoco); después, Bluetooth se abre las 3 veces.
- Abrir y cerrar el mismo menú con su pastilla sigue andando.
- El aviso de Qt `topmost grabbing popup` en esos casos: 6 antes, 0 después. Sin avisos QML nuevos.

**No se probó:**

- En la sesión real de la persona (regla del repo). El niri anidado redibuja al ritmo del niri de afuera, así que la animación de salida puede durar distinto que en una sesión normal.
- El error de niri `surface missing from known popups` no salió en el niri anidado ni antes ni después: no se pudo comprobar que desaparezca.
- Con dos monitores, la barra `notch`, ni los menús de la bandeja.
- Queda igual que antes (no lo toca este cambio): un clic en el fondo de pantalla de foo (otra capa del mismo Quickshell) no cierra el menú, y Esc tampoco, porque la barra vieja no pide el teclado; un clic en otra ventana sí lo cierra.
