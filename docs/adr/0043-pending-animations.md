# 0043 — Las animaciones que faltaban: pestañas, listas, salida de notificaciones, barra y tema

- Estado: aceptada
- Fecha: 2026-12-04

## Contexto

Ajustes › Animaciones tenía una sección «Se pueden agregar» con cinco ideas marcadas «pronto»: el cambio de pestaña, las filas que aparecen y se van, la salida de las notificaciones, la barra al arrancar y el cambio de tema. Se pidió terminarlas.

Las listas que llegan de `food` (redes, dispositivos, eventos) son arreglos nuevos en cada instantánea: un `Repeater` o una `ListView` con ese arreglo rehace todas las filas cada vez, así que no hay forma de saber cuál entró o cuál salió, y las transiciones de `ListView` (`add`, `remove`) no se disparan.

## Decisión

- Cuatro claves nuevas en `animations`, todas `true` por defecto y apagadas con el interruptor general: **`tabs`**, **`lists`**, **`bar`** y **`theme`**. La salida de las notificaciones va con la clave que ya existía, **`notifications`**: es el mismo componente. Las duraciones pasan por `Motion` (`tabsMs`, `listsMs`, `barMs`, `themeMs`), así `animations.speed` las cambia. La sección de ideas se quita.
- **Pestañas** (`tabs`, 170 ms): al cambiar de pestaña en el lanzador, los resultados aparecen con un fundido y suben 4 px, y la rayita de la pestaña cambia de color; al cambiar de página en los ajustes, la página entera hace lo mismo (8 px).
- **Listas** (`lists`, 170 ms): dos tipos nuevos en `shell/`. `KeyedModel` es un `ListModel` con una fila por clave (`ssid`, `address`, `id`) que se sincroniza con el arreglo: solo inserta, mueve o quita lo que cambió; una fila que sale queda con `leaving` hasta que termina la animación. `ListRow` es el delegado que envuelve la fila: la nueva crece desde 0 de alto con un fundido y un leve deslizamiento, la que se va se achica, así las demás se corren en vez de saltar. Las filas de la primera carga no se animan, ni las que una `ListView` vuelve a crear al desplazarse. Se usa en los menús de Wi-Fi y Bluetooth de la barra, en los eventos del día del calendario y en las páginas Red (redes disponibles y guardadas) y Bluetooth (vinculados y cercanos) de los ajustes.
- **Salida de las notificaciones** (`notifications`, 260 ms): la que vence, se descarta o empuja una nueva queda un rato en la pila marcada como «se va»: vuelve hacia el borde, se funde y se achica, y las demás se acomodan. No recibe clics mientras se va. El `Repeater` reusa la tarjeta que ya estaba a la vista (no la rehace), así que la salida arranca cuando cambia su `gone`; si llega otra a mitad de la salida y la tarjeta se rehace, sigue desde donde estaba en la curva.
- **Barra al arrancar** (`bar`, 420 ms, curva enfatizada): `BarRise` la hace subir desde su borde con un fundido, en las dos barras (la del diseño y la de antes). Espera a que `food` mande la configuración (`FooClient.configLoaded`, nuevo) para saber si está encendida, o 800 ms si no contesta; mientras tanto la barra no se ve. También pasa cuando la barra se vuelve a crear (al cambiar de estilo o al conectar un monitor). Quickshell calcula la máscara de clics con la posición de ese momento y no la recalcula cuando la barra se mueve con un `Translate`: mientras sube, la ventana usa una máscara vacía (la barra no recibe clics) y pone la suya recién cuando `BarRise.done`, ya en su lugar.
- **Tema** (`theme`, 450 ms): `Theme` funde cada color del que se veía al nuevo cuando cambia la paleta (un tema nuevo o los colores que salen del fondo). El primer tema que llega al arrancar no se funde. Solo cambia `Theme.qml`: todo lo que lee sus colores se funde solo.

## Consecuencias

- `foo config --json` suma `animations.tabs`, `animations.lists`, `animations.bar` y `animations.theme` (campos nuevos, el contrato lo permite).
- Durante el fundido del tema, el objeto `colors` se rehace en cada cuadro y toda la UI que lo usa se vuelve a evaluar (~27 cuadros a 60 Hz). Si se nota en máquinas lentas, `animations.theme` lo apaga.
- En el lanzador, al cambiar de pestaña el cuerpo queda vacío hasta que llegan los resultados de la pestaña nueva y recién ahí entra con el fundido (si `food` no contesta en 1,2 s, vuelve igual). Si no, se veía la lista de la pestaña anterior entrando con el fundido.
- `FooClient.themeLoaded` dice cuándo llegó el tema de `food`: hasta ahí rige uno de reserva, y ni ese ni el primero de `food` se funden (si no, al arrancar con un tema que no es foo-green la barra aparecía verde y se fundía al tema real). La pastilla del workspace sigue con su propio `Behavior on color`, de antes.
- Dos redes con el mismo nombre (una en dos bandas) son dos filas: la segunda lleva un sufijo en la clave.
- La agenda del calendario (varios días) no usa `KeyedModel`: sigue rehaciéndose de golpe.
- Al arrancar, la ventana de la barra ya reservó su franja antes de que la barra se vea: queda vacía ~100 ms.
- Con los estilos de `theme.style` (ADR 0045) las animaciones nuevas usan la curva del estilo (`Motion.easeIn`/`easeOut` con `Motion.curve`): en vidrio las filas y pestañas entran con un rebote corto y en pixel art van a saltos y duran como mucho 120 ms. En vidrio, `Theme.pick` aplica la transparencia sobre el color a mitad del fundido, y el desenfoque de la barra empieza recién cuando terminó de subir.
- Las claves de búsqueda `settings-search-animations-idea-*` pasan a `settings-search-animations-{tabs,lists,bar,theme}`.

## Cómo se probó

- `animations_can_be_turned_off` en `foo-config` suma los valores por defecto de las cuatro claves, que se apaguen y que un valor inválido se rechace. `shell/i18n/catalogs.js` regenerado con `tools/i18n-export.sh`.
- `qmllint`: los tres QML nuevos sin avisos; en los delegados que pasaron a `ListRow` hay algunos `unqualified` nuevos, del mismo tipo que los que ya había (ids de afuera del delegado). `qmllint` no detecta un manejador repetido: el lanzador se probó cargándolo con `tools/launcher-sheet.sh`.
- Un banco de pruebas con `qml6` offscreen: `KeyedModel` + `ListView` + `ListRow` (al cambiar `a,b,c` por `a,d,c`, `b` se va y `d` entra; a mitad de la animación la lista mide lo que corresponde y al final quedan `a,d,c`, sin filas nuevas marcadas), con las animaciones apagadas (cambia de golpe y sin avisos), `Theme` (el primer tema no se funde; el segundo pasa por colores intermedios y termina en el nuevo), la pila de notificaciones con una que vence (queda en `leaving` y después se quita) y `BarRise` (espera la configuración, sube, y devuelve la opacidad que tenía el destino; sin `configLoaded`, arranca a los 800 ms).
- Capturas con las hojas de ajustes (Red, Bluetooth, Animaciones), del lanzador, de la barra y de las notificaciones: se ven igual que antes, y la pestaña Animaciones muestra los cuatro interruptores nuevos.
- Después de fusionarse con los estilos vidrio y pixel art: las hojas de ajustes, lanzador, notificaciones y barra cargan offscreen en los tres estilos sin avisos, y el banco de pruebas repite el fundido del tema (en vidrio las superficies terminan translúcidas) y la salida de notificaciones (`cards` se vacía al terminar).
- **No se probó** en una sesión real de niri: ni la barra subiendo al iniciar sesión, ni el fundido del tema con un cambio de fondo real, ni redes o dispositivos reales entrando y saliendo, ni el rendimiento del fundido del tema en una máquina lenta, ni el desenfoque del vidrio detrás de la barra mientras sube.
