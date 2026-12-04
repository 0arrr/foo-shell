// La barra al arrancar (`animations.bar`): sube desde su borde con un fundido. Espera la configuración
// de food (o 800 ms, si food no contesta) para saber si está encendida; mientras tanto la barra no se
// ve. Se usa en las dos barras (TopBar y Bar): `target` es lo que se mueve.
import QtQuick
import "../"

Item {
    id: rise

    required property var foo
    required property Item target
    // `top`, `bottom`, `left` o `right`: de dónde sale.
    property string edge: "top"
    // Cuánto viaja (lo que mide la barra, un poco más).
    property real distance: 56

    // 0 escondida en el borde, 1 en su lugar.
    property real t: 0
    property bool started: false
    // Ya está en su lugar. Quickshell calcula la máscara de clics (`mask`) con la posición que tiene
    // la barra en ese momento y no la recalcula cuando se mueve con un `Translate`: la ventana pone su
    // máscara recién cuando esto es `true` (mientras sube, la barra no recibe clics).
    readonly property bool done: started && t >= 1

    readonly property Translate shift: Translate {
        x: rise.edge === "left" ? -rise.distance * (1 - rise.t) : (rise.edge === "right" ? rise.distance * (1 - rise.t) : 0)
        y: rise.edge === "top" ? -rise.distance * (1 - rise.t) : (rise.edge === "bottom" ? rise.distance * (1 - rise.t) : 0)
    }

    function go() {
        if (started) return;
        started = true;
        wait.stop();
        if (Motion.barMs > 0) anim.start();
        else t = 1;
    }

    Binding {
        target: rise.target
        property: "opacity"
        value: rise.t
        when: rise.t < 1
    }

    NumberAnimation {
        id: anim
        target: rise
        property: "t"
        from: 0
        to: 1
        duration: Motion.barMs
        easing.type: Easing.BezierSpline
        easing.bezierCurve: Motion.emphasized
    }
    Timer { id: wait; interval: 800; onTriggered: rise.go() }
    Connections {
        target: rise.foo
        ignoreUnknownSignals: true
        function onConfigLoadedChanged() { if (rise.foo.configLoaded) rise.go(); }
    }
    Component.onCompleted: {
        target.transform = [shift];
        if (foo.configLoaded) go();
        else wait.start();
    }
}
