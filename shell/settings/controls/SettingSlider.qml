// Un número entre un mínimo y un máximo, con una barra que se arrastra. Mientras se arrastra se va
// aplicando en vivo (hasta diez veces por segundo) y al soltar se manda el valor final.
import QtQuick
import "../../"

SettingRow {
    id: root

    required property var writer
    required property string key
    property real from: 0
    property real to: 100
    property real step: 1
    // La unidad que se ve al lado del número: el mensaje `settings-unit-<unitId>` (`percent`,
    // `pixels`, `seconds`, `milliseconds`, `minutes`). Vacío: el número solo.
    property string unitId: ""
    property real fallback: 0

    readonly property real current: Number(writer.read(key, fallback))
    property bool dragging: false
    property real chosen: 0
    // Lo último que se mandó mientras se arrastraba: así la barra (o lo que sea) se va moviendo en
    // vivo, sin mandar el mismo valor dos veces.
    property real sent: NaN
    // Solo aplica en vivo lo que se ve enseguida y no cuesta nada; los demás esperan a soltar.
    property bool live: true

    Timer {
        interval: 100
        repeat: true
        running: root.dragging && root.live
        onTriggered: {
            if (root.chosen !== root.sent) {
                root.sent = root.chosen;
                root.writer.set(root.key, root.chosen);
            }
        }
    }
    readonly property real shown: dragging ? chosen : current
    readonly property real ratio: to > from ? Math.max(0, Math.min(1, (shown - from) / (to - from))) : 0

    function at(x) {
        const r = Math.max(0, Math.min(1, x / Math.max(1, track.width)));
        const raw = from + r * (to - from);
        return Math.max(from, Math.min(to, Math.round(raw / step) * step));
    }

    Row {
        spacing: 12
        Item {
            width: 170
            height: 28
            PixelBlocks {
                anchors.verticalCenter: parent.verticalCenter
                width: parent.width
                height: 12
                ratio: root.ratio
                on: root.palette_.accent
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
                    color: root.palette_.accent
                }
                Rectangle {
                    x: Math.max(0, Math.min(track.width - width, track.width * root.ratio - width / 2))
                    anchors.verticalCenter: parent.verticalCenter
                    width: 14
                    height: 14
                    radius: Style.r(7)
                    color: root.palette_.text
                }
            }
            MouseArea {
                anchors.fill: parent
                cursorShape: Qt.PointingHandCursor
                onPressed: mouse => { root.dragging = true; root.sent = NaN; root.chosen = root.at(mouse.x); }
                onPositionChanged: mouse => { if (pressed) root.chosen = root.at(mouse.x); }
                onReleased: mouse => {
                    root.chosen = root.at(mouse.x);
                    root.dragging = false;
                    // Lo último, sí o sí (el valor en vivo puede haber quedado un paso atrás).
                    root.writer.set(root.key, root.chosen);
                }
                onCanceled: root.dragging = false
            }
        }
        Text {
            width: 64
            anchors.verticalCenter: parent.verticalCenter
            horizontalAlignment: Text.AlignRight
            text: {
                const value = Math.round(root.shown * 100) / 100;
                return root.unitId !== "" ? Tr.t("settings-unit-" + root.unitId, { value: value }) : String(value);
            }
            color: root.palette_.text
            font { family: Fonts.family; pixelSize: 12; bold: true }
        }
    }
}
