// Elegir una opción entre pocas: botones en fila. Con muchas opciones (más de cuatro) van debajo del
// texto y saltan de línea si no entran.
import QtQuick
import "../../"

SettingRow {
    id: root

    required property var writer
    required property string key
    // [{ value: "fill", label: "Franja" }, ...]
    property var options: []
    property var fallback: ""

    readonly property var current: writer.read(key, fallback)
    stacked: options.length > 4

    Component {
        id: chip
        Rectangle {
            required property var modelData
            readonly property bool selected: root.current === modelData.value
            width: label.implicitWidth + 22
            height: 28
            radius: 14
            color: selected ? root.palette_.accent : (area.containsMouse ? root.palette_.surface : "transparent")
            border.width: selected ? 0 : 1
            border.color: root.palette_.surface
            Text {
                id: label
                anchors.centerIn: parent
                text: parent.modelData.label
                color: parent.selected ? root.palette_.base : root.palette_.text
                font { family: Fonts.family; pixelSize: 12; bold: parent.selected }
            }
            MouseArea {
                id: area
                anchors.fill: parent
                hoverEnabled: true
                cursorShape: Qt.PointingHandCursor
                onClicked: root.writer.set(root.key, parent.modelData.value)
            }
        }
    }

    // Pocas opciones: una fila a la derecha.
    Row {
        visible: !root.stacked
        spacing: 4
        Repeater { model: root.stacked ? [] : root.options; delegate: chip }
    }
    // Muchas: debajo del texto, con todo el ancho y saltando de línea.
    Flow {
        visible: root.stacked
        // Sin usar no ocupa ancho: aunque esté oculto, cuenta para el tamaño del control.
        width: root.stacked ? root.width : 0
        spacing: 6
        Repeater { model: root.stacked ? root.options : []; delegate: chip }
    }
}
