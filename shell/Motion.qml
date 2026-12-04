// El movimiento de la UI: las duraciones de las transiciones. Todo lo que se anima las toma de acá, así
// `animations.*` en la configuración las cambia de una vez (shell.qml copia `animations` a `config`):
// el interruptor general y el de cada componente las dejan en 0 (lo que aparece o desaparece lo
// hace de golpe) y `speed` las acorta o las alarga.
pragma Singleton
import QtQuick

QtObject {
    // `animations` de la configuración (puede faltar mientras carga).
    property var config: ({})

    readonly property bool enabled: config.enabled !== false
    // 50 a 200 (100 es lo normal; más es más rápido).
    readonly property real speed: Math.max(50, Math.min(200, Number(config.speed) || 100))
    function ms(base) { return Math.round(cap(base) * 100 / speed); }
    // En pixel art (Style.qml) lo que pasa por ms() o cap() no dura más de 120 ms, como el `120ms steps(3)` de los artboards.
    function cap(base) { return Style.pixel ? Math.min(base, 120) : base; }
    // ¿Está encendida la de ese componente?
    function on(kind) { return enabled && config[kind] !== false; }

    // Detalles (hover, un cambio de color).
    readonly property int fast: enabled ? ms(110) : 0
    // Lo normal: aparecer o desaparecer una tarjeta, una fila.
    readonly property int normal: enabled ? ms(170) : 0
    // Paneles grandes (lanzador, visor de fondos).
    readonly property int slow: enabled ? ms(220) : 0

    // Cada componente tiene la suya: en 0 si está apagada.
    readonly property int menusMs: on("menus") ? normal : 0
    readonly property int launcherMs: on("launcher") ? slow : 0
    readonly property int pickerMs: on("wallpaper_picker") ? slow : 0
    readonly property int notificationsMs: on("notifications") ? slow : 0
    readonly property int polkitMs: on("polkit") ? slow : 0
    readonly property int welcomeMs: on("welcome") ? slow : 0
    // El cambio de pestaña (lanzador y ajustes): un fundido corto.
    readonly property int tabsMs: on("tabs") ? normal : 0
    // Las filas que entran o salen de una lista (redes, dispositivos, eventos).
    readonly property int listsMs: on("lists") ? normal : 0
    // La barra al arrancar: sube desde su borde.
    readonly property int barMs: on("bar") ? ms(420) : 0
    // El cambio de tema o de fondo: los colores se funden de los viejos a los nuevos.
    readonly property int themeMs: on("theme") ? ms(450) : 0
    // El cambio de workspace en la barra (`animations.workspace`): "slide", "pop", "explode" u "off"
    // (también "off" con el interruptor general apagado).
    readonly property string workspace: !enabled ? "off"
        : (["slide", "pop", "explode", "off"].indexOf(config.workspace) >= 0 ? config.workspace : "explode")

    // La curva «emphasized» de Material 3, cubic-bezier(0.2, 0, 0, 1): la del diseño para cambios de
    // forma (el radio de un mosaico al pasar el mouse). Para `easing.bezierCurve`.
    // En pixel art es `steps(3)`: tres saltos parejos, sin nada en el medio (tramos casi verticales).
    readonly property var emphasized: Style.pixel ? steps3 : [0.2, 0, 0, 1, 1, 1]
    readonly property var steps3: [
        0.333, 0, 0.333, 0, 0.333, 0,          0.334, 0.333, 0.334, 0.333, 0.334, 0.333,
        0.666, 0.333, 0.666, 0.333, 0.666, 0.333, 0.667, 0.667, 0.667, 0.667, 0.667, 0.667,
        0.999, 0.667, 0.999, 0.667, 0.999, 0.667, 1, 1, 1, 1, 1, 1]

    // La curva de lo que entra y de lo que sale. Según `theme.style` (Style.qml): el vidrio entra con un
    // rebote corto (como el artboard «Liquid Glass») y el pixel art, a saltos (`steps(3)`). Quien la usa
    // pone también `easing.bezierCurve: Motion.curve` (solo cuenta con `Easing.BezierSpline`).
    readonly property int easeIn: Style.glass ? Easing.OutBack : (Style.pixel ? Easing.BezierSpline : Easing.OutCubic)
    readonly property int easeOut: Style.pixel ? Easing.BezierSpline : Easing.InCubic
    readonly property var curve: steps3
    // Cuánto se desplaza (px) un menú al entrar y la escala de la que parte.
    readonly property real slide: 8
    readonly property real from: 0.96
}
