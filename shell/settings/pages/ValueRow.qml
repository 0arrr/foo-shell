// Una fila con el desplegable del diseño. Con `key`, la clave de la configuración; si no, `current` y
// `picked`. `text` es lo que se ve (por defecto, la etiqueta de la opción elegida).
import QtQuick
import "../m3"

RowItem {
    id: root
    required property var s
    property string key: ""
    property var fallback
    property var options: []
    property var current: key !== "" ? s.writer.read(key, fallback) : undefined
    property string text: {
        const o = options.find(o => o.value === current);
        return o ? o.label : String(current === undefined ? "" : current);
    }
    signal picked(var value)

    c: s.c
    ValueBox {
        c: root.s.c
        a: root.s.a
        text: root.text
        options: root.options
        current: root.current
        onPicked: value => {
            if (root.key !== "") root.s.writer.set(root.key, value);
            root.picked(value);
        }
    }
}
