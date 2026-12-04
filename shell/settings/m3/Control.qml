// Lo común de los controles de la ventana de ajustes del diseño: el mouse (cursor de mano, `hovered`),
// el teclado (Tab llega, Espacio o Enter lo activan) y el anillo de foco del diseño (2 px del color
// secundario, 2 px afuera). El que lo usa pone el dibujo adentro y escucha `clicked`.
import QtQuick
import "../../"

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
    // Pixel art: al apretar se hunde 2 px (artboards `*Pixel`).
    transform: Translate { x: Style.press(root.pressed); y: Style.press(root.pressed) }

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
        radius: Style.pixel ? 0 : root.radius + 4
        color: "transparent"
        // El ancho y el color dependen de `theme.style` (Style.qml).
        border.width: Style.focusWidth
        border.color: Style.focusColor(root.c)
        visible: root.focusVisible
        z: 10
    }
}
