// El título de un grupo de ajustes.
import QtQuick
import "../../"

Text {
    required property var palette_
    width: parent ? parent.width : 0
    topPadding: 14
    bottomPadding: 4
    color: palette_.accent
    // Los títulos están en los catálogos en minúscula (los mismos que usa la búsqueda): acá van en
    // mayúsculas.
    font { family: Fonts.family; pixelSize: 12; bold: true; letterSpacing: 1; capitalization: Font.AllUppercase }
}
