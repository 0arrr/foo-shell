// Una barra en bloques del pixel art (artboards TopbarPixel y SettingsPixel): `count` bloques separados
// por 2 px, prendidos hasta `ratio` (0 a 1). La usan los niveles, el uso del sistema, el progreso de la
// música, los deslizadores de Ajustes y el OSD, en lugar de su barra lisa, solo en pixel art.
import QtQuick

Item {
    id: root

    property real ratio: 0
    property int count: 20
    property real gap: 2
    property color on: "#9cd67d"    // i18n: no (color)
    property color off: "#36343b"   // i18n: no (color)
    readonly property int lit: Math.round(Math.max(0, Math.min(1, ratio)) * count)

    visible: Style.pixel
    Accessible.ignored: true

    Repeater {
        model: root.count
        Rectangle {
            required property int index
            x: Math.round(index * (root.width + root.gap) / root.count)
            width: Math.round((index + 1) * (root.width + root.gap) / root.count) - x - root.gap
            height: root.height
            color: index < root.lit ? root.on : root.off
        }
    }
}
