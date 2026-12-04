// Un grupo de la vista previa de la barra: una cápsula de 26 (o sin fondo en el notch, en la sólida y
// en los botones redondos) con las piezas de sus módulos, separadas 6.
import QtQuick
import "../../"

Rectangle {
    id: root
    required property var parts
    property bool inNotch: false
    property bool bare: false
    property var c: ({})
    height: 26
    radius: Style.r(13)
    color: bare || inNotch ? "transparent" : c.pill
    width: row.implicitWidth + 16
    Row {
        id: row
        anchors.centerIn: parent
        height: parent.height
        spacing: 6
        Repeater {
            model: root.parts
            PreviewPart { required property var modelData; part: modelData; inNotch: root.inNotch }
        }
    }
}
