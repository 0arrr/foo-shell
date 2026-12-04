// Los botones del diseño. Normal: alto 40, relleno 0·20, radio 20, 14/500. `small`: alto 36, relleno
// 0·16 (0·14 en las herramientas), radio 18, 13/500, con borde opcional. Al pasar el mouse, 15 % más
// claro (como el `brightness(1.15)` del diseño).
import QtQuick
import "../../"

Control {
    id: root
    property var a: ({})
    property string text: ""
    property bool small: false
    property real hpad: small ? 16 : 20
    property color bg: a.sc
    property color fg: a.osc
    property color borderColor: "transparent"
    property real fontSize: small ? 13 : 14

    radius: Style.r(height / 2)
    height: small ? 36 : 40
    width: label.implicitWidth + hpad * 2
    accessibleName: text
    opacity: enabled_ ? 1 : 0.38

    // Pixel art: sombra dura de 2 px que se va al apretar (artboard SettingsPixel).
    StyleShadow { c: ({ surfaceContainerLowest: root.c.notch }); step: 0; offset: root.pressed ? 0 : Style.smallShadow }
    Rectangle {
        anchors.fill: parent
        radius: root.radius
        color: root.hovered ? Qt.lighter(root.bg, 1.15) : root.bg
        border.width: Style.pixel ? Style.edgeWidth : (root.borderColor.a > 0 ? 1 : 0)
        border.color: Style.pixel ? (root.c.outline || root.borderColor) : root.borderColor
    }
    Label {
        id: label
        anchors.centerIn: parent
        text: root.text
        size: root.fontSize
        weight: Font.Medium
        color: root.hovered ? Qt.lighter(root.fg, 1.15) : root.fg
    }
}
