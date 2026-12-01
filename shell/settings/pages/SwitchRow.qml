// Una fila con interruptor. Con `key` lee y cambia esa clave de la configuración; si no, usa `checked`
// y avisa con `toggled`.
import QtQuick
import "../m3"

RowItem {
    id: root
    required property var s
    property string key: ""
    property bool fallback: false
    property bool checked: key !== "" ? s.writer.read(key, fallback) === true : false
    signal toggled(bool value)

    c: s.c
    Switch {
        c: root.s.c
        a: root.s.a
        checked: root.checked
        accessibleName: root.label
        onClicked: {
            if (root.key !== "") root.s.writer.set(root.key, !root.checked);
            root.toggled(!root.checked);
        }
    }
}
