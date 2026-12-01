// Una tarjeta con lista del diseño: título y renglones (ListItem), relleno 8 arriba y 12 abajo.
import QtQuick
import "../m3"

Card {
    required property var s
    c: s.c
    bottomPad: 12
}
