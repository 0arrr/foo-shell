// La curva cóncava de 10 px que une el notch con el borde de arriba (en la vista previa de la barra).
import QtQuick
import QtQuick.Shapes

Shape {
    id: root
    property color color: "black"
    property bool mirrored: false     // false: a la izquierda del notch; true: a la derecha
    width: 10
    height: 10
    preferredRendererType: Shape.CurveRenderer
    ShapePath {
        strokeWidth: -1
        fillColor: root.color
        startX: 0; startY: 0
        PathLine { x: 10; y: 0 }
        PathLine { x: root.mirrored ? 10 : 10; y: root.mirrored ? 0 : 10 }
        PathArc {
            x: root.mirrored ? 0 : 0
            y: root.mirrored ? 10 : 0
            radiusX: 10; radiusY: 10
            direction: PathArc.Counterclockwise
        }
        PathLine { x: 0; y: 0 }
    }
}
