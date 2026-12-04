// Los botones segmentados del diseño: alto 40, relleno 0·16, borde de 1 px outline que se pisan (-1 px),
// los extremos redondeados (20); el elegido en secondaryContainer. En pixel art (artboard SettingsPixel):
// bordes de 2 px, el elegido en `primary` lleno y el que no, con el mouse encima, en secondaryContainer.
// `options`: [{ value, label }].
import QtQuick
import "../../"

Row {
    id: root
    property var c: ({})
    property var a: ({})
    property var options: []
    property var current
    signal picked(var value)

    spacing: Style.pixel ? -2 : -1
    Accessible.role: Accessible.Grouping

    Repeater {
        model: root.options
        Control {
            id: seg
            required property var modelData
            required property int index
            readonly property bool on: modelData.value === root.current
            readonly property bool first: index === 0
            readonly property bool last: index === root.options.length - 1
            c: root.c
            radius: Style.r(20)
            height: 40
            width: segLabel.implicitWidth + 32
            accessibleName: modelData.label
            Accessible.checkable: true
            Accessible.checked: on
            onClicked: root.picked(modelData.value)

            // Un rectángulo con solo dos esquinas redondeadas.
            Rectangle {
                anchors.fill: parent
                color: Style.pixel
                    ? (seg.on ? root.a.p : (seg.hovered ? root.a.sc : "transparent"))
                    : (seg.on ? (seg.hovered ? Qt.lighter(root.a.sc, 1.15) : root.a.sc) : "transparent")
                border.width: Style.pixel ? 2 : 1
                border.color: root.c.outline
                topLeftRadius: Style.r(seg.first ? 20 : 0)
                bottomLeftRadius: Style.r(seg.first ? 20 : 0)
                topRightRadius: Style.r(seg.last ? 20 : 0)
                bottomRightRadius: Style.r(seg.last ? 20 : 0)
            }
            Label {
                id: segLabel
                anchors.centerIn: parent
                text: seg.modelData.label
                size: 13
                weight: Font.Medium
                color: seg.on ? (Style.pixel ? root.a.op : root.a.osc) : (seg.hovered ? Qt.lighter(root.c.onSurface, 1.15) : root.c.onSurface)
            }
        }
    }
}
