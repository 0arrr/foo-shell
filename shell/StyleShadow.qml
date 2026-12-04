// La sombra dura del pixel art (`theme.style`, Style.qml): una copia del panel corrida 4 px abajo y a la
// derecha, sin desenfoque, del color más oscuro del tema. Va adentro del panel; con `z: -1` se dibuja
// debajo de él. En los otros estilos no dibuja nada.
import QtQuick

Rectangle {
    property var c: ({})
    anchors.fill: parent
    anchors.leftMargin: Style.hardShadow
    anchors.topMargin: Style.hardShadow
    anchors.rightMargin: -Style.hardShadow
    anchors.bottomMargin: -Style.hardShadow
    z: -1
    visible: Style.pixel
    radius: 0
    color: c.surfaceContainerLowest || "#0f0d13"   // i18n: no (color)
    Accessible.ignored: true
}
