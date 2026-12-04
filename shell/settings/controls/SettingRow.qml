// Una fila de ajuste: el nombre y una ayuda a la izquierda, el control a la derecha.
import QtQuick
import "../../"

Item {
    id: root

    required property var palette_
    property string title: ""
    property string hint: ""
    // Apagado a la vista y sin responder (por ejemplo, un ajuste que no aplica con el estilo actual).
    property bool dimmed: false
    // El control va debajo del texto, con todo el ancho (para los que tienen muchas opciones y se
    // pisarían con el texto).
    property bool stacked: false
    default property alias control: slot.data
    // Se resalta un momento (cuando se llega desde la búsqueda de ajustes).
    property bool flash: false
    onFlashChanged: if (flash) flashTimer.restart()
    Timer { id: flashTimer; interval: 1600; onTriggered: root.flash = false }
    Rectangle {
        anchors { fill: parent; topMargin: 2; bottomMargin: 2; leftMargin: -8; rightMargin: -8 }
        radius: Style.r(10)
        color: root.palette_.accent
        opacity: root.flash ? 0.18 : 0
        Behavior on opacity { NumberAnimation { duration: 250 } }
    }

    width: parent ? parent.width : 0
    height: stacked ? texts.implicitHeight + slot.height + 26
                    : Math.max(48, texts.implicitHeight + 16, slot.childrenRect.height + 16)
    opacity: dimmed ? 0.45 : 1

    Column {
        id: texts
        anchors {
            left: parent.left
            right: root.stacked ? parent.right : slot.left
            rightMargin: root.stacked ? 0 : 16
            top: root.stacked ? parent.top : undefined
            topMargin: root.stacked ? 10 : 0
            verticalCenter: root.stacked ? undefined : parent.verticalCenter
        }
        spacing: 2
        Text {
            width: parent.width
            text: root.title
            elide: Text.ElideRight
            color: root.palette_.text
            font { family: Fonts.family; pixelSize: 13 }
        }
        Text {
            visible: root.hint !== ""
            width: parent.width
            text: root.hint
            wrapMode: Text.WordWrap
            color: root.palette_.dim
            font { family: Fonts.family; pixelSize: 11 }
        }
    }

    Item {
        id: slot
        anchors {
            right: root.stacked ? undefined : parent.right
            left: root.stacked ? parent.left : undefined
            top: root.stacked ? texts.bottom : undefined
            topMargin: root.stacked ? 8 : 0
            verticalCenter: root.stacked ? undefined : parent.verticalCenter
        }
        width: root.stacked ? parent.width : childrenRect.width
        height: childrenRect.height
        enabled: !root.dimmed
    }

    Rectangle {
        anchors { left: parent.left; right: parent.right; bottom: parent.bottom }
        height: 1
        color: root.palette_.surface
    }
}
