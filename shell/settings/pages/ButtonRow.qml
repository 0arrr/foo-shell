// Una fila con un botón del diseño (40 de alto). Por defecto secondaryContainer; `filled` lo pone en
// primary y `neutral` en surfaceContainerHighest.
import QtQuick
import "../m3"

RowItem {
    id: root
    required property var s
    property string button: ""
    property bool filled: false
    property bool neutral: false
    property bool buttonEnabled: true
    signal pressed()
    c: s.c
    Button {
        c: root.s.c
        a: root.s.a
        text: root.button
        enabled_: root.buttonEnabled
        bg: root.filled ? root.s.a.p : (root.neutral ? root.s.c.high : root.s.a.sc)
        fg: root.filled ? root.s.a.op : (root.neutral ? root.s.c.onSurface : root.s.a.osc)
        onClicked: root.pressed()
    }
}
