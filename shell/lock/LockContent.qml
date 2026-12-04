// La pantalla de bloqueo del artboard «Dock, capturas y bloqueo» (DockShotLock.dc.html), sin
// Quickshell: el fondo (el de pantalla, desenfocado con `lock.blur`, y las dos manchas de color del
// tema con `lock.theme`), la hora grande, la fecha, la inicial del usuario, el campo de la contraseña
// (borde primario; de color de error y sacudiéndose si la contraseña no es), el mensaje y «Desbloquear».
//
// Lo dibuja Lock.qml en cada monitor (dentro del bloqueo de sesión de Wayland) y la hoja de pruebas
// (lock-sheet.qml) sola. Solo dibuja: la contraseña la comprueba PAM en Lock.qml (`submit`).
import QtQuick
import QtQuick.Effects
import QtQuick.Shapes
import "../"

FocusScope {
    id: root

    required property var palette_
    property date now: new Date()
    // El nombre del usuario: se muestra su inicial.
    property string userName: ""
    // La imagen de fondo ("" si foo no dibuja el fondo) y si va desenfocada.
    property string wallpaper: ""
    property bool blur: true
    // Las manchas de color del tema (`lock.theme`).
    property bool themed: true
    // La contraseña incorrecta: borde y mensaje de color de error.
    property bool error: false
    // Comprobando con PAM: no se puede volver a mandar.
    property bool busy: false
    property alias password: field.text

    signal submit(string password)
    signal edited()

    readonly property var c: palette_

    // La sacudida del diseño: 320 ms, −6 px al 25 % y +6 px al 75 %.
    function shake() { shakeAnim.restart(); }
    function focusField() { field.forceActiveFocus(); }

    // El brillo al pasar el mouse del diseño (`filter: brightness(1.15)`): cada canal × 1,15.
    function lit(color, on) {
        if (!on) return color;
        const k = Qt.lighter(color, 1);
        return Qt.rgba(Math.min(1, k.r * 1.15), Math.min(1, k.g * 1.15), Math.min(1, k.b * 1.15), k.a);
    }

    function send() {
        if (busy) return;
        root.submit(field.text);
    }

    // El fondo del recuadro del diseño (#2E2A44, que no es un rol del tema): surfaceContainerLow con un
    // 26 % de inversePrimary, que en el tema violeta da #302942.
    Rectangle {
        anchors.fill: parent
        readonly property color tint: Qt.lighter(root.c.inversePrimary, 1)
        color: Qt.tint(root.c.surfaceContainerLow, Qt.rgba(tint.r, tint.g, tint.b, 0.26))
    }

    Image {
        id: wall
        anchors.fill: parent
        visible: root.wallpaper !== "" && status === Image.Ready
        source: root.wallpaper
        fillMode: Image.PreserveAspectCrop
        asynchronous: true
        cache: false
        layer.enabled: root.blur
        layer.effect: MultiEffect {
            blurEnabled: true
            blur: 1
            blurMax: 64
            autoPaddingEnabled: false
        }
    }

    // Dos manchas: primaryContainer al 25 % · 30 % y tertiaryContainer al 80 % · 75 %, al 70 %.
    Item {
        anchors.fill: parent
        visible: root.themed
        opacity: 0.7
        Spot { cx: 0.25; cy: 0.30; reach: 0.55; tint: root.c.primaryContainer }
        Spot { cx: 0.80; cy: 0.75; reach: 0.50; tint: root.c.tertiaryContainer }
    }

    Column {
        id: column
        anchors.centerIn: parent
        spacing: 6

        Text {
            anchors.horizontalCenter: parent.horizontalCenter
            height: 100
            verticalAlignment: Text.AlignVCenter
            text: Qt.formatTime(root.now, "HH:mm")
            color: root.c.onPrimaryContainer
            font.family: Fonts.face(96)
            font.pixelSize: 96
            font.weight: Fonts.weight(Font.Light, 96); font.styleName: Fonts.style(Font.Light, 96)
            font.features: Fonts.features(96)
        }
        Text {
            anchors.horizontalCenter: parent.horizontalCenter
            text: Tr.t("lock-date", {
                weekday: Tr.locale.toString(root.now, "dddd"),
                day: root.now.getDate(),
                month: Tr.locale.toString(root.now, "MMMM")
            })
            color: root.c.onSecondaryContainer
            font.family: Fonts.family
            font.pixelSize: 18
        }
        Item { width: 1; height: 18 }   // el margin-top: 24 del avatar (menos la separación)
        Rectangle {
            anchors.horizontalCenter: parent.horizontalCenter
            width: 64
            height: 64
            radius: Style.r(32)
            color: root.c.secondaryContainer
            Accessible.ignored: true
            Text {
                anchors.centerIn: parent
                text: (root.userName || "?").charAt(0).toUpperCase()
                color: root.c.onSecondaryContainer
                font.family: Fonts.face(24)
                font.pixelSize: 24
                font.weight: Fonts.weight(Font.Medium, 24); font.styleName: Fonts.style(Font.Medium, 24)
                font.features: Fonts.features(24)
            }
        }
        Item { width: 1; height: 4 }    // el margin-top: 10 del campo
        Item {
            anchors.horizontalCenter: parent.horizontalCenter
            width: 280
            height: 52
            Rectangle {
                id: box
                width: parent.width
                height: parent.height
                radius: Style.r(26)
                readonly property color lowest: Qt.lighter(root.c.surfaceContainerLowest, 1)
                color: Qt.rgba(lowest.r, lowest.g, lowest.b, 0.7)
                border.width: 2
                border.color: root.error ? root.c.error : root.c.primary
                // La sombra dura del pixel art (`theme.style`).
                StyleShadow { c: root.c; step: 0; offset: Style.smallShadow }

                TextInput {
                    id: field
                    anchors.fill: parent
                    anchors.leftMargin: 18
                    anchors.rightMargin: 18
                    verticalAlignment: TextInput.AlignVCenter
                    horizontalAlignment: TextInput.AlignHCenter
                    echoMode: TextInput.Password
                    passwordCharacter: "•"   // i18n: no (carácter)
                    color: root.c.onSurface
                    selectionColor: root.c.primaryContainer
                    font.family: Fonts.family
                    font.pixelSize: 15
                    focus: true
                    clip: true
                    readOnly: root.busy
                    Accessible.role: Accessible.EditableText
                    Accessible.name: Tr.t("lock-password")
                    Accessible.passwordEdit: true
                    onTextEdited: root.edited()
                    Keys.onReturnPressed: root.send()
                    Keys.onEnterPressed: root.send()
                }
                Text {
                    anchors.centerIn: parent
                    visible: field.text === ""
                    text: Tr.t("lock-password")
                    // El texto de ejemplo de un campo: el color del texto al 54 %.
                    color: root.c.onSurface
                    opacity: 0.54
                    font.family: Fonts.family
                    font.pixelSize: 15
                }
                SequentialAnimation {
                    id: shakeAnim
                    NumberAnimation { target: box; property: "x"; to: -6; duration: 80; easing.type: Easing.InOutQuad }
                    NumberAnimation { target: box; property: "x"; to: 6; duration: 160; easing.type: Easing.InOutQuad }
                    NumberAnimation { target: box; property: "x"; to: 0; duration: 80; easing.type: Easing.InOutQuad }
                }
            }
        }
        Text {
            anchors.horizontalCenter: parent.horizontalCenter
            height: 18
            verticalAlignment: Text.AlignVCenter
            text: root.error ? Tr.t("lock-wrong-password") : Tr.t("lock-hint")
            color: root.error ? root.c.error : root.c.onSurfaceVariant
            font.family: Fonts.family
            font.pixelSize: 13
            Accessible.role: Accessible.StaticText
            Accessible.name: text
        }
        Rectangle {
            id: unlock
            anchors.horizontalCenter: parent.horizontalCenter
            width: unlockText.implicitWidth + 32
            height: 36
            radius: Style.r(18)
            readonly property bool hovered: unlockMouse.containsMouse
            color: root.lit(root.c.primary, hovered)
            opacity: root.busy ? 0.6 : 1
            Behavior on color { ColorAnimation { duration: Motion.enabled ? Motion.ms(150) : 0 } }
            Accessible.role: Accessible.Button
            Accessible.name: unlockText.text
            Text {
                id: unlockText
                anchors.centerIn: parent
                text: Tr.t("lock-unlock")
                color: root.lit(root.c.onPrimary, unlock.hovered)
                font.family: Fonts.family
                font.pixelSize: 13
                font.weight: Fonts.weight(Font.Medium); font.styleName: Fonts.style(Font.Medium)
            }
            MouseArea {
                id: unlockMouse
                anchors.fill: parent
                hoverEnabled: true
                cursorShape: Qt.PointingHandCursor
                onClicked: root.send()
            }
        }
    }

    // Una mancha de color como `radial-gradient(circle at X Y, color 0, transparent R)`: el radio es R
    // de la distancia a la esquina más lejana.
    component Spot: Shape {
        id: spot
        property real cx: 0.5
        property real cy: 0.5
        property real reach: 0.5
        property color tint: "black"
        anchors.fill: parent
        readonly property real px: width * cx
        readonly property real py: height * cy
        readonly property real far: Math.sqrt(Math.pow(Math.max(px, width - px), 2) + Math.pow(Math.max(py, height - py), 2))
        ShapePath {
            strokeWidth: -1
            fillGradient: RadialGradient {
                centerX: spot.px; centerY: spot.py; centerRadius: spot.far * spot.reach
                focalX: spot.px; focalY: spot.py
                GradientStop { position: 0; color: spot.tint }
                GradientStop { position: 1; color: Qt.rgba(spot.tint.r, spot.tint.g, spot.tint.b, 0) }
            }
            PathRectangle { x: 0; y: 0; width: spot.width; height: spot.height }
        }
    }
}
