// Para las hojas de prueba (`*-sheet.qml`, qml6 offscreen): toma el estilo del argumento `--STYLE=`
// (`tools/*-sheet.sh` lo pasa desde `FOO_STYLE`) y, en vidrio o pixel art, dibuja un fondo de pantalla
// de mentira detrás de todo, para que se vea qué deja pasar el vidrio. En la sesión real el fondo es el
// de verdad y el desenfoque lo hace niri; acá ya viene desenfocado. Va como primer hijo de la hoja.
import QtQuick
import QtQuick.Shapes

Item {
    id: root
    anchors.fill: parent

    function arg(name) {
        const args = Qt.application.arguments;
        for (let i = 0; i < args.length; i++)
            if (args[i].indexOf("--" + name + "=") === 0) return args[i].slice(name.length + 3);
        return "";
    }
    readonly property string kind: arg("STYLE") || "material"
    Component.onCompleted: Style.kind = kind

    // Vidrio: manchas de color grandes y suaves (como el fondo del artboard «Liquid Glass»; en la sesión
    // real lo de atrás llega desenfocado por niri) y una franja blanca para probar el contraste en el
    // peor caso.
    Rectangle { anchors.fill: parent; visible: root.kind === "glass"; color: "#0e0b1a" }   // i18n: no (color)
    Repeater {
        model: root.kind === "glass" ? [
            { x: 0.16, y: 0.2, r: 0.42, c: "#7c4dff" }, { x: 0.84, y: 0.26, r: 0.36, c: "#00b8d4" },   // i18n: no (colores)
            { x: 0.64, y: 0.88, r: 0.42, c: "#ff4f8b" }, { x: 0.26, y: 0.84, r: 0.28, c: "#ffb300" }   // i18n: no (colores)
        ] : []   // i18n: no (colores)
        Shape {
            anchors.fill: parent
            ShapePath {
                strokeWidth: 0
                strokeColor: "transparent"
                fillGradient: RadialGradient {
                    centerX: modelData.x * root.width; centerY: modelData.y * root.height
                    focalX: centerX; focalY: centerY
                    centerRadius: modelData.r * Math.max(root.width, root.height)
                    GradientStop { position: 0; color: modelData.c }
                    GradientStop { position: 1; color: "transparent" }
                }
                PathRectangle { x: 0; y: 0; width: root.width; height: root.height }
            }
        }
    }
    Rectangle {
        visible: root.kind === "glass"
        y: 0.42 * parent.height; width: parent.width; height: 0.08 * parent.height
        color: "#ffffff"   // i18n: no (color)
        opacity: 0.85
    }

    // Pixel art: un cielo en bandas con cuadraditos de 4 px.
    Column {
        visible: root.kind === "pixel"
        anchors.fill: parent
        Repeater {
            model: ["#1a1030", "#24163f", "#2f1d4f", "#3b2660", "#4a2f6e", "#5a3a78"]   // i18n: no (colores)
            Rectangle { width: root.width; height: Math.ceil(root.height / 6 / 4) * 4; color: modelData }
        }
    }
    Repeater {
        model: root.kind === "pixel" ? 60 : 0
        Rectangle {
            x: Math.floor(((index * 7919) % 997) / 997 * root.width / 4) * 4
            y: Math.floor(((index * 104729) % 991) / 991 * root.height * 0.6 / 4) * 4
            width: index % 5 === 0 ? 8 : 4
            height: width
            color: index % 3 === 0 ? "#ffe08a" : "#cbb8ff"   // i18n: no (colores)
        }
    }
}
