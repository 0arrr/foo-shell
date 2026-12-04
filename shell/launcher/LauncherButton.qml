// Un botón de texto de los artboards del lanzador: alto 40 (o 36), radio la mitad del alto, relleno a
// los costados y el texto en 14 medio. Sin fondo es un botón de texto («Quitar», «Cancelar»); con
// `bg`, uno lleno («Instalar», «Autorizar») o tonal («Listo»). Al pasar el mouse se aclara (como el
// `brightness(1.1)` del artboard) y con el foco del teclado lleva el anillo de 3 px.
import QtQuick
import "../"

Rectangle {
    id: root
    // Pixel art: al apretar se hunde 2 px (artboards `*Pixel`).
    transform: Translate { x: Style.press(area.pressed); y: Style.press(area.pressed) }

    property string text: ""
    property real padding: 16
    property color bg: "transparent"
    property color fg: "white"
    property color focusColor: "white"
    signal clicked()

    implicitWidth: label.implicitWidth + 2 * padding
    implicitHeight: 40
    width: implicitWidth
    height: implicitHeight
    radius: Style.r(height / 2)
    color: area.containsMouse && enabled && bg.a > 0
        ? Qt.rgba(Math.min(1, bg.r * 1.1), Math.min(1, bg.g * 1.1), Math.min(1, bg.b * 1.1), bg.a) : bg
    activeFocusOnTab: true
    Accessible.role: Accessible.Button
    Accessible.name: text
    Accessible.onPressAction: if (enabled) clicked()
    Keys.onReturnPressed: if (enabled) clicked()
    Keys.onSpacePressed: if (enabled) clicked()

    Text {
        id: label
        anchors.centerIn: parent
        text: root.text
        color: root.fg
        font { family: Fonts.family; pixelSize: 14; weight: Fonts.weight(Font.Medium); styleName: Fonts.style(Font.Medium)}
    }
    // El anillo de foco: 3 px de `secondary`, 2 px afuera.
    Rectangle {
        visible: root.activeFocus
        anchors { fill: parent; margins: -5 }
        radius: Style.pixel ? 0 : root.radius + 5
        color: "transparent"
        border.width: Style.pixel ? Style.focusWidth : 3
        border.color: root.focusColor
    }
    MouseArea {
        id: area
        anchors.fill: parent
        hoverEnabled: true
        enabled: root.enabled
        cursorShape: Qt.PointingHandCursor
        onClicked: root.clicked()
    }
}
