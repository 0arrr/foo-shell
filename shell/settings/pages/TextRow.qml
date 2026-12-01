// Una fila con un dato a la derecha (14, onSurfaceVariant): Acerca de, el greeter instalado.
import QtQuick
import "../m3"

RowItem {
    id: root
    required property var s
    property string value: ""
    c: s.c
    Label { text: root.value; size: 14; color: root.s.c.variant }
}
