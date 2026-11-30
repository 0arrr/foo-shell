// Una fila de un menú: ícono, nombre y un texto de estado a la derecha.
import QtQuick
import "../../"

Rectangle {
    id: root

    required property var palette_
    property string glyph: ""
    property string label: ""
    property string status: ""
    property bool highlighted: false   // la conexión actual
    property bool busy: false
    // Acción secundaria que aparece al pasar el mouse (por ejemplo olvidar un dispositivo).
    property string actionGlyph: ""
    property string actionHint: ""
    signal clicked()
    signal actionClicked()

    width: parent ? parent.width : 0
    height: 32
    radius: 8
    color: area.containsMouse ? palette_.surface : "transparent"
    opacity: busy ? 0.6 : 1

    Text {
        id: icon
        anchors { left: parent.left; leftMargin: 8; verticalCenter: parent.verticalCenter }
        text: root.glyph
        color: root.highlighted ? root.palette_.accent : root.palette_.dim
        font { family: "Symbols Nerd Font"; pixelSize: 15 }
    }

    Text {
        anchors {
            left: icon.right; leftMargin: 8
            right: state.left; rightMargin: 8
            verticalCenter: parent.verticalCenter
        }
        text: root.label
        elide: Text.ElideRight
        color: root.highlighted ? root.palette_.accent : root.palette_.text
        font { family: Fonts.family; pixelSize: 13; bold: root.highlighted }
    }

    // Acción secundaria: solo se ve con el mouse encima.
    Text {
        id: action
        // Por encima del área de clic de la fila, que si no se queda con los clics. Siempre está
        // activa y solo se hace transparente sin el mouse encima: si apareciera y desapareciera,
        // un clic que llega antes de que se note el mouse caería en la fila.
        z: 2
        visible: root.actionGlyph !== ""
        opacity: area.containsMouse || actionArea.containsMouse ? 1 : 0
        anchors { right: parent.right; rightMargin: 8; verticalCenter: parent.verticalCenter }
        text: root.actionGlyph
        color: actionArea.containsMouse ? root.palette_.danger : root.palette_.dim
        font { family: "Symbols Nerd Font"; pixelSize: 14 }

        MouseArea {
            id: actionArea
            anchors { fill: parent; margins: -6 }
            hoverEnabled: true
            cursorShape: Qt.PointingHandCursor
            onClicked: root.actionClicked()
        }
    }

    Text {
        id: state
        anchors {
            right: action.visible ? action.left : parent.right
            rightMargin: action.visible ? 6 : 8
            verticalCenter: parent.verticalCenter
        }
        text: root.status
        color: root.palette_.dim
        font { family: Fonts.family; pixelSize: 11 }
    }

    MouseArea {
        id: area
        anchors.fill: parent
        hoverEnabled: true
        enabled: !root.busy
        cursorShape: Qt.PointingHandCursor
        onClicked: root.clicked()
    }
}
