// Encabezado de un menú: título y un interruptor de encendido.
import QtQuick
import "../../"

Item {
    id: root

    required property var palette_
    required property string title
    required property bool on
    property string subtitle: ""
    signal toggled()

    width: parent ? parent.width : 0
    height: 34

    Column {
        anchors { left: parent.left; verticalCenter: parent.verticalCenter }
        spacing: 1
        Text {
            text: root.title
            color: root.palette_.text
            font { family: Fonts.family; pixelSize: 14; bold: true }
        }
        Text {
            visible: root.subtitle !== ""
            text: root.subtitle
            color: root.palette_.dim
            font { family: Fonts.family; pixelSize: 11 }
        }
    }

    // Interruptor.
    Rectangle {
        id: track
        anchors { right: parent.right; verticalCenter: parent.verticalCenter }
        width: 40
        height: 22
        radius: Style.r(11)
        color: root.on ? root.palette_.accent : root.palette_.surface

        Rectangle {
            x: root.on ? parent.width - width - 3 : 3
            anchors.verticalCenter: parent.verticalCenter
            width: 16
            height: 16
            radius: Style.r(8)
            color: root.on ? root.palette_.base : root.palette_.dim
            Behavior on x { NumberAnimation { duration: 120 } }
        }

        MouseArea {
            anchors.fill: parent
            cursorShape: Qt.PointingHandCursor
            onClicked: root.toggled()
        }
    }
}
