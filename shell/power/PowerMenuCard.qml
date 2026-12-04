// La tarjeta del menú de energía (artboard «Main.dc.html»): encabezado, la grilla de seis acciones,
// la confirmación con cuenta regresiva y el «…ando». La dibuja PowerMenu.qml dentro de su ventana; la
// hoja de pruebas (sheet.qml) la dibuja sola, con un `foo` de mentira. Ver PowerMenu.qml y
// docs/adr/0008-power-menu.md.
import QtQuick
import QtQuick.Effects
import "../"

FocusScope {
    id: root
    focus: true

    // El cliente de food (`act`, `closePowerMenu`, `config`), los colores y lo de `foo power info`.
    required property var foo
    required property var palette_
    property var info: null
    // Para la hoja de pruebas (sheet.qml): arrancar en otra fase sin tocar nada.
    property string startPhase: "menu"
    property int startAction: -1

    readonly property var c: root.palette_
    readonly property int countdown: (root.foo.config.power && root.foo.config.power.countdown) || 10
    readonly property bool canHibernate: !root.info || root.info.can_hibernate !== false

    // Las seis acciones, en el orden del diseño. `confirm`: las que cierran todo piden
    // confirmación con cuenta regresiva; las otras se hacen y el menú se cierra.
    readonly property var actions: [
        { id: "lock", icon: "lock", label: Tr.t("power-lock"), key: Tr.t("power-key-lock"),
          running: Tr.t("power-running-lock"), confirm: false },
        { id: "suspend", icon: "suspend", label: Tr.t("power-suspend"), key: Tr.t("power-key-suspend"),
          running: Tr.t("power-running-suspend"), confirm: false },
        { id: "hibernate", icon: "hibernate", label: Tr.t("power-hibernate"), key: Tr.t("power-key-hibernate"),
          running: Tr.t("power-running-hibernate"), confirm: true,
          title: Tr.t("power-confirm-title-hibernate"), cta: Tr.t("power-confirm-cta-hibernate") },
        { id: "logout", icon: "logout", label: Tr.t("power-logout"), key: Tr.t("power-key-logout"),
          running: Tr.t("power-running-logout"), confirm: true,
          title: Tr.t("power-confirm-title-logout"), cta: Tr.t("power-confirm-cta-logout") },
        { id: "reboot", icon: "reboot", label: Tr.t("power-reboot"), key: Tr.t("power-key-reboot"),
          running: Tr.t("power-running-reboot"), confirm: true,
          title: Tr.t("power-confirm-title-reboot"), cta: Tr.t("power-confirm-cta-reboot") },
        { id: "off", icon: "power", label: Tr.t("power-off"), key: Tr.t("power-key-off"),
          running: Tr.t("power-running-off"), confirm: true, danger: true,
          title: Tr.t("power-confirm-title-off"), cta: Tr.t("power-confirm-cta-off") }
    ]
    function confirmBody(id, seconds) {
        switch (id) {
        case "hibernate": return Tr.t("power-confirm-body-hibernate", { seconds: seconds });
        case "logout": return Tr.t("power-confirm-body-logout", { seconds: seconds });
        case "reboot": return Tr.t("power-confirm-body-reboot", { seconds: seconds });
        default: return Tr.t("power-confirm-body-off", { seconds: seconds });
        }
    }

    // `menu`, `confirm` o `running`, como en el diseño.
    property string phase: "menu"
    property var action: null
    property int remaining: 0
    property int selected: 0
    // El anillo de foco solo se ve si se está usando el teclado.
    property bool keyboard: false

    function uptimeText(seconds) {
        const days = Math.floor(seconds / 86400), hours = Math.floor(seconds % 86400 / 3600);
        const minutes = Math.floor(seconds % 3600 / 60);
        if (days > 0) return Tr.t("power-uptime-days", { days: days, hours: hours });
        if (hours > 0) return Tr.t("power-uptime-hours", { hours: hours, minutes: minutes });
        return Tr.t("power-uptime-minutes", { minutes: minutes });
    }

    function usable(a) { return a.id !== "hibernate" || canHibernate; }

    function pick(index) {
        const a = actions[index];
        if (!a || !usable(a)) return;
        action = a;
        if (a.confirm) {
            remaining = countdown;
            phase = "confirm";
            tick.restart();
        } else {
            phase = "running";
            soon.restart();
        }
    }
    function confirmNow() {
        tick.stop();
        phase = "running";
        // Al volver de hibernar el menú no tiene que seguir abierto: se cierra antes.
        if (action.id === "hibernate") soon.restart();
        else root.foo.act(["power", action.id]);
    }
    function cancel() {
        tick.stop();
        soon.stop();
        phase = "menu";
        action = null;
    }

    // La cuenta regresiva: al llegar a 0, se hace.
    Timer {
        id: tick
        interval: 1000
        repeat: true
        onTriggered: {
            root.remaining -= 1;
            if (root.remaining <= 0) root.confirmNow();
        }
    }
    // Bloquear, suspender e hibernar: se ve el «…ando» un instante, se cierra el menú y se hace.
    Timer {
        id: soon
        interval: 600
        onTriggered: {
            const id = root.action.id;
            root.foo.closePowerMenu();
            root.foo.act(["power", id]);
        }
    }

    Component.onCompleted: {
        forceActiveFocus();
        if (startAction >= 0) {
            action = actions[startAction];
            phase = startPhase;
            remaining = Math.max(1, countdown - 3);
        }
    }

    Keys.onPressed: event => {
        if (event.key === Qt.Key_Escape) {
            if (root.phase === "menu") root.foo.closePowerMenu();
            else root.cancel();
        } else if (root.phase === "confirm" && (event.key === Qt.Key_Return || event.key === Qt.Key_Enter)) {
            root.confirmNow();
        } else if (root.phase !== "menu") {
            return;
        } else if (event.key === Qt.Key_Return || event.key === Qt.Key_Enter || event.key === Qt.Key_Space) {
            root.pick(root.selected);
        } else if (event.key === Qt.Key_Left || event.key === Qt.Key_Right) {
            const step = (event.key === Qt.Key_Right) !== Tr.rtl ? 1 : -1;
            root.selected = (root.selected + step + 6) % 6;
            root.keyboard = true;
        } else if (event.key === Qt.Key_Up || event.key === Qt.Key_Down || event.key === Qt.Key_Tab) {
            root.selected = (root.selected + 3) % 6;
            root.keyboard = true;
        } else {
            const letter = (event.text || "").toUpperCase();
            const index = root.actions.findIndex(a => a.key === letter);
            if (letter === "" || index < 0) return;
            root.selected = index;
            root.pick(index);
        }
        event.accepted = true;
    }

    // La tarjeta, para que la ventana le pida a niri el desenfoque de lo de atrás (vidrio).
    readonly property Item blurPanel: card

    RectangularShadow {
        // En pixel art la sombra es dura (StyleShadow, adentro de la tarjeta).
        visible: !Style.pixel
        anchors.fill: card
        radius: card.radius
        offset.y: 12
        blur: 32
        color: Qt.rgba(0, 0, 0, 0.38)
    }

    // La tarjeta: 504 px, radio 28, relleno de 24 y 20 entre las partes.
    Rectangle {
        id: card
        anchors.centerIn: parent
        width: 504
        height: column.implicitHeight + 48
        radius: Style.r(28)
        color: Style.pixel ? "transparent" : (root.c.surface)   // surfaceContainerHigh
        Accessible.role: Accessible.Dialog
        Accessible.name: Tr.t("power-title")

        // El borde y la sombra del estilo (`theme.style`).
        StyleEdge { c: root.c }
        StyleShadow { c: root.c; fill: root.c.surface }

        // Que un clic en la tarjeta no la cierre.
        MouseArea { anchors.fill: parent }

        Column {
            id: column
            x: 24
            y: 24
            width: parent.width - 48
            spacing: 20

            // Encabezado: ícono en un cuadrado de 48, título y quién / desde cuándo.
            Row {
                spacing: 16
                Rectangle {
                    width: 48
                    height: 48
                    radius: Style.r(16)
                    color: root.c.primaryContainer
                    Icon { anchors.centerIn: parent; name: "power"; size: 24; color: root.c.onPrimaryContainer }
                }
                Column {
                    anchors.verticalCenter: parent.verticalCenter
                    spacing: 2
                    Text {
                        text: Tr.t("power-title")
                        color: root.c.onSurface
                        font { family: Fonts.face(24); pixelSize: 24; features: Fonts.features(24) }
                        lineHeight: 32
                        lineHeightMode: Text.FixedHeight
                    }
                    Text {
                        visible: root.info !== null && root.info.user !== ""
                        text: root.info ? Tr.t("power-subtitle", {
                            user: root.info.user, host: root.info.host,
                            uptime: root.uptimeText(root.info.uptime_seconds) }) : ""
                        color: root.c.onSurfaceVariant
                        font { family: Fonts.family; pixelSize: 14 }
                        lineHeight: 20
                        lineHeightMode: Text.FixedHeight
                    }
                }
            }

            // Las seis acciones.
            Grid {
                visible: root.phase === "menu"
                columns: 3
                spacing: 12
                Repeater {
                    model: root.actions
                    delegate: Tile {
                        required property var modelData
                        required property int index
                        width: (column.width - 24) / 3
                        action: modelData
                        current: root.keyboard && root.selected === index
                        onActivated: root.pick(index)
                        onHovered: { root.selected = index; root.keyboard = false; }
                    }
                }
            }

            // Confirmación con cuenta regresiva.
            Rectangle {
                visible: root.phase === "confirm"
                width: column.width
                height: confirmColumn.implicitHeight + 48
                radius: Style.r(20)
                color: root.c.surfaceContainerHighest
                Column {
                    id: confirmColumn
                    x: 24
                    y: 24
                    width: parent.width - 48
                    spacing: 16
                    Text {
                        width: parent.width
                        text: root.action ? root.action.title || "" : ""
                        color: root.c.onSurface
                        wrapMode: Text.Wrap
                        font { family: Fonts.face(22); pixelSize: 22; features: Fonts.features(22) }
                        lineHeight: 28
                        lineHeightMode: Text.FixedHeight
                    }
                    Text {
                        width: parent.width
                        text: root.action ? root.confirmBody(root.action.id, root.remaining) : ""
                        color: root.c.onSurfaceVariant
                        wrapMode: Text.Wrap
                        font { family: Fonts.family; pixelSize: 14 }
                        lineHeight: 20
                        lineHeightMode: Text.FixedHeight
                    }
                    // La barra se llena mientras corre la cuenta.
                    Rectangle {
                        width: parent.width
                        height: 4
                        radius: Style.r(2)
                        color: root.c.outlineVariant
                        Rectangle {
                            height: 4
                            radius: Style.r(2)
                            width: parent.width * (root.countdown - root.remaining) / root.countdown
                            color: root.action && root.action.danger ? root.c.error : root.c.primary
                            Behavior on width { NumberAnimation { duration: Motion.enabled ? Motion.cap(300) : 0 } }
                        }
                    }
                    Row {
                        anchors.right: parent.right
                        spacing: 8
                        TextButton {
                            label: Tr.t("common-cancel")
                            onClicked: root.cancel()
                        }
                        TextButton {
                            filled: true
                            label: root.action ? root.action.cta || "" : ""
                            fill: root.action && root.action.danger ? root.c.error : root.c.primary
                            ink: root.action && root.action.danger ? root.c.onError : root.c.onPrimary
                            onClicked: root.confirmNow()
                        }
                    }
                }
            }

            // Haciéndose.
            Rectangle {
                visible: root.phase === "running"
                width: column.width
                height: runningColumn.implicitHeight + 64
                radius: Style.r(20)
                color: root.c.surfaceContainerHighest
                Column {
                    id: runningColumn
                    anchors.centerIn: parent
                    spacing: 16
                    Text {
                        anchors.horizontalCenter: parent.horizontalCenter
                        text: root.action ? root.action.running : ""
                        color: root.c.onSurface
                        font { family: Fonts.family; pixelSize: 16 }
                        lineHeight: 24
                        lineHeightMode: Text.FixedHeight
                    }
                    TextButton {
                        anchors.horizontalCenter: parent.horizontalCenter
                        label: Tr.t("power-back")
                        onClicked: root.cancel()
                    }
                }
            }

            // Pie: los atajos y Cancelar.
            Item {
                width: column.width
                height: 40
                Text {
                    anchors.verticalCenter: parent.verticalCenter
                    text: Tr.t("power-hints")
                    color: root.c.onSurfaceVariant
                    font { family: Fonts.family; pixelSize: 12 }
                }
                TextButton {
                    anchors { right: parent.right; verticalCenter: parent.verticalCenter }
                    label: Tr.t("common-cancel")
                    onClicked: root.phase === "menu" ? root.foo.closePowerMenu() : root.cancel()
                }
            }
        }
    }

    // Un mosaico de la grilla: 120 px de alto, radio 20 (32 con el mouse encima), el ícono en un
    // cuadrado de 56 con radio 18 y el nombre debajo. Apagar va en los colores de error.
    component Tile: Rectangle {
        id: tile
        property var action
        property bool current: false
        signal activated()
        signal hovered()
        readonly property bool usable: root.usable(action)
        readonly property bool danger: action.danger === true

        height: 120
        radius: Style.r(area.containsMouse && usable ? 32 : 20)
        Behavior on radius {
            NumberAnimation { duration: Motion.enabled ? Motion.cap(220) : 0; easing.type: Easing.BezierSpline; easing.bezierCurve: Motion.emphasized }
        }
        color: danger ? root.c.errorContainer : root.c.surfaceContainerHighest
        opacity: usable ? 1 : 0.38
        Accessible.role: Accessible.Button
        Accessible.name: action.label
        Accessible.description: usable ? "" : Tr.t("power-hibernate-unavailable")
        // Pixel art: al apretar se hunde 2 px (artboard MainPixel).
        transform: Translate { x: Style.press(area.pressed && tile.usable); y: Style.press(area.pressed && tile.usable) }

        // La capa de estado de M3: el color del texto al 8 % con el mouse, al 12 % al apretar.
        Rectangle {
            anchors.fill: parent
            radius: parent.radius
            color: tile.danger ? root.c.onErrorContainer : root.c.onSurface
            opacity: !tile.usable ? 0 : (area.pressed ? 0.12 : (area.containsMouse ? 0.08 : 0))
            Behavior on opacity { NumberAnimation { duration: Motion.fast } }
        }
        // El anillo de foco: 3 px, separado 2 px.
        Rectangle {
            anchors { fill: parent; margins: -5 }
            radius: Style.pixel ? 0 : parent.radius + 5
            color: "transparent"
            border { width: Style.pixel ? Style.focusWidth : 3; color: Style.material ? root.c.onSurfaceVariant : Style.focusColor(root.c) }
            visible: tile.current
        }

        Column {
            anchors.centerIn: parent
            spacing: 10
            Rectangle {
                anchors.horizontalCenter: parent.horizontalCenter
                width: 56
                height: 56
                radius: Style.r(18)
                color: tile.danger ? root.c.error : root.c.secondaryContainer
                Icon {
                    anchors.centerIn: parent
                    name: tile.action.icon
                    size: 26
                    color: tile.danger ? root.c.onError : root.c.onSecondaryContainer
                }
            }
            Text {
                anchors.horizontalCenter: parent.horizontalCenter
                text: tile.action.label
                color: tile.danger ? root.c.onErrorContainer : root.c.onSurface
                font { family: Fonts.family; pixelSize: 14; weight: Fonts.weight(Font.Medium); styleName: Fonts.style(Font.Medium); letterSpacing: 0.1 }
            }
        }

        MouseArea {
            id: area
            anchors.fill: parent
            hoverEnabled: true
            cursorShape: tile.usable ? Qt.PointingHandCursor : Qt.ArrowCursor
            onEntered: tile.hovered()
            onClicked: if (tile.usable) tile.activated()
        }
    }

    // Botón de texto de M3 (40 de alto, radio 20) o relleno (`filled`).
    component TextButton: Rectangle {
        id: button
        transform: Translate { x: Style.press(buttonArea.pressed); y: Style.press(buttonArea.pressed) }   // pixel art: se hunde al apretar
        property string label
        property bool filled: false
        property color fill: root.c.primary
        property color ink: root.c.onPrimary
        signal clicked()

        implicitWidth: buttonLabel.implicitWidth + (filled ? 48 : 32)
        implicitHeight: 40
        width: implicitWidth
        height: implicitHeight
        radius: Style.r(20)
        color: filled ? fill : "transparent"
        Accessible.role: Accessible.Button
        Accessible.name: label

        Rectangle {
            anchors.fill: parent
            radius: parent.radius
            color: button.filled ? button.ink : root.c.primary
            opacity: buttonArea.pressed ? 0.12 : (buttonArea.containsMouse ? 0.08 : 0)
        }
        Text {
            id: buttonLabel
            anchors.centerIn: parent
            text: button.label
            color: button.filled ? button.ink : root.c.primary
            font { family: Fonts.family; pixelSize: 14; weight: Fonts.weight(Font.Medium); styleName: Fonts.style(Font.Medium)}
        }
        MouseArea {
            id: buttonArea
            anchors.fill: parent
            hoverEnabled: true
            cursorShape: Qt.PointingHandCursor
            onClicked: button.clicked()
        }
    }
}
