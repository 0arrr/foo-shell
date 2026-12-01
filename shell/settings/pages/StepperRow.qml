// Una fila con el deslizador del diseño: de `min` a `max` de a `step`. Con `key`, la clave de la
// configuración; si no, `value` y `changed_`. `format(v)` arma el texto de la derecha. `inverted`
// llena el riel desde el máximo (la temperatura de la luz nocturna).
import QtQuick
import "../m3"

RowItem {
    id: root
    required property var s
    property string key: ""
    property real fallback: min
    property real min: 0
    property real max: 100
    property real step: 1
    property bool inverted: false
    property real value: key !== "" ? Number(s.writer.read(key, fallback)) : 0
    property var format: v => String(v)
    signal changed_(real value)

    function put(v) {
        const clamped = Math.max(min, Math.min(max, Math.round(v / step) * step));
        if (clamped === value) return;
        if (key !== "") s.writer.set(key, clamped);
        changed_(clamped);
    }

    c: s.c
    Stepper {
        c: root.s.c
        a: root.s.a
        name: root.label
        readonly property real f: (root.value - root.min) / (root.max - root.min)
        fraction: root.inverted ? 1 - f : f
        valueLabel: root.format(root.value)
        onMinus: root.put(root.value - (root.inverted ? -root.step : root.step))
        onPlus: root.put(root.value + (root.inverted ? -root.step : root.step))
        onDragged: frac => root.put(root.min + (root.inverted ? 1 - frac : frac) * (root.max - root.min))
    }
}
