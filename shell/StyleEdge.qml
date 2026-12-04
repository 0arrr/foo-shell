// El borde del panel de afuera según `theme.style` (Style.qml). Va adentro del panel (un Rectangle) y lo
// cubre: en vidrio, 1 px claro y un reflejo en la parte de arriba (como el artboard «Liquid Glass»); en
// pixel art, 2 px duros del color `outline`; en Material, nada.
//
//     Rectangle { id: card; radius: Style.r(28); …; StyleEdge { c: palette_ } }
import QtQuick

Item {
    id: root

    // Los colores del tema (Theme.colors / palette_), para el borde del pixel art.
    property var c: ({})
    // El radio del panel (por defecto el del padre) y, si hace falta, el de cada esquina (el notch es
    // recto contra el borde de la pantalla).
    property real radius: parent && parent.radius !== undefined ? parent.radius : 0
    property real tl: radius
    property real tr: radius
    property real bl: radius
    property real br: radius

    anchors.fill: parent
    z: 50
    visible: Style.glass || Style.pixel
    Accessible.ignored: true

    // El reflejo del vidrio: un degradado blanco que se apaga hacia la mitad.
    Rectangle {
        visible: Style.glass
        anchors.fill: parent
        topLeftRadius: root.tl; topRightRadius: root.tr; bottomLeftRadius: root.bl; bottomRightRadius: root.br
        gradient: Gradient {
            GradientStop { position: 0; color: Style.glassSheen }
            GradientStop { position: 0.4; color: "transparent" }
        }
    }
    Rectangle {
        anchors.fill: parent
        topLeftRadius: root.tl; topRightRadius: root.tr; bottomLeftRadius: root.bl; bottomRightRadius: root.br
        color: "transparent"
        border.width: Style.edgeWidth
        border.color: Style.glass ? Style.glassEdge : (root.c.outline || "#938f99")   // i18n: no (color)
    }
}
