// Lo común de los controles de la ventana de ajustes del diseño: el mouse (cursor de mano, `hovered`),
// el teclado (Tab llega, Espacio o Enter lo activan) y el anillo de foco del diseño (2 px del color
// secundario, 2 px afuera). El que lo usa pone el dibujo adentro y escucha `clicked`.
import QtQuick

Item {
    id: root

    property var c: ({})              // los colores (SettingsContent.c)
    property real radius: 0           // el del anillo de foco
    property bool enabled_: true
    readonly property bool hovered: area.containsMouse && enabled_
    readonly property bool pressed: area.pressed
    // Que el foco se vea solo cuando se llegó con el teclado (como :focus-visible).
    readonly property bool focusVisible: activeFocus && !area.containsPress
    property string accessibleName: ""
    Accessible.name: accessibleName

    signal clicked()

    activeFocusOnTab: enabled_
    Accessible.role: Accessible.Button
    Accessible.onPressAction: if (enabled_) clicked()
    Keys.onSpacePressed: if (enabled_) clicked()
    Keys.onReturnPressed: if (enabled_) clicked()
    Keys.onEnterPressed: if (enabled_) clicked()

    MouseArea {
        id: area
        anchors.fill: parent
        hoverEnabled: true
        cursorShape: root.enabled_ ? Qt.PointingHandCursor : Qt.ArrowCursor
        onClicked: if (root.enabled_) root.clicked()
    }

    Rectangle {
        anchors.fill: parent
        anchors.margins: -4
        radius: root.radius + 4
        color: "transparent"
        border.width: 2
        border.color: root.c.secondary || "#ccc2dc"   // i18n: no (color)
        visible: root.focusVisible
        z: 10
    }
}
