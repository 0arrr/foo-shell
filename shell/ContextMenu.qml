// El menú contextual de Material 3 (el del clic derecho en el dock y en el launcher): surfaceContainer,
// radio 4, la sombra de nivel 2, 8 arriba y abajo, opciones de 48 con el texto en 14 y la capa de
// onSurface al 8 % al pasar el mouse. Sin Quickshell (se prueba offscreen). Quien lo pone lo ubica y
// lo cierra; un clic en una opción avisa con `picked(índice)`.
import QtQuick
import QtQuick.Effects

Item {
    id: menu

    // Los colores del tema (`Theme.colors`).
    required property var palette_
    // Las opciones: [{ label }].
    property var options: []
    // El mouse está encima (para que quien lo pone no lo cierre mientras se elige).
    readonly property bool hovered: hover.hovered

    signal picked(int index)

    width: 200
    height: column.implicitHeight + 16
    Accessible.role: Accessible.PopupMenu

    HoverHandler { id: hover }

    RectangularShadow {
        anchors.fill: card
        radius: card.radius
        offset.y: 2
        blur: 6
        color: Qt.rgba(0, 0, 0, 0.3)
    }
    Rectangle {
        id: card
        anchors.fill: parent
        radius: 4
        color: menu.palette_.surfaceContainer
    }

    Column {
        id: column
        y: 8
        width: parent.width
        Repeater {
            model: menu.options
            delegate: Rectangle {
                id: option
                required property var modelData
                required property int index
                width: column.width
                height: 48
                color: area.containsMouse ? Qt.rgba(menu.palette_.onSurface.r, menu.palette_.onSurface.g, menu.palette_.onSurface.b, 0.08)
                                          : "transparent"
                Accessible.role: Accessible.MenuItem
                Accessible.name: modelData.label
                Text {
                    x: 12
                    width: parent.width - 24
                    anchors.verticalCenter: parent.verticalCenter
                    text: option.modelData.label
                    elide: Text.ElideRight
                    color: menu.palette_.onSurface
                    font.family: Fonts.family
                    font.pixelSize: 14
                }
                MouseArea {
                    id: area
                    anchors.fill: parent
                    hoverEnabled: true
                    cursorShape: Qt.PointingHandCursor
                    onClicked: menu.picked(option.index)
                }
            }
        }
    }
}
