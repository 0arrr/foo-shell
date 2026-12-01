// Una fila con botones segmentados (`options`: [{ value, label }]). Con `key`, la clave de la
// configuración; si no, `current` y `picked`.
import QtQuick
import "../m3"

RowItem {
    id: root
    required property var s
    property string key: ""
    property var fallback
    property var options: []
    property var current: key !== "" ? s.writer.read(key, fallback) : undefined
    signal picked(var value)

    c: s.c
    Segmented {
        c: root.s.c
        a: root.s.a
        options: root.options
        current: root.current
        Accessible.name: root.label
        onPicked: value => {
            if (root.key !== "") root.s.writer.set(root.key, value);
            root.picked(value);
        }
    }
}
