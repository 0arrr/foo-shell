// Texto con la letra de la UI (Roboto Flex) y los tamaños del diseño.
import QtQuick
import "../.."

Text {
    property int size: 14
    property int weight: Font.Normal
    font.family: Fonts.family
    font.pixelSize: size
    font.weight: Fonts.weight(weight); font.styleName: Fonts.style(weight)
    verticalAlignment: Text.AlignVCenter
    elide: Text.ElideRight
    Accessible.ignored: true
}
