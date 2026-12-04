// El delegado de una lista de KeyedModel: envuelve la fila y la anima (`animations.lists`). Una fila
// nueva crece desde 0 de alto con un fundido y un leve deslizamiento, así las de abajo se corren en vez
// de saltar; una que se va se achica hasta 0 y se funde. Lo de adentro lee su elemento en `modelData`
// y tiene que ocupar el ancho (`width: parent.width`).
import QtQuick

Item {
    id: row

    // El KeyedModel de la lista.
    required property var source
    required property string key
    required property bool fresh
    required property bool leaving
    // El último valor que tuvo: una fila que la vista todavía no destruyó no se queda sin datos.
    property var last: ({})
    readonly property var modelData: source.byKey[key] !== undefined ? source.byKey[key] : last
    onModelDataChanged: if (source.byKey[key] !== undefined) last = modelData
    default property alias content: box.data

    // 0 (escondida) a 1 (a la vista).
    property real shown: leaving || fresh ? 0 : 1

    width: parent ? parent.width : 0
    height: Math.ceil(box.height * shown)
    opacity: shown
    clip: shown < 1

    Item {
        id: box
        width: row.width
        height: childrenRect.height
        x: -Motion.slide * (1 - row.shown)
    }

    Component.onCompleted: if (shown < 1) enter.start()
    onLeavingChanged: {
        if (leaving) { enter.stop(); exit.start(); }
        else { exit.stop(); enter.start(); }
    }
    NumberAnimation { id: enter; target: row; property: "shown"; to: 1; duration: Motion.listsMs; easing.type: Motion.easeIn; easing.bezierCurve: Motion.curve }
    NumberAnimation { id: exit; target: row; property: "shown"; to: 0; duration: Motion.listsMs; easing.type: Motion.easeOut; easing.bezierCurve: Motion.curve }
}
