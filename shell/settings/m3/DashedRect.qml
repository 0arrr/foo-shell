// Un rectángulo redondeado con borde punteado (los grupos de módulos y «+ Agregar» del diseño).
import QtQuick
import QtQuick.Shapes

Shape {
    id: root
    property color strokeColor: "gray"
    property real radius: 16
    preferredRendererType: Shape.CurveRenderer
    ShapePath {
        strokeColor: root.strokeColor
        strokeWidth: 1
        strokeStyle: ShapePath.DashLine
        dashPattern: [3, 3]
        fillColor: "transparent"
        PathRectangle { x: 0.5; y: 0.5; width: root.width - 1; height: root.height - 1; radius: root.radius }
    }
}
