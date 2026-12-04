// La sombra dura del pixel art (`theme.style`, Style.qml): la forma del panel corrida 4 px abajo y a la
// derecha, sin desenfoque, del color más oscuro del tema. Va adentro del panel; con `z: -1` se dibuja
// debajo de él. En los otros estilos no dibuja nada.
//
// Con esquinas escalonadas (`step` > 0) el panel no puede pintar su fondo, que sería un rectángulo: en
// pixel art el panel va con `color: "transparent"` y su color pasa a `fill`, que se dibuja acá con la
// forma escalonada encima de la sombra.
import QtQuick
import QtQuick.Shapes

Item {
    id: root

    property var c: ({})
    // El fondo del panel (solo con escalones). Transparente: solo la sombra.
    property color fill: "transparent"
    // Cuánto se corre: 4 en los paneles, 2 en botones y cápsulas (`Style.smallShadow`).
    property int offset: Style.hardShadow
    // El escalón de las esquinas y cuáles lo llevan (como StyleEdge).
    property int step: Style.grid
    property bool stepTop: true
    property bool stepBottom: true

    readonly property color dark: c.surfaceContainerLowest || "#0f0d13"   // i18n: no (color)

    anchors.fill: parent
    z: -1
    visible: Style.pixel
    Accessible.ignored: true

    // Sin escalones: dos rectángulos.
    Rectangle {
        visible: root.step === 0
        x: root.offset; y: root.offset
        width: root.width; height: root.height
        color: root.dark
    }
    Rectangle {
        visible: root.step === 0
        anchors.fill: parent
        color: root.fill
    }
    // Con escalones: la sombra y, encima, el fondo.
    Shape {
        visible: root.step > 0
        anchors.fill: parent
        antialiasing: false
        ShapePath {
            strokeWidth: -1
            fillColor: root.dark
            PathPolyline { path: Style.stepped(root.offset, root.offset, root.width, root.height, root.step, root.stepTop, root.stepBottom) }
        }
        ShapePath {
            strokeWidth: -1
            fillColor: root.fill
            PathPolyline { path: Style.stepped(0, 0, root.width, root.height, root.step, root.stepTop, root.stepBottom) }
        }
    }
}
