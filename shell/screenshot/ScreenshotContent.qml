// La barra de capturas del artboard «Dock, capturas y bloqueo» (DockShotLock.dc.html), sin Quickshell:
// qué capturar (Región · Ventana · Pantalla, botones segmentados), cuándo (Ya · 3 s · 5 s), qué hacer
// con la imagen (Copiar y guardar · Solo copiar), el disparador y cerrar; abajo, el aviso (`role=status`).
//
// La dibuja ScreenshotTool.qml dentro de su ventana y la hoja de pruebas (screenshot-sheet.qml) sola.
// Solo dibuja: la captura la hace `foo screenshot …` (ScreenshotTool.qml).
//
// Con el teclado: Tab recorre los botones (anillo de foco), Enter o Espacio aprieta, Esc cierra.
import QtQuick
import QtQuick.Effects
import "../"

FocusScope {
    id: root
    // El panel de afuera: la ventana le pide a niri el desenfoque de lo de atrás (vidrio).
    readonly property Item blurPanel: toolbar

    required property var palette_
    // `region`, `window` o `screen`.
    property string mode: "region"
    // 0, 3 o 5 segundos.
    property int delay: 0
    // `both` (copiar y guardar) o `copy` (solo copiar).
    property string output: "both"
    property bool barVisible: true
    property string toast: ""
    // Para la hoja de pruebas: forzar el mouse sobre un botón (`shoot`, `close`, `mode-region`…).
    property string forcedHover: ""

    signal shoot()
    signal close()

    readonly property var c: palette_
    readonly property Item bar: toolbar
    readonly property Item toastItem: toastBox

    implicitWidth: toolbar.width
    implicitHeight: 136

    Keys.onEscapePressed: root.close()

    readonly property var modes: [
        { id: "region", label: Tr.t("screenshot-mode-region"), icon: "screenshot-region" },
        { id: "window", label: Tr.t("screenshot-mode-window"), icon: "window" },
        { id: "screen", label: Tr.t("screenshot-mode-screen"), icon: "display" }
    ]
    readonly property var delays: [
        { id: 0, label: Tr.t("screenshot-delay-now") },
        { id: 3, label: Tr.t("screenshot-delay-seconds", { seconds: 3 }) },
        { id: 5, label: Tr.t("screenshot-delay-seconds", { seconds: 5 }) }
    ]
    readonly property var outputs: [
        { id: "both", label: Tr.t("screenshot-output-both") },
        { id: "copy", label: Tr.t("screenshot-output-copy") }
    ]

    // El brillo al pasar el mouse del diseño (`filter: brightness(1.15)`, 150 ms).
    function lit(color, on) {
        if (!on) return color;
        const k = Qt.lighter(color, 1);
        return Qt.rgba(Math.min(1, k.r * 1.15), Math.min(1, k.g * 1.15), Math.min(1, k.b * 1.15), k.a);
    }

    // La barra: arriba a 24 px, centrada; relleno 8, separación 10, radio 28, con sombra.
    // La sombra del diseño: 0 8px 24px rgba(0,0,0,.35).
    RectangularShadow {
        anchors.fill: toolbar
        // En pixel art, la sombra dura (StyleShadow).
        visible: toolbar.visible && !Style.pixel
        radius: toolbar.radius
        offset.y: 8
        blur: 24
        color: Qt.rgba(0, 0, 0, 0.35)
    }
    Rectangle {
        id: toolbar
        // El borde y la sombra del estilo (`theme.style`, Style.qml).
        StyleEdge { c: root.palette_ }
        StyleShadow { c: root.palette_; fill: root.c.surfaceContainerHigh }
        visible: root.barVisible
        anchors.top: parent.top
        anchors.topMargin: 24
        anchors.horizontalCenter: parent.horizontalCenter
        width: line.width + 16
        height: line.height + 16
        radius: Style.r(28)
        color: Style.pixel ? "transparent" : (root.c.surfaceContainerHigh)

        Row {
            id: line
            anchors.centerIn: parent
            spacing: 10

            // Qué capturar: botones segmentados de 40, con borde de 1 px que se superpone.
            Row {
                anchors.verticalCenter: parent.verticalCenter
                spacing: -1
                Accessible.role: Accessible.Grouping
                Accessible.name: Tr.t("screenshot-what")
                Repeater {
                    model: root.modes
                    Pill {
                        required property var modelData
                        required property int index
                        hoverId: "mode-" + modelData.id
                        h: 40
                        hpad: 16
                        fontSize: 13
                        first: index === 0
                        last: index === root.modes.length - 1
                        segmented: true
                        icon: modelData.icon
                        text: modelData.label
                        selected: root.mode === modelData.id
                        onPicked: root.mode = modelData.id
                    }
                }
            }
            Divider {}
            Repeater {
                model: root.delays
                Pill {
                    required property var modelData
                    hoverId: "delay-" + modelData.id
                    text: modelData.label
                    selected: root.delay === modelData.id
                    onPicked: root.delay = modelData.id
                }
            }
            Divider {}
            Repeater {
                model: root.outputs
                Pill {
                    required property var modelData
                    hoverId: "output-" + modelData.id
                    text: modelData.label
                    selected: root.output === modelData.id
                    onPicked: root.output = modelData.id
                }
            }

            // El disparador: 48, primario, la cámara en onPrimary.
            RoundButton {
                hoverId: "shoot"
                size: 48
                fill: root.c.primary
                iconName: "camera"
                iconSize: 22
                iconColor: root.c.onPrimary
                stroke: 2.2
                label: Tr.t("screenshot-shoot")
                onPicked: root.shoot()
            }
            RoundButton {
                hoverId: "close"
                size: 40
                fill: "transparent"
                iconName: "close"
                iconSize: 16
                iconColor: root.c.onSurfaceVariant
                stroke: 2.4
                label: Tr.t("screenshot-close")
                onPicked: root.close()
            }
        }
    }

    // El aviso: a 96 px de arriba, alto 40, radio 12, inverseSurface.
    Rectangle {
        id: toastBox
        visible: root.toast !== ""
        anchors.top: parent.top
        anchors.topMargin: 96
        anchors.horizontalCenter: parent.horizontalCenter
        width: toastText.implicitWidth + 32
        height: 40
        radius: Style.r(12)
        color: root.c.inverseSurface
        Accessible.role: Accessible.StaticText
        Accessible.name: root.toast
        Text {
            id: toastText
            anchors.centerIn: parent
            text: root.toast
            color: root.c.inverseOnSurface
            font.family: Fonts.family
            font.pixelSize: 14
        }
    }

    // La línea entre grupos: 1 × 24, outlineVariant.
    component Divider: Rectangle {
        anchors.verticalCenter: parent.verticalCenter
        width: 1
        height: 24
        color: root.c.outlineVariant
    }

    // Un botón de texto (los segmentados de arriba o los chicos de 32 de alto).
    component Pill: FocusScope {
        id: pill
        property string hoverId: ""
        property string text: ""
        property string icon: ""
        property bool selected: false
        property bool segmented: false
        property bool first: false
        property bool last: false
        property int h: 32
        property int hpad: 10
        property int fontSize: 12
        signal picked()

        readonly property bool hovered: mouse.containsMouse || root.forcedHover === hoverId
        // Pixel art: lo elegido en `primary` lleno (artboards `*Pixel`).
        readonly property color bg: selected ? (Style.pixel ? root.c.primary : root.c.secondaryContainer) : "transparent"
        readonly property color fg: selected ? (Style.pixel ? root.c.onPrimary : root.c.onSecondaryContainer) : root.c.onSurface
        readonly property color edge: segmented ? root.c.outline
            : (selected ? root.c.secondaryContainer : root.c.outlineVariant)
        readonly property real r: segmented ? 20 : 8

        anchors.verticalCenter: parent ? parent.verticalCenter : undefined
        width: content.width + hpad * 2
        height: h
        activeFocusOnTab: true
        Accessible.role: Accessible.Button
        Accessible.name: text
        Accessible.checkable: true
        Accessible.checked: selected
        Keys.onReturnPressed: picked()
        Keys.onSpacePressed: picked()

        // Radios por esquina (20 0 0 20 / 0 / 0 20 20 0 en los segmentados).
        Rectangle {
            anchors.fill: parent
            color: root.lit(pill.bg, pill.hovered)
            radius: Style.r(pill.r)
            topLeftRadius: Style.r(pill.segmented ? (pill.first ? pill.r : 0) : pill.r)
            bottomLeftRadius: Style.r(pill.segmented ? (pill.first ? pill.r : 0) : pill.r)
            topRightRadius: Style.r(pill.segmented ? (pill.last ? pill.r : 0) : pill.r)
            bottomRightRadius: Style.r(pill.segmented ? (pill.last ? pill.r : 0) : pill.r)
            border.width: 1
            border.color: root.lit(pill.edge, pill.hovered)
            Behavior on color { ColorAnimation { duration: Motion.enabled ? Motion.ms(150) : 0 } }
        }
        Row {
            id: content
            anchors.centerIn: parent
            spacing: 8
            Icon {
                visible: pill.icon !== ""
                anchors.verticalCenter: parent.verticalCenter
                name: pill.icon
                size: 16
                color: root.lit(pill.fg, pill.hovered)
            }
            Text {
                anchors.verticalCenter: parent.verticalCenter
                text: pill.text
                color: root.lit(pill.fg, pill.hovered)
                font.family: Fonts.face(pill.fontSize)
                font.pixelSize: pill.fontSize
                font.weight: Fonts.weight(Font.Medium, pill.fontSize); font.styleName: Fonts.style(Font.Medium, pill.fontSize)
                font.features: Fonts.features(pill.fontSize)
            }
        }
        FocusRing { radius: Style.r(pill.r) }
        MouseArea {
            id: mouse
            anchors.fill: parent
            hoverEnabled: true
            cursorShape: Qt.PointingHandCursor
            onClicked: pill.picked()
        }
    }

    // Un botón redondo con un ícono (el disparador y cerrar).
    component RoundButton: FocusScope {
        id: rb
        property string hoverId: ""
        property int size: 40
        property color fill: "transparent"
        property string iconName: ""
        property int iconSize: 16
        property color iconColor: "white"
        property real stroke: 2
        property string label: ""
        signal picked()

        readonly property bool hovered: mouse.containsMouse || root.forcedHover === hoverId
        anchors.verticalCenter: parent ? parent.verticalCenter : undefined
        width: size
        height: size
        activeFocusOnTab: true
        Accessible.role: Accessible.Button
        Accessible.name: label
        Keys.onReturnPressed: picked()
        Keys.onSpacePressed: picked()

        Rectangle {
            anchors.fill: parent
            radius: Style.r(rb.size / 2)
            color: root.lit(rb.fill, rb.hovered)
            Behavior on color { ColorAnimation { duration: Motion.enabled ? Motion.ms(150) : 0 } }
        }
        Icon {
            anchors.centerIn: parent
            name: rb.iconName
            size: rb.iconSize
            strokeWidth: rb.stroke
            color: root.lit(rb.iconColor, rb.hovered)
        }
        FocusRing { radius: Style.r(rb.size / 2) }
        MouseArea {
            id: mouse
            anchors.fill: parent
            hoverEnabled: true
            cursorShape: Qt.PointingHandCursor
            onClicked: rb.picked()
        }
    }

    // El anillo de foco del diseño: 2 px de secondary, separado 2 px.
    component FocusRing: Rectangle {
        visible: parent.activeFocus
        anchors.fill: parent
        anchors.margins: -4
        radius: Style.r(8)
        color: "transparent"
        border.width: Style.focusWidth
        border.color: Style.focusColor(root.c)
    }
}
