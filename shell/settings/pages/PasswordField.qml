// El campo de contraseña de una red Wi-Fi (no está en el diseño: aparece debajo de la red al tocar
// «Conectar» si hace falta). Campo delineado de Material 3 (56 de alto, radio 4) y el botón Conectar.
import QtQuick
import "../m3"
import "../../"

Item {
    id: root
    required property var s
    signal submitted(string password)
    width: parent ? parent.width : 0
    height: visible ? 72 : 0
    onVisibleChanged: if (visible) input.forceActiveFocus()

    Rectangle {
        id: field
        anchors.left: parent.left
        anchors.leftMargin: 76
        anchors.right: connect.left
        anchors.rightMargin: 16
        anchors.verticalCenter: parent.verticalCenter
        height: 56
        radius: Style.r(4)
        color: "transparent"
        border.width: input.activeFocus ? 2 : 1
        border.color: input.activeFocus ? root.s.a.p : root.s.c.outline
        TextInput {
            id: input
            anchors.fill: parent
            anchors.leftMargin: 16
            anchors.rightMargin: 16
            verticalAlignment: TextInput.AlignVCenter
            echoMode: TextInput.Password
            color: root.s.c.onSurface
            selectionColor: root.s.a.p
            selectedTextColor: root.s.a.op
            font.family: Fonts.family
            font.pixelSize: 16
            Accessible.name: Tr.t("settings-network-password")
            onAccepted: if (text !== "") { root.submitted(text); text = ""; }
        }
        Label {
            anchors.left: parent.left
            anchors.leftMargin: 16
            anchors.verticalCenter: parent.verticalCenter
            visible: input.text === ""
            text: Tr.t("settings-network-password")
            size: 16
            color: root.s.c.variant
        }
    }
    Button {
        id: connect
        anchors.right: parent.right
        anchors.rightMargin: 20
        anchors.verticalCenter: parent.verticalCenter
        c: root.s.c; a: root.s.a
        small: true
        text: Tr.t("settings-network-connect")
        bg: root.s.a.p; fg: root.s.a.op
        enabled_: input.text !== ""
        onClicked: { root.submitted(input.text); input.text = ""; }
    }
}
