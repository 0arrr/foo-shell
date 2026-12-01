// Un ícono de trazo (IconPaths.js): `name` elige el dibujo, `size` el lado en píxeles y `color` el
// del trazo. El dibujo está en una grilla de 24×24 y se escala; el trazo escala con él, como en un
// SVG (2 px a 24, 1,5 px a 18). Reemplaza a los glifos de Symbols Nerd Font
// (docs/adr/0007-material-3-base.md).
import QtQuick
import QtQuick.Shapes
import "IconPaths.js" as Paths

Item {
    id: root

    property string name: ""
    property real size: 24
    property color color: "white"
    property real strokeWidth: 2
    // Relleno en vez de trazo (los botones de reproducir y pausar del diseño).
    property bool filled: false

    readonly property string path: Paths.get(name)

    implicitWidth: size
    implicitHeight: size
    width: implicitWidth
    height: implicitHeight
    Accessible.ignored: true

    onPathChanged: if (name !== "" && path === "") console.warn("Icon: no existe el ícono", name)

    Shape {
        width: 24
        height: 24
        scale: root.size / 24
        transformOrigin: Item.TopLeft
        preferredRendererType: Shape.CurveRenderer
        visible: root.path !== ""

        ShapePath {
            strokeColor: root.filled ? "transparent" : root.color
            strokeWidth: root.filled ? 0 : root.strokeWidth
            fillColor: root.filled ? root.color : "transparent"
            capStyle: ShapePath.RoundCap
            joinStyle: ShapePath.RoundJoin
            PathSvg { path: root.path }
        }
    }
}
