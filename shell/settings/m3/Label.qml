// Texto con la letra de la UI (Roboto Flex) y los tamaños del diseño.
import QtQuick
import "../.."

Text {
    property int size: 14
    property int weight: Font.Normal
    font.family: Fonts.face(size)
    font.pixelSize: size
    font.weight: Fonts.weight(weight, size); font.styleName: Fonts.style(weight, size)
    font.features: Fonts.features(size)
    verticalAlignment: Text.AlignVCenter
    elide: Text.ElideRight
    Accessible.ignored: true
}
