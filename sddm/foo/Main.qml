// El inicio de sesión de foo (SDDM): la misma tarjeta, los mismos colores y el mismo Robotín (el foodie
// principal) que la bienvenida de la shell (shell/welcome/Welcome.qml). Robotín reacciona: piensa
// mientras se comprueba la contraseña, se asusta si falla y festeja al entrar. Ver docs/sddm.md.
//
// SDDM carga esta carpeta sola, sin la shell: por eso trae su copia del motor de los foodies
// (Foodie.qml y FoodieDraw.js, iguales a los de shell/foodies/; una prueba de foo-config lo comprueba).
//
// SDDM le da a este archivo `userModel`, `sessionModel`, `sddm` y `config` (theme.conf).
import QtQuick

Rectangle {
    id: root
    width: 1280
    height: 720

    // --- Los colores y la tipografía (theme.conf, o theme.conf.user si hay) ------------------------
    function conf(key, fallback) { return config[key] !== undefined && config[key] !== "" ? config[key] : fallback; }
    readonly property color base: conf("base", "#090f10")
    readonly property color surface: conf("surface", "#1b2122")
    readonly property color accent: conf("accent", "#8de4f5")
    readonly property color textColor: conf("text", "#dde3e4")
    readonly property color dim: conf("dim", "#7d8b8e")
    readonly property color danger: conf("danger", "#f38ba8")
    readonly property string family: conf("font", "Adwaita Mono")

    color: base

    // --- El estado del inicio de sesión ------------------------------------------------------------
    property int userIndex: Math.max(0, userModel.lastIndex)
    property int sessionIndex: Math.max(0, sessionModel.lastIndex)
    // El estado de Robotín (uno de los de los foodies): hello al llegar, idle, thinking mientras se
    // comprueba la contraseña, error si falla y done al entrar.
    property string mood: "hello"
    property bool busy: false
    property string message: ""

    function userName() {
        if (userModel.count <= 0) return typedUser.text;
        return userModel.data(userModel.index(userIndex, 0), 257) /* NameRole */ || "";
    }
    function userLabel() {
        if (userModel.count <= 0) return "";
        return userModel.data(userModel.index(userIndex, 0), 258) /* RealNameRole */ || userName();
    }
    function sessionLabel() {
        if (sessionModel.rowCount() <= 0) return "";
        return sessionModel.data(sessionModel.index(sessionIndex, 0), 260) /* NameRole de sesiones */ || "";
    }
    function cycle(value, count, step) { return count <= 0 ? 0 : (value + step + count) % count; }

    function submit() {
        if (busy || userName() === "" || password.text === "") return;
        busy = true;
        mood = "thinking";
        message = "";
        sddm.login(userName(), password.text, sessionIndex);
    }

    Connections {
        target: sddm
        function onLoginFailed() {
            root.busy = false;
            root.mood = "error";
            root.message = "Contraseña incorrecta";
            password.text = "";
            password.forceActiveFocus();
            calm.restart();
        }
        function onLoginSucceeded() {
            root.mood = "done";
            root.message = "";
        }
    }
    // El susto dura un rato y vuelve a la calma.
    Timer { id: calm; interval: 2600; onTriggered: if (!root.busy) root.mood = "idle" }
    // El saludo del principio dura un rato y queda tranquilo.
    Timer { interval: 3000; running: true; onTriggered: if (root.mood === "hello") root.mood = "idle" }

    // --- El fondo: luces que flotan, como en la bienvenida -----------------------------------------
    Item {
        anchors.fill: parent
        clip: true
        Repeater {
            model: 5
            Rectangle {
                id: orb
                required property int index
                readonly property real size: 220 + index * 70
                width: size; height: size; radius: size / 2
                color: root.accent
                opacity: 0.07 + 0.015 * index
                property real phase: index * 1.3
                x: root.width * (0.15 + 0.17 * index) - size / 2 + Math.sin(phase) * 70
                y: root.height * (0.25 + 0.12 * ((index * 3) % 5)) - size / 2 + Math.cos(phase) * 60
                NumberAnimation on phase {
                    loops: Animation.Infinite
                    from: orb.index * 1.3; to: orb.index * 1.3 + Math.PI * 2
                    duration: 14000 + orb.index * 3000
                }
            }
        }
    }

    // --- El reloj ----------------------------------------------------------------------------------
    Column {
        anchors { top: parent.top; right: parent.right; margins: 32 }
        spacing: 2
        Text {
            id: clock
            anchors.right: parent.right
            color: root.textColor
            font { family: root.family; pixelSize: 40; bold: true }
            text: Qt.formatTime(now.date, "hh:mm")
        }
        Text {
            anchors.right: parent.right
            color: root.dim
            font { family: root.family; pixelSize: 15 }
            text: Qt.locale().toString(now.date, "dddd, d MMMM")
        }
        QtObject { id: now; property date date: new Date() }
        Timer { interval: 1000; running: true; repeat: true; onTriggered: now.date = new Date() }
    }

    // --- La tarjeta --------------------------------------------------------------------------------
    Rectangle {
        id: card
        width: 400
        height: column.implicitHeight + 64
        anchors.centerIn: parent
        radius: 22
        color: root.surface
        border { width: 1; color: Qt.alpha(root.accent, 0.35) }

        // Entra con un fundido, como todo lo de foo.
        opacity: 0
        scale: 0.96
        Component.onCompleted: { opacity = 1; scale = 1; password.forceActiveFocus(); }
        Behavior on opacity { NumberAnimation { duration: 450; easing.type: Easing.OutCubic } }
        Behavior on scale { NumberAnimation { duration: 450; easing.type: Easing.OutCubic } }

        Column {
            id: column
            anchors { left: parent.left; right: parent.right; top: parent.top; margins: 32 }
            spacing: 14

            // Robotín, con el estado de lo que pasa.
            Item {
                width: parent.width
                height: 120
                Foodie {
                    anchors.centerIn: parent
                    width: 98
                    species: "robot"
                    foodieState: root.mood
                }
            }

            Text {
                width: parent.width
                horizontalAlignment: Text.AlignHCenter
                text: root.conf("title", "foo")
                color: root.accent
                font { family: root.family; pixelSize: 30; bold: true }
            }

            // El usuario: con un solo usuario es solo su nombre; con varios, ‹ › para pasar.
            Row {
                width: parent.width
                height: 28
                visible: userModel.count > 0
                Text {
                    width: 28; height: parent.height
                    visible: userModel.count > 1
                    horizontalAlignment: Text.AlignHCenter; verticalAlignment: Text.AlignVCenter
                    text: "‹"; color: root.dim
                    font { family: root.family; pixelSize: 20 }
                    MouseArea { anchors.fill: parent; onClicked: root.userIndex = root.cycle(root.userIndex, userModel.count, -1) }
                }
                Text {
                    width: parent.width - (userModel.count > 1 ? 56 : 0); height: parent.height
                    horizontalAlignment: Text.AlignHCenter; verticalAlignment: Text.AlignVCenter
                    text: root.userLabel()
                    color: root.textColor
                    font { family: root.family; pixelSize: 17 }
                }
                Text {
                    width: 28; height: parent.height
                    visible: userModel.count > 1
                    horizontalAlignment: Text.AlignHCenter; verticalAlignment: Text.AlignVCenter
                    text: "›"; color: root.dim
                    font { family: root.family; pixelSize: 20 }
                    MouseArea { anchors.fill: parent; onClicked: root.userIndex = root.cycle(root.userIndex, userModel.count, 1) }
                }
            }
            // Sin lista de usuarios, se escribe el nombre.
            Rectangle {
                id: typedBox
                width: parent.width; height: 42; radius: 21
                visible: userModel.count <= 0
                color: Qt.alpha(root.base, 0.6)
                border { width: 1; color: typedUser.activeFocus ? root.accent : Qt.alpha(root.dim, 0.5) }
                TextInput {
                    id: typedUser
                    anchors { fill: parent; leftMargin: 18; rightMargin: 18 }
                    verticalAlignment: TextInput.AlignVCenter
                    color: root.textColor
                    font { family: root.family; pixelSize: 15 }
                    onAccepted: password.forceActiveFocus()
                    Text { visible: parent.text === ""; text: "Usuario"; color: root.dim; font: parent.font; anchors.verticalCenter: parent.verticalCenter }
                }
            }

            // La contraseña.
            Rectangle {
                width: parent.width; height: 46; radius: 23
                color: Qt.alpha(root.base, 0.6)
                border { width: 1; color: root.mood === "error" ? root.danger : (password.activeFocus ? root.accent : Qt.alpha(root.dim, 0.5)) }
                Behavior on border.color { ColorAnimation { duration: 160 } }
                TextInput {
                    id: password
                    anchors { fill: parent; leftMargin: 20; rightMargin: 52 }
                    verticalAlignment: TextInput.AlignVCenter
                    echoMode: TextInput.Password
                    passwordCharacter: "•"
                    color: root.textColor
                    font { family: root.family; pixelSize: 16 }
                    enabled: !root.busy
                    focus: true
                    onAccepted: root.submit()
                    onTextChanged: if (root.mood === "error") { root.mood = "idle"; root.message = ""; }
                    Text { visible: parent.text === ""; text: "Contraseña"; color: root.dim; font: parent.font; anchors.verticalCenter: parent.verticalCenter }
                }
                // El botón de entrar.
                Rectangle {
                    width: 34; height: 34; radius: 17
                    anchors { right: parent.right; rightMargin: 6; verticalCenter: parent.verticalCenter }
                    color: root.accent
                    opacity: go.containsMouse ? 0.85 : 1
                    Text { anchors.centerIn: parent; text: "→"; color: root.base; font { family: root.family; pixelSize: 18; bold: true } }
                    MouseArea { id: go; anchors.fill: parent; hoverEnabled: true; onClicked: root.submit() }
                }
            }

            // El mensaje de error (o nada: no se corre todo hacia abajo).
            Text {
                width: parent.width
                height: 18
                horizontalAlignment: Text.AlignHCenter
                text: root.message
                color: root.danger
                font { family: root.family; pixelSize: 13 }
            }

            // La sesión: ‹ nombre › (niri, Hyprland...).
            Row {
                width: parent.width
                height: 24
                visible: sessionModel.rowCount() > 0
                Text {
                    width: 24; height: parent.height
                    visible: sessionModel.rowCount() > 1
                    horizontalAlignment: Text.AlignHCenter; verticalAlignment: Text.AlignVCenter
                    text: "‹"; color: root.dim; font { family: root.family; pixelSize: 16 }
                    MouseArea { anchors.fill: parent; onClicked: root.sessionIndex = root.cycle(root.sessionIndex, sessionModel.rowCount(), -1) }
                }
                Text {
                    width: parent.width - (sessionModel.rowCount() > 1 ? 48 : 0); height: parent.height
                    horizontalAlignment: Text.AlignHCenter; verticalAlignment: Text.AlignVCenter
                    text: root.sessionLabel()
                    color: root.dim
                    font { family: root.family; pixelSize: 13 }
                    elide: Text.ElideRight
                }
                Text {
                    width: 24; height: parent.height
                    visible: sessionModel.rowCount() > 1
                    horizontalAlignment: Text.AlignHCenter; verticalAlignment: Text.AlignVCenter
                    text: "›"; color: root.dim; font { family: root.family; pixelSize: 16 }
                    MouseArea { anchors.fill: parent; onClicked: root.sessionIndex = root.cycle(root.sessionIndex, sessionModel.rowCount(), 1) }
                }
            }
        }
    }

    // --- Apagar y reiniciar ------------------------------------------------------------------------
    Row {
        anchors { bottom: parent.bottom; horizontalCenter: parent.horizontalCenter; margins: 28 }
        spacing: 12
        Repeater {
            model: [
                { label: "Reiniciar", can: sddm.canReboot, run: function() { sddm.reboot(); } },
                { label: "Apagar", can: sddm.canPowerOff, run: function() { sddm.powerOff(); } }
            ]
            Rectangle {
                required property var modelData
                visible: modelData.can
                width: label.implicitWidth + 36; height: 34; radius: 17
                color: area.containsMouse ? Qt.alpha(root.accent, 0.2) : "transparent"
                border { width: 1; color: Qt.alpha(root.accent, 0.4) }
                Text { id: label; anchors.centerIn: parent; text: modelData.label; color: root.textColor; font { family: root.family; pixelSize: 13 } }
                MouseArea { id: area; anchors.fill: parent; hoverEnabled: true; onClicked: modelData.run() }
            }
        }
    }
}
