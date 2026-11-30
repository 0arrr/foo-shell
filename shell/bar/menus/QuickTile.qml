// Una baldosa de ajustes rápidos: se enciende y se apaga con un clic (Wi-Fi, Bluetooth, no molestar).
import QtQuick
import "../../"

Rectangle {
    id: root

    required property var palette_
    property string glyph: ""
    property string title: ""
    property string subtitle: ""
    property bool on: false
    signal clicked()

    height: 54
    radius: 14
    color: on ? palette_.accent : palette_.surface
    opacity: area.containsMouse ? 0.88 : 1

    Row {
        anchors { fill: parent; leftMargin: 14; rightMargin: 10 }
        spacing: 10

        Text {
            anchors.verticalCenter: parent.verticalCenter
            text: root.glyph
            color: root.on ? root.palette_.base : root.palette_.text
            font { family: "Symbols Nerd Font"; pixelSize: 20 }
        }

        Column {
            anchors.verticalCenter: parent.verticalCenter
            width: parent.width - 20 - parent.spacing
            spacing: 1
            Text {
                width: parent.width
                text: root.title
                elide: Text.ElideRight
                color: root.on ? root.palette_.base : root.palette_.text
                font { family: Fonts.family; pixelSize: 13; bold: true }
            }
            Text {
                width: parent.width
                visible: root.subtitle !== ""
                text: root.subtitle
                elide: Text.ElideRight
                color: root.on ? root.palette_.base : root.palette_.dim
                font { family: Fonts.family; pixelSize: 11 }
            }
        }
    }

    MouseArea {
        id: area
        anchors.fill: parent
        hoverEnabled: true
        cursorShape: Qt.PointingHandCursor
        onClicked: root.clicked()
    }
}
