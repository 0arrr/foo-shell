// Un nivel que se ajusta arrastrando (volumen, brillo): ícono, barra y número.
//
// Mientras se arrastra muestra lo que la persona pidió y no lo que informa el sistema, que llega con
// unos instantes de retraso y haría saltar la barra. Cuando suelta, vuelve a seguir al sistema. Solo
// dibuja y avisa con señales; quien lo usa manda el pedido a `foo` (ver FooClient.act).
import QtQuick
import "../../"

Item {
    id: root

    required property var palette_
    property string glyph: ""
    // Apagado a la vista (por ejemplo, silenciado).
    property bool dimmed: false
    // El valor real, de `minValue` a `maxValue`.
    property int value: 0
    property int minValue: 0
    property int maxValue: 100
    property string valueText: value + "%"

    // Se está arrastrando: `value` es lo pedido hasta ahora.
    signal moved(int value)
    // Un clic en el ícono (por ejemplo, silenciar).
    signal glyphClicked()

    width: parent ? parent.width : 0
    height: 36

    property bool dragging: false
    property int pending: 0
    readonly property int shown: Math.max(minValue, Math.min(maxValue, dragging ? pending : value))
    readonly property real ratio: maxValue > minValue ? (shown - minValue) / (maxValue - minValue) : 0

    function fromX(x) {
        const r = Math.max(0, Math.min(1, x / Math.max(1, track.width)));
        return Math.round(minValue + r * (maxValue - minValue));
    }

    Icon {
        id: icon
        anchors { left: parent.left; verticalCenter: parent.verticalCenter }
        name: root.glyph
        color: root.dimmed ? root.palette_.dim : root.palette_.accent
        size: 20
        MouseArea {
            anchors { fill: parent; margins: -6 }
            cursorShape: Qt.PointingHandCursor
            onClicked: root.glyphClicked()
        }
    }

    Text {
        id: label
        anchors { right: parent.right; verticalCenter: parent.verticalCenter }
        width: 48
        horizontalAlignment: Text.AlignRight
        text: root.valueText
        color: root.dimmed ? root.palette_.dim : root.palette_.text
        font { family: Fonts.family; pixelSize: 13; bold: true }
    }

    Item {
        id: area
        anchors {
            left: icon.right; leftMargin: 12
            right: label.left; rightMargin: 12
            top: parent.top; bottom: parent.bottom
        }

        // Pixel art: 20 bloques de 16 px de alto, sin tirador (artboard TopbarPixel).
        PixelBlocks {
            anchors.verticalCenter: parent.verticalCenter
            width: parent.width
            height: 16
            ratio: root.ratio
            on: root.dimmed ? root.palette_.dim : root.palette_.accent
            off: root.palette_.surface
        }
        Rectangle {
            id: track
            visible: !Style.pixel
            anchors.verticalCenter: parent.verticalCenter
            width: parent.width
            height: 8
            radius: Style.r(4)
            color: root.palette_.surface

            Rectangle {
                width: track.width * root.ratio
                height: parent.height
                radius: Style.r(4)
                color: root.dimmed ? root.palette_.dim : root.palette_.accent
            }
            // El tirador.
            Rectangle {
                x: Math.max(0, Math.min(track.width - width, track.width * root.ratio - width / 2))
                anchors.verticalCenter: parent.verticalCenter
                width: 16
                height: 16
                radius: Style.r(8)
                color: root.palette_.text
                border.width: 2
                border.color: root.dimmed ? root.palette_.dim : root.palette_.accent
            }
        }

        MouseArea {
            anchors.fill: parent
            cursorShape: Qt.PointingHandCursor
            onPressed: mouse => {
                root.dragging = true;
                root.pending = root.fromX(mouse.x);
                root.moved(root.pending);
            }
            onPositionChanged: mouse => {
                if (!pressed) return;
                const next = root.fromX(mouse.x);
                if (next !== root.pending) {
                    root.pending = next;
                    root.moved(next);
                }
            }
            onReleased: root.dragging = false
            onCanceled: root.dragging = false
        }
    }
}
