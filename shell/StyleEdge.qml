// El borde del panel de afuera según `theme.style` (Style.qml). Va adentro del panel (un Rectangle) y lo
// cubre: en vidrio, 1 px claro y un reflejo en la parte de arriba (como el artboard «Liquid Glass»); en
// pixel art, 2 px duros del color `outline` con las esquinas escalonadas (artboards `*Pixel`); en
// Material, nada.
//
//     Rectangle { id: card; radius: Style.r(28); color: Style.pixel ? "transparent" : X; …
//                 StyleEdge { c: palette_ }  StyleShadow { c: palette_; fill: X } }
import QtQuick
import QtQuick.Shapes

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
    // Pixel art: el escalón de las esquinas (0: rectas, como las cápsulas) y cuáles lo llevan.
    property int step: Style.grid
    property bool stepTop: true
    property bool stepBottom: true

    readonly property color line: Style.glass ? Style.glassEdge : (root.c.outline || "#938f99")   // i18n: no (color)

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
    // El borde del vidrio, o el del pixel art sin escalones.
    Rectangle {
        visible: Style.glass || root.step === 0
        anchors.fill: parent
        topLeftRadius: root.tl; topRightRadius: root.tr; bottomLeftRadius: root.bl; bottomRightRadius: root.br
        color: "transparent"
        border.width: Style.edgeWidth
        border.color: root.line
    }
    // El del pixel art con escalones: el contorno de afuera menos el de adentro.
    Shape {
        visible: Style.pixel && root.step > 0
        anchors.fill: parent
        antialiasing: false
        ShapePath {
            strokeWidth: -1
            fillColor: root.line
            fillRule: ShapePath.OddEvenFill
            PathMultiline {
                paths: {
                    const e = Style.edgeWidth, w = root.width, h = root.height, s = root.step;
                    return [Style.stepped(0, 0, w, h, s, root.stepTop, root.stepBottom),
                            Style.stepped(e, e, w - 2 * e, h - 2 * e, s, root.stepTop, root.stepBottom)];
                }
            }
        }
    }
}
