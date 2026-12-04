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

## Agregado (0.6.2): Esc y un clic en el fondo cierran el menú

### Contexto

Con la barra de antes, Esc y un clic en el fondo de pantalla de foo no cerraban el menú abierto; un clic en otra ventana sí. En niri (`handlers/xdg_shell.rs`, `grab`), un popup con grab que cuelga de una capa recibe el teclado solo si esa capa acepta teclado (`keyboard_interactivity` distinto de `none`) en el momento del grab, y la ventana de la barra vieja no lo pedía nunca: Esc iba a la ventana enfocada. El grab del puntero, en cambio, deja pasar los clics a las superficies del mismo cliente sin cerrar el popup, y el fondo de pantalla es una capa del mismo Quickshell.

### Decisión

- `Bar.qml` pide el teclado (`WlrKeyboardFocus.OnDemand`) mientras el puntero está sobre la barra o hay un menú en pantalla (`OpenMenu.current`), y no lo pide fuera de eso. Pedirlo recién al abrir el menú no alcanza: Quickshell manda el cambio con el próximo cuadro de la barra, después del grab.
- Aun así, niri le da el teclado a la ventana de la barra (la del clic) y no al menú, y Qt no le entrega la tecla a ningún ítem (ni de la barra ni del menú). `MenuPopup` atiende Esc con un `Shortcut` de toda la aplicación, habilitado solo mientras ese menú está en pantalla; como hay uno solo a la vez, los atajos de varios menús (o de varias barras) no se pisan.
- `Wallpaper.qml`, con un menú en pantalla, toma el clic y llama a `OpenMenu.dismissCurrent()`, que cierra el menú con su animación.

### Consecuencias

- Esc cierra el menú; un clic en el fondo, también.
- Un clic en la barra (en una pastilla con menú o sin él) le da el teclado a la barra mientras el puntero sigue encima; al salir de la barra sin menú abierto vuelve a la ventana enfocada.
- Un clic en otra superficie de foo que no sea el fondo (el dock, una notificación) sigue sin cerrar el menú.

### Cómo se probó

En un niri anidado y aislado, con `bar.style fill`, kitty abierta y enfocada, clics con un puntero virtual y teclas con un teclado virtual (`wtype`), los dos solo contra el niri anidado, y la UI de esta versión (con los estilos nuevos):

- Calendario abierto → Esc, 3 veces, y Bluetooth abierto → Esc, 3 veces: se cierran las 6; después de cada una, lo que se tipea con el puntero sobre kitty llega a kitty.
- Calendario abierto → clic en el fondo: se cierra, y kitty recupera el teclado.
- Clic en un número de workspace (sin menú) y puntero fuera de la barra: el teclado vuelve a kitty.
- Esc sin ningún menú abierto: lo recibe kitty, foo no hace nada.
- Clic dentro de un menú abierto: sigue abierto. Calendario → Bluetooth sigue abriendo Bluetooth al primer clic.
- En el protocolo se vio que niri le da el teclado a la barra y no al menú, y que un `Item` con foco en la barra no recibía Esc (0 de 6); el `Shortcut` sí (6 de 6). Sin `topmost grabbing popup`, `surface missing from known popups` ni avisos QML nuevos.

**No se probó:**

- En la sesión real de la persona. El niri anidado a veces atendía la entrada en tandas (redibuja al ritmo del niri de afuera); con el movimiento y el clic en la misma tanda, la barra pedía el teclado tarde y el menú se abría sin teclado. En las pruebas se esperó a que la barra pidiera el teclado antes del clic; en una sesión normal el puntero pasa por la barra bastante antes.
- Esc con el campo del PIN de Bluetooth a la vista, con dos monitores, la barra `notch` y los menús de la bandeja.
- Un clic en el dock o en una notificación con un menú abierto (sigue sin cerrarlo).

## Agregado (0.7.1): un clic en el dock cierra el menú

### Contexto

Con un menú de la barra abierto, un clic en el dock no lo cerraba: el dock es del mismo Quickshell, así que niri no cierra el popup. Además, Qt (`QWindowPrivate::forwardToPopup`) le pasa primero al popup activo los eventos de puntero de las otras ventanas del programa, traducidos por coordenadas globales; en Wayland Qt no sabe dónde está cada capa (las cree a todas en el origen), así que un clic en el dock puede caer sobre un botón del menú (con la barra arriba, un ícono del dock caía sobre un día del calendario) y el dock nunca se entera.

### Decisión

- `Dock.qml`, con un menú en pantalla, toma el primer clic y cierra el menú (`OpenMenu.dismissCurrent()`); ese clic no hace nada más en el dock.
- El dock avisa cuándo el puntero está de verdad encima (`OpenMenu.pointerIn`, desde su `HoverHandler`: la entrada a una ventana no se reenvía al popup). Mientras tanto, `MenuPopup` pone arriba de todo un `MouseArea` que, con el primer clic, cierra el menú sin tocar nada de adentro.

### Consecuencias

- Un clic en el dock con un menú abierto cierra el menú y nada más; el siguiente clic ya actúa en el dock.
- Si otra ventana de foo (las notificaciones, por ejemplo) necesita lo mismo, alcanza con que avise `OpenMenu.pointerIn` y tome el clic como el dock.

### Cómo se probó

En un niri anidado y aislado, barra `fill` arriba, dock sin autohide con kitty fijada y dos ventanas de kitty, clics con un puntero virtual:

- Sin este cambio (solo con un `MouseArea` en el dock), calendario abierto → clic en el ícono del dock: 0 de 4; el clic seleccionaba el jueves 10 del calendario.
- Con el cambio: calendario abierto → clic en el dock, 3 de 3 se cierra, sin seleccionar ningún día y sin que el dock cambie de ventana. Igual con Bluetooth y con un clic derecho (no se abre el menú del dock). El clic siguiente en el dock sí cambia de ventana.
- Pasar el puntero por el dock y volver al calendario sin clicar: el calendario responde normal (las flechas de mes andan).
- Sin menú, el dock funciona como antes (clic, clic derecho, globo al pasar el puntero). Esc, el clic en el fondo y el cambio de calendario a Bluetooth siguen andando. Sin avisos QML nuevos ni errores de popups en los registros.
- Una pasada corta más sobre la 0.7.0 (con la barra que sube al arrancar): el clic en el dock, Esc, el fondo y el cambio de calendario a Bluetooth, una vez cada uno, bien.

**No se probó:** en la sesión real, con el dock escondido solo (`dock.autohide`), con dos monitores, con la barra abajo o a los costados, ni un clic en una notificación (sigue sin cerrar el menú).

## Agregado (0.7.2): un clic en una notificación cierra el menú

### Contexto

Las tarjetas de notificación son otra ventana del mismo Quickshell, como el dock: niri no cierra el menú con un clic ahí, y Qt le pasa primero al menú esos clics con las coordenadas mal traducidas.

### Decisión

`NotificationPopups.qml` hace lo mismo que el dock: avisa `OpenMenu.pointerIn` desde un `HoverHandler` sobre las tarjetas, y con un menú en pantalla toma el primer clic y cierra el menú, sin descartar la tarjeta ni disparar su acción.

### Consecuencias

- Un clic en una tarjeta con un menú abierto cierra el menú y nada más; el siguiente ya actúa en la tarjeta.

### Cómo se probó

En un niri anidado y aislado, barra `fill` arriba, con notificaciones persistentes (`notify-send -t 0 -u critical`, con un botón de acción) contra el bus aislado:

- Calendario abierto → clic en la tarjeta, 3 de 3: se cierra el menú, la tarjeta sigue, no se elige ningún día. Igual con Bluetooth.
- Calendario abierto → clic en el botón de acción: se cierra el menú y la acción no se dispara.
- Sin menú, el clic en la tarjeta y en su acción funcionan como antes. Pasar el puntero por la tarjeta y volver al calendario: el calendario responde normal.
- El clic en el dock y el paso de calendario a Bluetooth siguen andando. Sin avisos QML nuevos.

**No se probó:** en la sesión real, con dos monitores (`notifications.monitors`), con las notificaciones en otra posición que arriba a la derecha, ni con el centro de notificaciones.

**Esc, aparte:** en una de las tandas, con el niri anidado muy lento, Esc dejó de cerrar los menús después de pasar de calendario a Bluetooth (6 de 6), también sin este cambio. En la tanda siguiente, la misma secuencia cerró 18 de 18 y los atajos de Esc nunca salieron ambiguos: no se pudo reproducir ni encontrar la causa. Un solo `Shortcut` en el singleton `OpenMenu`, en vez de uno por menú, no sirve: Qt no lo dispara (no tiene ventana).
