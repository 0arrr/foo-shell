// Un ícono de trazo dado por su trazado SVG (grilla de 24×24), como los `<svg><path d=…>` del diseño.
import QtQuick
import QtQuick.Shapes

Item {
    id: root
    property string path: ""
    property real size: 20
    property color color: "white"
    property real strokeWidth: 2

    implicitWidth: size
    implicitHeight: size
    Accessible.ignored: true

    Shape {
        width: 24
        height: 24
        scale: root.size / 24
        transformOrigin: Item.TopLeft
        preferredRendererType: Shape.CurveRenderer
        ShapePath {
            strokeColor: root.color
            strokeWidth: root.strokeWidth
            fillColor: "transparent"
            capStyle: ShapePath.RoundCap
            joinStyle: ShapePath.RoundJoin
            PathSvg { path: root.path }
        }
    }
}
