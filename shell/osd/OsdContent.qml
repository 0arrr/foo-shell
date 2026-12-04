// El cartel del OSD, copiado del artboard «NotifyOSD» (ADR 0017): una cápsula de 56 de alto (al
// menos 300 de ancho, radio 28, surfaceContainerHigh, sombra 0 8 24 al 35 %, relleno 0 20 y 14 entre
// las partes) con el ícono (22, trazo 2), la barra (180 × 8 sobre secondaryContainer: primario para
// el volumen y el micrófono, onTertiaryContainer para el brillo) y el texto (14/500). El teclado y
// Bloq Mayús no llevan barra. Entra subiendo 12 px y creciendo desde 0,96 (260 ms,
// cubic-bezier(0.2, 0, 0, 1)) y se va de golpe, como en el diseño.
//
// Solo QtQuick (se prueba offscreen): qué muestra lo decide OsdState.
import QtQuick
import QtQuick.Effects
import "../"

Item {
    id: root
    // El panel de afuera: la ventana le pide a niri el desenfoque de lo de atrás (vidrio).
    readonly property Item blurPanel: card
    // Solo mientras se ve y después de entrar (la región no sigue la animación).
    readonly property bool blurReady: root.osd.shown && card.rise >= 1

    required property var osd        // OsdState (o uno de mentira en la hoja)
    required property var palette_
    readonly property var c: palette_

    readonly property string kind: osd.kind
    readonly property bool hasBar: kind === "volume" || kind === "brightness" || kind === "mic"
    readonly property string icon: {
        if (kind === "brightness") return "brightness";
        if (kind === "layout") return "keyboard";
        if (kind === "caps") return "caps-lock";
        if (kind === "mic") return osd.muted ? "mic-off" : "mic";
        return osd.muted ? "volume-off" : "volume-high";
    }
    readonly property string text: {
        if (kind === "layout") return Tr.t("osd-keyboard", { layout: osd.layout });
        if (kind === "caps") return osd.on ? Tr.t("osd-caps-on") : Tr.t("osd-caps-off");
        if (osd.muted) return Tr.t("osd-muted");
        return osd.value + "%";
    }

    readonly property alias card: card

    // `.osd`: solo al aparecer (si ya estaba a la vista, cambia el contenido sin volver a entrar).
    Connections {
        target: root.osd
        function onShownChanged() {
            if (root.osd.shown && Motion.enabled) enter.restart();
        }
    }
    NumberAnimation {
        id: enter
        target: card
        property: "rise"
        from: 0
        to: 1
        duration: Motion.ms(260)
        easing.type: Easing.BezierSpline
        easing.bezierCurve: Motion.emphasized
    }

    Rectangle {
        id: card
        // El borde y la sombra del estilo (`theme.style`, Style.qml).
        StyleEdge { c: root.palette_ }
        StyleShadow { c: root.palette_; fill: root.c.surfaceContainerHigh }
        property real rise: 1
        LayoutMirroring.enabled: Tr.rtl
        LayoutMirroring.childrenInherit: true
        visible: root.osd.shown
        anchors.horizontalCenter: parent.horizontalCenter
        anchors.verticalCenter: parent.verticalCenter
        width: Math.max(300, row.implicitWidth + 40)
        height: 56
        radius: Style.r(28)
        color: Style.pixel ? "transparent" : (root.c.surfaceContainerHigh)
        opacity: rise
        transform: [
            Translate { y: (1 - card.rise) * 12 },
            Scale {
                origin.x: card.width / 2
                origin.y: card.height / 2
                xScale: 0.96 + 0.04 * card.rise
                yScale: 0.96 + 0.04 * card.rise
            }
        ]
        Accessible.role: Accessible.AlertMessage
        Accessible.name: root.text

        RectangularShadow {
            visible: !Style.pixel   // en pixel art, la sombra dura (StyleShadow)
            z: -1
            anchors.fill: parent
            radius: parent.radius
            offset.y: 8
            blur: 24
            color: Qt.rgba(0, 0, 0, 0.35)
        }

        Row {
            id: row
            // `justify-content` normal: con el ancho mínimo, el contenido queda a la izquierda.
            anchors { left: parent.left; leftMargin: 20; verticalCenter: parent.verticalCenter }
            spacing: 14
            Icon {
                anchors.verticalCenter: parent.verticalCenter
                name: root.icon
                size: 22
                strokeWidth: 2
                color: root.c.onSurface
            }
            Rectangle {
                visible: root.hasBar
                anchors.verticalCenter: parent.verticalCenter
                width: 180
                height: Style.pixel ? 12 : 8
                radius: Style.r(4)
                color: Style.pixel ? "transparent" : root.c.secondaryContainer
                clip: true
                // Pixel art: 20 bloques.
                PixelBlocks {
                    anchors.fill: parent
                    ratio: Math.max(0, Math.min(root.osd.value, 100)) / 100
                    on: root.kind === "brightness" ? root.c.onTertiaryContainer : root.c.primary
                    off: root.c.secondaryContainer
                }
                Rectangle {
                    visible: !Style.pixel
                    width: parent.width * Math.max(0, Math.min(root.osd.value, 100)) / 100
                    height: 8
                    radius: Style.r(4)
                    color: root.kind === "brightness" ? root.c.onTertiaryContainer : root.c.primary
                }
            }
            Text {
                anchors.verticalCenter: parent.verticalCenter
                text: root.text
                color: root.c.onSurface
                font { family: Fonts.family; pixelSize: 14; weight: Fonts.weight(Font.Medium); styleName: Fonts.style(Font.Medium)}
            }
        }
    }
}
