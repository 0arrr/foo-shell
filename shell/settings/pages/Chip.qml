// Los chips del diseño (módulos, pestañas de diseño, «+ Agregar»): alto 32, relleno 0·12, radio 8 que
// se vuelve 16 al pasar el mouse (200 ms, la curva enfatizada). Elegido: secondaryContainer.
import QtQuick
import "../m3"
import "../../"

Control {
    id: root
    required property var s
    property string text: ""
    property bool selected: false
    property bool outlined: false     // las pestañas: borde outline y sin fondo
    property bool dashed: false       // «+ Agregar»: borde punteado
    property real hpad: 12
    c: s.c
    radius: Style.r(corner)
    property real corner: hovered ? 16 : 8
    Behavior on corner { NumberAnimation { duration: Motion.enabled ? Motion.cap(200) : 0; easing.type: Easing.BezierSpline; easing.bezierCurve: Motion.emphasized } }
    height: 32
    width: label.implicitWidth + hpad * 2
    accessibleName: text
    Accessible.checkable: !dashed
    Accessible.checked: selected

    Rectangle {
        visible: !root.dashed
        anchors.fill: parent
        radius: Style.r(root.corner)
        color: root.selected ? root.s.a.sc : (root.outlined ? "transparent" : root.s.c.card)
        border.width: 1
        border.color: root.selected ? root.s.a.sc : (root.outlined ? root.s.c.outline : root.s.c.outlineVariant)
    }
    DashedRect {
        visible: root.dashed
        anchors.fill: parent
        radius: Style.r(root.corner)
        strokeColor: root.s.c.outline
    }
    Label {
        id: label
        anchors.centerIn: parent
        text: root.text
        size: 13
        weight: root.dashed ? Font.Normal : Font.Medium
        color: root.selected ? root.s.a.osc : root.s.c.onSurface
    }
}
