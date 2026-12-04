// Un renglón de las listas del diseño (redes, dispositivos, aplicaciones): alto mínimo 64, relleno 8·20,
// separación 16; el ícono en un círculo de 40 (surfaceContainerHighest o, si está en uso,
// secondaryContainer), el nombre (15) y el detalle (13), una barra opcional de 200×12 y un botón de 36.
import QtQuick
import "../../"

Item {
    id: root
    property var c: ({})
    property var a: ({})
    property string icon: ""
    property bool active: false
    property string name: ""
    property string meta: ""
    property real bar: -1               // de 0 a 1; negativo: sin barra
    property string button: ""
    property bool buttonFilled: false   // primary (Conectar, Vincular); si no, con borde y texto primary
    property bool buttonEnabled: true
    signal pressed()
    signal barDragged(real fraction)

    width: parent ? parent.width : 0
    implicitHeight: Math.max(64, texts.implicitHeight + 16)

    Rectangle {
        id: iconCircle
        anchors.left: parent.left
        anchors.leftMargin: 20
        anchors.verticalCenter: parent.verticalCenter
        width: 40; height: 40; radius: Style.r(20)
        color: root.active ? root.a.sc : root.c.high
        PathIcon { anchors.centerIn: parent; path: root.icon; size: 20; color: root.active ? root.a.osc : root.c.onSurface }
    }
    Column {
        id: texts
        anchors.left: iconCircle.right
        anchors.leftMargin: 16
        anchors.right: barTrack.visible ? barTrack.left : btn.left
        anchors.rightMargin: 16
        anchors.verticalCenter: parent.verticalCenter
        spacing: 2
        Label { text: root.name; size: 15; color: root.c.onSurface; width: parent.width }
        Label { text: root.meta; size: 13; color: root.c.variant; width: parent.width; visible: text !== "" }
    }
    Rectangle {
        id: barTrack
        visible: root.bar >= 0
        anchors.right: btn.visible ? btn.left : parent.right
        anchors.rightMargin: 16
        anchors.verticalCenter: parent.verticalCenter
        width: 200; height: 12; radius: Style.r(6)
        color: Style.pixel ? "transparent" : root.a.sc
        clip: true
        // Pixel art: 20 bloques.
        PixelBlocks { anchors.fill: parent; ratio: root.bar; on: root.a.p; off: root.c.high || root.a.sc }
        Rectangle { visible: !Style.pixel; width: Math.max(0, Math.min(1, root.bar)) * parent.width; height: 12; radius: Style.r(6); color: root.a.p }
        MouseArea {
            anchors.fill: parent
            anchors.margins: -8
            cursorShape: Qt.PointingHandCursor
            function emit(x) { root.barDragged(Math.max(0, Math.min(1, (x - 8) / barTrack.width))); }
            onPressed: mouse => emit(mouse.x)
            onPositionChanged: mouse => { if (pressed) emit(mouse.x); }
        }
    }
    Button {
        id: btn
        visible: root.button !== ""
        anchors.right: parent.right
        anchors.rightMargin: 20
        anchors.verticalCenter: parent.verticalCenter
        c: root.c
        a: root.a
        small: true
        text: root.button
        enabled_: root.buttonEnabled
        bg: root.buttonFilled ? root.a.p : "transparent"
        fg: root.buttonFilled ? root.a.op : root.a.p
        borderColor: root.buttonFilled ? "transparent" : root.c.outline
        onClicked: root.pressed()
    }
}
