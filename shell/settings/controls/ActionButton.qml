// Un botón de acción (no un ajuste): anterior, siguiente, aleatorio...
import QtQuick
import "../../"

Rectangle {
    id: root

    required property var palette_
    property string label: ""
    property bool primary: false
    signal clicked()

    width: text.implicitWidth + 28
    height: 30
    radius: Style.r(15)
    color: primary ? palette_.accent : (area.containsMouse ? palette_.surface : "transparent")
    border.width: primary ? 0 : 1
    border.color: palette_.surface

    Text {
        id: text
        anchors.centerIn: parent
        text: root.label
        color: root.primary ? root.palette_.base : root.palette_.text
        font { family: Fonts.family; pixelSize: 12; bold: root.primary }
    }
    MouseArea {
        id: area
        anchors.fill: parent
        hoverEnabled: true
        cursorShape: Qt.PointingHandCursor
        onClicked: root.clicked()
    }
}
