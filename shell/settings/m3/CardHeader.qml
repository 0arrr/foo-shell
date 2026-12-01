// El encabezado de una tarjeta con relleno: título 16/500 a la izquierda y una nota 12 a la derecha.
import QtQuick

Item {
    property var c: ({})
    property string title: ""
    property string note: ""
    property alias trailing: trailingHolder.data
    width: parent ? parent.width : 0
    implicitHeight: Math.max(titleLabel.implicitHeight, trailingHolder.childrenRect.height)

    Label {
        id: titleLabel
        anchors.verticalCenter: parent.verticalCenter
        text: parent.title
        size: 16
        weight: Font.Medium
        color: parent.c.onSurface
    }
    Label {
        anchors.verticalCenter: parent.verticalCenter
        anchors.right: parent.right
        visible: parent.note !== ""
        text: parent.note
        size: 12
        color: parent.c.variant
    }
    Item {
        id: trailingHolder
        anchors.right: parent.right
        anchors.verticalCenter: parent.verticalCenter
        width: childrenRect.width
        height: childrenRect.height
    }
}
