// El deslizador del diseño: 280 de ancho, «−» y «+» de 32, el riel de 16 (secondaryContainer) con la
// parte llena en primary y el valor a la derecha (64, 13, onSurfaceVariant). `fraction` va de 0 a 1.
// También se puede arrastrar o tocar el riel (devuelve la fracción con `dragged`).
import QtQuick
import "../.."

Item {
    id: root
    property var c: ({})
    property var a: ({})
    property real fraction: 0
    property string valueLabel: ""
    property string name: ""
    signal minus()
    signal plus()
    signal dragged(real fraction)

    width: 280
    height: 32
    Accessible.role: Accessible.Slider
    Accessible.name: name
    Accessible.description: valueLabel

    Control {
        id: minusBtn
        c: root.c
        radius: Style.r(16)
        width: 32; height: 32
        accessibleName: Tr.t("settings-less")
        onClicked: root.minus()
        Label { anchors.centerIn: parent; text: "−"; size: 18; color: minusBtn.hovered ? Qt.lighter(root.c.onSurface, 1.15) : root.c.onSurface }   // i18n: no (símbolo)
    }
    Rectangle {
        id: track
        anchors.left: minusBtn.right
        anchors.leftMargin: 10
        anchors.right: plusBtn.left
        anchors.rightMargin: 10
        anchors.verticalCenter: parent.verticalCenter
        height: 16
        radius: Style.r(8)
        color: Style.pixel ? "transparent" : root.a.sc
        clip: true
        // Pixel art: 20 bloques (artboard SettingsPixel).
        PixelBlocks {
            anchors.fill: parent
            ratio: root.fraction
            on: root.a.p
            off: root.c.high || root.a.sc
        }
        Rectangle {
            visible: !Style.pixel
            width: Math.max(0, Math.min(1, root.fraction)) * parent.width
            height: 16
            radius: Style.r(8)
            color: root.a.p
        }
        MouseArea {
            anchors.fill: parent
            anchors.margins: -8
            cursorShape: Qt.PointingHandCursor
            function emit(x) { root.dragged(Math.max(0, Math.min(1, (x - 8) / track.width))); }
            onPressed: mouse => emit(mouse.x)
            onPositionChanged: mouse => { if (pressed) emit(mouse.x); }
        }
    }
    Control {
        id: plusBtn
        c: root.c
        radius: Style.r(16)
        anchors.right: value.left
        anchors.rightMargin: 10
        width: 32; height: 32
        accessibleName: Tr.t("settings-more")
        onClicked: root.plus()
        Label { anchors.centerIn: parent; text: "+"; size: 18; color: plusBtn.hovered ? Qt.lighter(root.c.onSurface, 1.15) : root.c.onSurface }   // i18n: no (símbolo)
    }
    Label {
        id: value
        anchors.right: parent.right
        anchors.verticalCenter: parent.verticalCenter
        width: 64
        horizontalAlignment: Text.AlignRight
        text: root.valueLabel
        size: 13
        color: root.c.variant
    }
}
