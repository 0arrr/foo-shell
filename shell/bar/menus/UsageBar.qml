// Una barra de uso con título y valor: lo que ocupa algo (CPU, memoria, swap, un núcleo).
// Se pone en el color de peligro desde `warnAt` por ciento.
import QtQuick
import "../../"

Item {
    id: root

    required property var palette_
    property string label: ""
    property string valueText: percent + "%"
    property int percent: 0
    property int warnAt: 90
    property int barHeight: 8

    readonly property bool warning: percent >= warnAt

    width: parent ? parent.width : 0
    height: header.height + barHeight + 4

    Row {
        id: header
        width: parent.width
        height: 16
        Text {
            width: parent.width - value.implicitWidth
            text: root.label
            elide: Text.ElideRight
            color: root.palette_.dim
            font { family: Fonts.family; pixelSize: 11 }
        }
        Text {
            id: value
            text: root.valueText
            color: root.warning ? root.palette_.danger : root.palette_.text
            font { family: Fonts.family; pixelSize: 11; bold: true }
        }
    }
    // Pixel art: 25 bloques (artboard TopbarPixel).
    PixelBlocks {
        y: header.height + 4
        width: parent.width
        height: root.barHeight
        count: 25
        ratio: Math.max(0, Math.min(100, root.percent)) / 100
        on: root.warning ? root.palette_.danger : root.palette_.accent
        off: root.palette_.surface
    }
    Rectangle {
        visible: !Style.pixel
        y: header.height + 4
        width: parent.width
        height: root.barHeight
        radius: Style.r(height / 2)
        color: root.palette_.surface
        Rectangle {
            width: parent.width * Math.max(0, Math.min(100, root.percent)) / 100
            height: parent.height
            radius: parent.radius
            color: root.warning ? root.palette_.danger : root.palette_.accent
            Behavior on width { NumberAnimation { duration: 250 } }
        }
    }
}
