// El desplegable del diseño: alto 40, relleno 0·16, radio 12, borde de 1 px outline, el valor (14) y una
// flecha de 14. Al tocarlo abre un menú con `options` ([{ value, label }]) y avisa con `picked`.
import QtQuick
import "../../"

Control {
    id: root
    property var a: ({})
    property string text: ""
    property var options: []
    property var current
    signal picked(var value)

    radius: Style.r(12)
    height: 40
    width: row.implicitWidth + 32
    accessibleName: text
    Accessible.role: Accessible.ComboBox
    onClicked: if (options.length > 0) menu.open()

    Rectangle {
        anchors.fill: parent
        radius: Style.r(12)
        color: root.hovered && root.options.length > 0 ? Qt.rgba(1, 1, 1, 0.08) : "transparent"
        border.width: 1
        border.color: root.c.outline
    }
    Row {
        id: row
        anchors.centerIn: parent
        spacing: 8
        Label { text: root.text; size: 14; color: root.c.onSurface; anchors.verticalCenter: parent.verticalCenter }
        PathIcon { path: "M6 9l6 6 6-6"; size: 14; strokeWidth: 2.4; color: root.c.variant; anchors.verticalCenter: parent.verticalCenter }
    }

    Menu {
        id: menu
        c: root.c
        a: root.a
        anchorItem: root
        options: root.options
        current: root.current
        onPicked: value => root.picked(value)
    }
}
