// Un interruptor: apagado o prendido.
import QtQuick
import "../../"

SettingRow {
    id: root

    required property var writer
    required property string key
    property bool fallback: false

    readonly property bool on: writer.read(key, fallback) === true
    // Un botón opcional para ver lo que hace el ajuste: su texto y el comando de `foo` que corre.
    property string demoLabel: ""
    property var demo: []

    Row {
        spacing: 12

        ActionButton {
            visible: root.demo.length > 0
            palette_: root.palette_
            label: root.demoLabel
            onClicked: root.writer.run(root.demo)
        }

        Rectangle {
            y: 3
            width: 44
            height: 24
            radius: Style.r(12)
            color: root.on ? root.palette_.accent : root.palette_.surface
            Behavior on color { ColorAnimation { duration: 120 } }

            Rectangle {
                x: root.on ? parent.width - width - 3 : 3
                anchors.verticalCenter: parent.verticalCenter
                width: 18
                height: 18
                radius: Style.r(9)
                color: root.on ? root.palette_.base : root.palette_.dim
                Behavior on x { NumberAnimation { duration: 120 } }
            }
            MouseArea {
                anchors.fill: parent
                cursorShape: Qt.PointingHandCursor
                onClicked: root.writer.set(root.key, !root.on)
            }
        }
    }
}
