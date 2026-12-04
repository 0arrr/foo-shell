// Una tarjeta de ajustes del diseño: radio 24, color surfaceContainer (en pixel art, escalonada). Con `title` y filas (`rows`):
// relleno 8 arriba y abajo, título 16/500 con relleno 12·20·6. Con `padded`: relleno 20 y separación
// `spacing` (las tarjetas de Disposición, Colores, Fondo y las de la barra).
import QtQuick
import "../../"

Rectangle {
    id: root
    property var c: ({})
    property string title: ""
    property bool padded: false
    property real spacing: 14
    property real bottomPad: 8
    default property alias content: column.data

    width: parent ? parent.width : 0
    radius: Style.r(24)
    color: Style.pixel ? "transparent" : c.card
    implicitHeight: column.implicitHeight + (padded ? 40 : 8 + bottomPad)

    // En pixel art, esquinas escalonadas, borde de 2 px y sombra dura (artboard SettingsPixel).
    StyleEdge { c: root.c; visible: Style.pixel }
    StyleShadow { c: ({ surfaceContainerLowest: root.c.notch }); fill: root.c.card || "transparent" }

    Column {
        id: column
        x: root.padded ? 20 : 0
        y: root.padded ? 20 : 8
        width: root.width - (root.padded ? 40 : 0)
        spacing: root.padded ? root.spacing : 0

        Label {
            visible: root.title !== "" && !root.padded
            text: root.title
            size: 16
            weight: Font.Medium
            color: root.c.onSurface
            leftPadding: 20
            topPadding: 12
            bottomPadding: 6
            width: parent.width
        }
    }
}
