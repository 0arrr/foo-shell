// El aviso de abajo del diseño (snackbar): mínimo 420 de ancho, alto 48, radio 12, inverseSurface con
// sombra; el texto (14) y dos botones de texto en inversePrimary.
import QtQuick
import QtQuick.Effects
import "../../"

Item {
    id: root
    property var c: ({})
    property var a: ({})
    property string text: ""
    property var actions: []        // [{ label, run }]

    width: Math.max(420, row.implicitWidth + 24)
    height: 48
    Accessible.role: Accessible.AlertMessage
    Accessible.name: text

    Rectangle {
        id: body
        anchors.fill: parent
        radius: Style.r(12)
        color: root.c.inverse
        layer.enabled: true
        layer.effect: MultiEffect {
            shadowEnabled: true
            shadowColor: Qt.rgba(0, 0, 0, 0.3)
            shadowBlur: 0.6
            shadowVerticalOffset: 4
        }
    }
    Row {
        id: row
        anchors.fill: parent
        anchors.leftMargin: 16
        anchors.rightMargin: 8
        spacing: 12
        Label { text: root.text; size: 14; color: root.c.onInverse; width: parent.width - actionsRow.width - 12; height: parent.height }
        Row {
            id: actionsRow
            anchors.verticalCenter: parent.verticalCenter
            Repeater {
                model: root.actions
                Button {
                    required property var modelData
                    c: root.c
                    a: root.a
                    small: true
                    hpad: 12
                    fontSize: 14
                    text: modelData.label
                    bg: "transparent"
                    fg: root.a.inv
                    onClicked: modelData.run()
                }
            }
        }
    }
}
