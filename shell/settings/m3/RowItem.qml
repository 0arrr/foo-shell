// Una fila de ajustes del diseño: alto mínimo 64, relleno 8·20, separación 16; el nombre en 15 y la
// descripción en 13 (onSurfaceVariant). El control va a la derecha (`control`).
import QtQuick

Item {
    id: root
    property var c: ({})
    property string label: ""
    property string desc: ""
    default property alias control: holder.data

    width: parent ? parent.width : 0
    implicitHeight: Math.max(64, texts.implicitHeight + 16, holder.childrenRect.height + 16)

    Column {
        id: texts
        anchors.left: parent.left
        anchors.leftMargin: 20
        anchors.right: holder.left
        anchors.rightMargin: 16
        anchors.verticalCenter: parent.verticalCenter
        spacing: 2
        Label { text: root.label; size: 15; color: root.c.onSurface; width: parent.width }
        Label { visible: root.desc !== ""; text: root.desc; size: 13; color: root.c.variant; width: parent.width }
    }
    Item {
        id: holder
        anchors.right: parent.right
        anchors.rightMargin: 20
        anchors.verticalCenter: parent.verticalCenter
        width: childrenRect.width
        height: childrenRect.height
    }
}
