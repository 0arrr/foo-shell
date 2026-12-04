// La barra de progreso de una pista: el tiempo de cada lado y un tirador que se arrastra. Solo
// dibuja y avisa con una señal al soltar; quien lo usa manda el salto a `foo media position`.
//
// Mientras se arrastra muestra lo que la persona eligió y no la posición que sigue avanzando.
import QtQuick
import "../../"

Item {
    id: root

    required property var palette_
    // En segundos.
    property real position: 0
    property real length: 0
    property bool seekable: true

    // Se soltó el tirador: el segundo al que ir.
    signal seekRequested(real seconds)

    width: parent ? parent.width : 0
    height: 30

    property bool dragging: false
    property real pending: 0
    readonly property real shown: dragging ? pending : position
    readonly property real ratio: length > 0 ? Math.max(0, Math.min(1, shown / length)) : 0

    function clock(seconds) {
        const total = Math.max(0, Math.floor(seconds));
        const h = Math.floor(total / 3600), m = Math.floor(total % 3600 / 60), s = total % 60;
        const two = n => (n < 10 ? "0" : "") + n;
        return h > 0 ? h + ":" + two(m) + ":" + two(s) : m + ":" + two(s);
    }

    Text {
        id: left
        anchors { left: parent.left; verticalCenter: parent.verticalCenter }
        width: 44
        text: root.clock(root.shown)
        color: root.palette_.dim
        font { family: Fonts.family; pixelSize: 11 }
    }
    Text {
        id: right
        anchors { right: parent.right; verticalCenter: parent.verticalCenter }
        width: 44
        horizontalAlignment: Text.AlignRight
        text: root.clock(root.length)
        color: root.palette_.dim
        font { family: Fonts.family; pixelSize: 11 }
    }

    Item {
        id: area
        anchors { left: left.right; right: right.left; top: parent.top; bottom: parent.bottom; leftMargin: 6; rightMargin: 6 }

        // Pixel art: 30 bloques de 8 px (artboard TopbarPixel).
        PixelBlocks {
            anchors.verticalCenter: parent.verticalCenter
            width: parent.width
            height: 8
            count: 30
            ratio: root.ratio
            on: root.seekable ? root.palette_.accent : root.palette_.dim
            off: root.palette_.surface
        }
        Rectangle {
            id: track
            visible: !Style.pixel
            anchors.verticalCenter: parent.verticalCenter
            width: parent.width
            height: 6
            radius: Style.r(3)
            color: root.palette_.surface

            Rectangle {
                width: track.width * root.ratio
                height: parent.height
                radius: Style.r(3)
                color: root.seekable ? root.palette_.accent : root.palette_.dim
            }
            Rectangle {
                visible: root.seekable
                x: Math.max(0, Math.min(track.width - width, track.width * root.ratio - width / 2))
                anchors.verticalCenter: parent.verticalCenter
                width: 12
                height: 12
                radius: Style.r(6)
                color: root.palette_.text
            }
        }

        MouseArea {
            anchors.fill: parent
            enabled: root.seekable && root.length > 0
            cursorShape: Qt.PointingHandCursor
            function at(x) { return Math.max(0, Math.min(1, x / Math.max(1, track.width))) * root.length; }
            onPressed: mouse => { root.dragging = true; root.pending = at(mouse.x); }
            onPositionChanged: mouse => { if (pressed) root.pending = at(mouse.x); }
            onReleased: mouse => {
                root.pending = at(mouse.x);
                root.dragging = false;
                root.seekRequested(root.pending);
            }
            onCanceled: root.dragging = false
        }
    }
}
