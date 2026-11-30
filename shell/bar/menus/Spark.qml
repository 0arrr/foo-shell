// Una línea con la evolución de un valor (la más vieja a la izquierda), con área debajo.
// Solo dibuja los números que le dan: `values` y el rango (`low` a `high`).
import QtQuick

Canvas {
    id: root

    property var values: []
    property real low: 0
    property real high: 100
    property color lineColor: "white"
    property color alertColor: "red"
    // Desde qué valor la última marca se pinta de alerta (nada: sin alerta).
    property real warnAt: Infinity

    implicitHeight: 28
    onValuesChanged: requestPaint()
    onLineColorChanged: requestPaint()
    onWidthChanged: requestPaint()

    onPaint: {
        const ctx = getContext("2d");
        ctx.reset();
        const list = values;
        if (list.length < 2) return;
        const step = width / (list.length - 1);
        const span = Math.max(1e-6, high - low);
        const y = v => height - 2 - (Math.min(high, Math.max(low, v)) - low) / span * (height - 4);
        // El área.
        ctx.beginPath();
        ctx.moveTo(0, height);
        for (let i = 0; i < list.length; i++) ctx.lineTo(i * step, y(list[i]));
        ctx.lineTo(width, height);
        ctx.closePath();
        ctx.globalAlpha = 0.18;
        ctx.fillStyle = lineColor;
        ctx.fill();
        // La línea.
        ctx.globalAlpha = 1;
        ctx.beginPath();
        for (let i = 0; i < list.length; i++) {
            if (i === 0) ctx.moveTo(0, y(list[0]));
            else ctx.lineTo(i * step, y(list[i]));
        }
        ctx.lineWidth = 1.5;
        ctx.strokeStyle = lineColor;
        ctx.stroke();
        // El valor de ahora.
        const last = list[list.length - 1];
        ctx.beginPath();
        ctx.arc(width, y(last), 2.5, 0, 2 * Math.PI);
        ctx.fillStyle = last >= warnAt ? alertColor : lineColor;
        ctx.fill();
    }
}
