// Un foodie dibujado y animado (motor: FoodieDraw.js, portado del canvas de diseño).
//
//   Foodie { species: "robot"; foodieState: "thinking"; width: 96 }
//
// El alto sale solo de la proporción del diseño (122 / 100); con un alto propio (la caja de 26 × 30 de
// la barra, la de 40 × 46 del panel) el dibujo entra centrado, como el <svg> del artboard. `time`
// avanza solo mientras `running`; las capturas usan `clock` (un reloj de afuera).
import QtQuick
import "FoodieDraw.js" as Draw

Canvas {
    id: root

    property string species: "robot"
    property string foodieState: "idle"
    // Mira a la izquierda (-1) o a la derecha (1).
    property int face: 1
    // Para que no parpadeen todos a la vez.
    property real seed: 0
    // Cuánto se adelanta su reloj (el `t + i * 0.7` del diseño): que no se muevan todos juntos.
    property real phase: seed * 0.7
    property bool shadow: true
    // Las zetas de dormir (el único texto del dibujo); la barra y el panel del diseño no las llevan.
    property bool texts: true
    property bool running: true
    property real time: 0
    // Un reloj de afuera (segundos), para que varios foodies vayan juntos cuadro por cuadro en las
    // capturas y videos. Con −1 usa el suyo.
    property real clock: -1
    readonly property real t: (clock >= 0 ? clock : time) + phase
    // 12 cuadros por segundo, como el diseño.
    property int frameMs: 83

    implicitWidth: 96
    implicitHeight: Math.round(width * 1.22)
    // Immediate y no Cooperative: con Cooperative, en la ventana de los foodies de Quickshell (una
    // capa transparente) el Canvas quedaba vacío; Immediate y Threaded sí dibujan (probado en un niri
    // anidado). Son dibujos chicos: alcanza con el hilo principal.
    renderStrategy: Canvas.Immediate

    onPaint: {
        const ctx = getContext("2d");
        Draw.fit(ctx, width, height);
        Draw.draw(ctx, species, foodieState, t, { face: face, seed: seed, shadow: shadow, texts: texts });
    }

    onTChanged: requestPaint()
    onSpeciesChanged: requestPaint()
    onFoodieStateChanged: requestPaint()
    onFaceChanged: requestPaint()
    onWidthChanged: requestPaint()
    // Un Canvas creado en una ventana que todavía no se ve (la de los foodies nace invisible) no se
    // dibuja solo cuando aparece: hay que pedirlo (probado en un niri anidado).
    onAvailableChanged: if (available) requestPaint()
    onVisibleChanged: if (visible) requestPaint()
    onHeightChanged: requestPaint()

    Timer {
        interval: root.frameMs
        repeat: true
        running: root.running && root.visible && root.clock < 0
        onTriggered: root.time += root.frameMs / 1000
    }
}
