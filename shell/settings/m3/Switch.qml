// El interruptor de Material 3 del diseño: 52×32, borde de 2 px. Prendido: todo primary y la perilla de
// 24 (onPrimary) a la derecha; apagado: el riel surfaceContainerHighest con borde outline y la perilla
// de 16 (outline) a la izquierda.
import QtQuick
import "../.."

Control {
    id: root
    property var a: ({})
    property bool checked: false
    width: 52
    height: 32
    radius: Style.r(16)
    Accessible.role: Accessible.CheckBox
    Accessible.checkable: true
    Accessible.checked: checked

    Rectangle {
        anchors.fill: parent
        radius: Style.r(16)
        color: root.checked ? root.a.p : root.c.high
        border.width: 2
        border.color: root.checked ? root.a.p : root.c.outline
        Behavior on color { ColorAnimation { duration: Motion.enabled ? Motion.ms(200) : 0; easing.type: Easing.BezierSpline; easing.bezierCurve: Motion.emphasized } }

        Rectangle {
            property real d: root.checked ? 24 : 16
            width: d
            height: d
            radius: Style.r(12)
            anchors.verticalCenter: parent.verticalCenter
            x: root.checked ? parent.width - 5 - d : 5
            color: root.checked ? root.a.op : root.c.outline
            Behavior on x { NumberAnimation { duration: Motion.enabled ? Motion.ms(200) : 0; easing.type: Easing.BezierSpline; easing.bezierCurve: Motion.emphasized } }
            Behavior on d { NumberAnimation { duration: Motion.enabled ? Motion.ms(200) : 0; easing.type: Easing.BezierSpline; easing.bezierCurve: Motion.emphasized } }
        }
    }
}
