// El inicio de sesión de foo (SDDM), idéntico al artboard «Inicio de sesión — m3-greeter»
// (Greeter.dc.html del canvas de diseño, ADR 0019): el fondo con un velo, el reloj grande, la tarjeta
// con el usuario, la contraseña y la sesión, los menús de usuarios y de sesiones, y abajo la máquina y
// los botones de energía (con un segundo clic para confirmar). Ver docs/sddm.md.
//
// SDDM carga esta carpeta sola, sin la shell: los colores salen de theme.conf (y theme.conf.user, que
// escribe `foo greeter sync`), los textos de i18n/catalogs.js (el mismo módulo que usa la shell) y
// Robotín, si se prende `foodie`, de la copia del motor de los foodies (Foodie.qml, FoodieDraw.js).
//
// SDDM le da a este archivo `sddm`, `userModel`, `sessionModel` y `config`. La hoja de pruebas
// (sddm/greeter-sheet.qml) los imita para sacar capturas sin SDDM.
import QtQuick
import "i18n/catalogs.js" as Catalogs

Rectangle {
    id: root
    width: 1440
    height: 860

    // --- Colores, tipografía y opciones (theme.conf) -----------------------------------------------
    function conf(key, fallback) {
        const v = config[key];
        return v !== undefined && v !== null && String(v) !== "" ? v : fallback;
    }
    function confBool(key) { const v = config[key]; return v === true || String(v) === "true"; }
    // Los roles de Material 3 («…Ink» es el «on…» de M3: en QML un nombre «onX» es un manejador de
    // señal), con los valores del tema por defecto de foo (el verde) si theme.conf no los trae.
    readonly property color surface: conf("surface", "#2b2930")              // surfaceContainerHigh
    readonly property color surfaceLow: conf("surface_container_low", "#1d1b20")
    readonly property color surfaceHighest: conf("surface_container_highest", "#36343b")
    readonly property color primary: conf("accent", "#9cd67d")
    readonly property color primaryInk: conf("on_primary", "#0d3900")
    readonly property color primaryContainer: conf("primary_container", "#235107")
    readonly property color primaryContainerInk: conf("on_primary_container", "#b7f397")
    readonly property color secondary: conf("secondary", "#bdcbb0")
    readonly property color secondaryContainer: conf("secondary_container", "#3b4b33")
    readonly property color secondaryContainerInk: conf("on_secondary_container", "#d7e8cc")
    readonly property color tertiaryContainer: conf("tertiary_container", "#633b48")
    readonly property color surfaceInk: conf("text", "#e6e0e9")
    readonly property color surfaceVariantInk: conf("dim", "#cac4d0")
    readonly property color outline: conf("outline", "#938f99")
    readonly property color error: conf("danger", "#f2b8b5")
    readonly property color errorInk: conf("on_error", "#601410")
    readonly property color wallpaperInk: conf("on_wallpaper", "#ffffff")
    // Las iniciales de cada usuario, en rueda: [fondo, texto].
    readonly property var tints: [
        [primaryContainer, primaryContainerInk],
        [conf("cyan_container", "#0f4c5c"), conf("on_cyan_container", "#b8eaff")],
        [conf("avatar_3", "#5c3328"), conf("on_avatar_3", "#ffdbd0")]
    ]
    readonly property string family: conf("font", "Roboto Flex")
    // Roboto Flex es variable y Qt elige su peso solo por el nombre del estilo (shell/Fonts.qml).
    readonly property bool variableFont: family === "Roboto Flex"
    function weight(w) { return variableFont ? Font.Normal : w; }
    function style(w) {
        if (!variableFont) return "";
        return w <= 350 ? "Light" : w <= 450 ? "Regular" : w <= 550 ? "Medium" : w <= 650 ? "SemiBold" : "Bold";
    }
    readonly property string backgroundImage: conf("background", "")
    // Qué es el fondo (`image`, `animated` para un GIF o `video`), cómo se acomoda (`wallpaper.fit`) y si
    // las luces se mueven (`animations.enabled`): los copia `foo greeter sync`, igual que el fondo.
    readonly property string backgroundKind: conf("background_kind", "image")
    readonly property string backgroundFit: conf("background_fit", "fill")
    readonly property bool animate: !(config["animations"] === false || String(config["animations"]) === "false")
    readonly property color base: conf("base", "#141218")
    readonly property bool showFoodie: confBool("foodie")

    // --- Idioma (el del sistema, que SDDM hereda de locale.conf) -----------------------------------
    readonly property string lang: Catalogs.resolve("auto", Qt.locale().uiLanguages || [Qt.locale().name])
    readonly property var locale: Qt.locale(lang === Catalogs.PSEUDO ? "en_US" : lang.replace("-", "_"))
    function tr(id, args) { return Catalogs.format(lang, id, args || {}); }
    LayoutMirroring.enabled: Catalogs.isRtl(lang)
    LayoutMirroring.childrenInherit: true

    // La curva de foo para lo que se mueve; los cambios de color del :hover del diseño son «ease».
    readonly property int hoverMs: 150

    color: surfaceLow

    // --- Usuarios y sesiones -----------------------------------------------------------------------
    // Los modelos de SDDM se leen por sus roles (name, realName / name, type) con un Instantiator: así
    // la hoja de pruebas los imita con un ListModel.
    Instantiator {
        id: users
        model: userModel
        delegate: QtObject {
            required property int index
            required property var model
            readonly property string login: model.name || ""
            readonly property string full: model.realName || model.name || ""
        }
    }
    Instantiator {
        id: sessions
        model: sessionModel
        delegate: QtObject {
            required property var model
            readonly property string name: model.name || ""
            readonly property int type: model.type || 0
        }
    }

    property int userIndex: Math.max(0, userModel.lastIndex || 0)
    property int sessionIndex: Math.max(0, sessionModel.lastIndex || 0)
    readonly property var user: users.count > 0 ? users.objectAt(Math.min(userIndex, users.count - 1)) : null
    readonly property var session: sessions.count > 0 ? sessions.objectAt(Math.min(sessionIndex, sessions.count - 1)) : null
    readonly property string sessionName: session ? session.name : ""

    function initials(name) {
        return String(name).split(" ").filter(p => p.length > 0).map(p => p[0]).slice(0, 2).join("").toUpperCase();
    }
    function tintOf(i) { return tints[((i % tints.length) + tints.length) % tints.length]; }
    function loginName() { return user ? user.login : typedUser.text; }

    // --- Estado (el `state` del artboard) ----------------------------------------------------------
    property bool busy: false
    property string err: ""
    property string ok: ""
    property bool usersOpen: false
    property bool sessionsOpen: false
    // El botón de energía que espera el segundo clic ("suspend", "reboot", "poweroff" o "").
    property string confirm: ""
    // Robotín (opción `foodie`): hello al llegar, thinking al comprobar, error y done.
    property string mood: "hello"
    // Para la hoja de pruebas: la contraseña escrita, y la hora fija.
    property alias passwordText: password.text
    property alias clockDate: now.date
    property alias clockRunning: clockTimer.running

    function submit() {
        if (busy) return;
        if (loginName() === "") { typedUser.forceActiveFocus(); return; }
        busy = true;
        err = "";
        ok = "";
        mood = "thinking";
        sddm.login(loginName(), password.text, sessionIndex);
    }

    Connections {
        target: sddm
        function onLoginFailed() {
            root.busy = false;
            root.err = tr("greeter-wrong-password");
            root.mood = "error";
            password.text = "";
            password.forceActiveFocus();
            shake.restart();
            calm.restart();
        }
        function onLoginSucceeded() {
            root.busy = false;
            root.ok = tr("greeter-starting", { session: root.sessionName });
            root.mood = "done";
            password.text = "";
        }
    }
    Timer { id: calm; interval: 2600; onTriggered: if (!root.busy && root.mood === "error") root.mood = "idle" }
    Timer { interval: 3000; running: root.showFoodie; onTriggered: if (root.mood === "hello") root.mood = "idle" }
    Timer { id: confirmTimer; interval: 3000; onTriggered: root.confirm = "" }

    function power(id) {
        if (confirm !== id) {
            confirm = id;
            confirmTimer.restart();
            return;
        }
        confirm = "";
        if (id === "suspend") sddm.suspend();
        else if (id === "reboot") sddm.reboot();
        else if (id === "poweroff") sddm.powerOff();
    }

    // --- Lo que se repite --------------------------------------------------------------------------
    // filter: brightness(1.15) del :hover del diseño, sobre un color sólido.
    function bright(c, on) {
        if (!on) return c;
        return Qt.rgba(Math.min(1, c.r * 1.15), Math.min(1, c.g * 1.15), Math.min(1, c.b * 1.15), c.a);
    }

    // Un ícono de trazo del diseño (viewBox 24 × 24, puntas y uniones redondeadas).
    component StrokeIcon: Canvas {
        id: icon
        property string path: ""
        property color stroke: "black"
        property real strokeWidth: 2
        property int size: 20
        width: size
        height: size
        onPathChanged: requestPaint()
        onStrokeChanged: requestPaint()
        onPaint: {
            const ctx = getContext("2d");
            ctx.reset();
            ctx.clearRect(0, 0, width, height);
            ctx.scale(width / 24, height / 24);
            ctx.lineCap = "round";
            ctx.lineJoin = "round";
            ctx.lineWidth = strokeWidth;
            ctx.strokeStyle = stroke;
            ctx.path = path;
            ctx.stroke();
        }
    }

    // Un botón del diseño (`.hov`): brillo al pasar el mouse y anillo de foco con el teclado.
    component HovButton: Rectangle {
        id: btn
        property color fill: "transparent"
        property string label: ""
        readonly property bool hovered: area.containsMouse
        signal activated()
        color: root.bright(fill, hovered)
        Behavior on color { ColorAnimation { duration: root.hoverMs; easing.type: Easing.InOutQuad } }
        activeFocusOnTab: true
        Accessible.role: Accessible.Button
        Accessible.name: label
        Accessible.onPressAction: activated()
        Keys.onReturnPressed: activated()
        Keys.onEnterPressed: activated()
        Keys.onSpacePressed: activated()
        // outline: 2px solid secondary; outline-offset: 2px.
        Rectangle {
            visible: btn.activeFocus
            anchors.fill: parent
            anchors.margins: -4
            radius: btn.radius + 4
            color: "transparent"
            border.width: 2
            border.color: root.secondary
        }
        MouseArea {
            id: area
            anchors.fill: parent
            hoverEnabled: true
            cursorShape: Qt.PointingHandCursor
            onClicked: btn.activated()
        }
    }

    // Una sombra (box-shadow 0 offsetY blur color) para `target`, en un Canvas: su sombra borrosa
    // anda en cualquier backend y sigue la cuenta del CSS (shadowBlur = el blur del diseño). Como en
    // CSS, debajo de la caja no hay sombra: se borra con destination-out.
    component SoftShadow: Canvas {
        id: shadowCanvas
        property Item target
        property real cornerRadius: 0
        property real blur: 0
        property real offsetY: 0
        property color shadowColor: "black"
        readonly property real pad: blur * 1.5 + Math.abs(offsetY)
        x: target.x - pad
        y: target.y - pad
        width: target.width + 2 * pad
        height: target.height + 2 * pad
        onWidthChanged: requestPaint()
        onHeightChanged: requestPaint()
        onPaint: {
            const ctx = getContext("2d");
            ctx.reset();
            ctx.clearRect(0, 0, width, height);
            ctx.shadowColor = shadowColor;
            ctx.shadowBlur = blur;
            ctx.shadowOffsetY = offsetY;
            ctx.fillStyle = "black";
            ctx.beginPath();
            ctx.roundedRect(pad, pad, target.width, target.height, cornerRadius, cornerRadius);
            ctx.fill();
            ctx.shadowColor = "transparent";
            ctx.globalCompositeOperation = "destination-out";
            ctx.beginPath();
            ctx.roundedRect(pad, pad, target.width, target.height, cornerRadius, cornerRadius);
            ctx.fill();
        }
    }

    // Las iniciales de un usuario en un círculo.
    component Initials: Rectangle {
        property string name: ""
        property int tintIndex: 0
        property int fontSize: 36
        radius: width / 2
        color: root.tintOf(tintIndex)[0]
        Text {
            anchors.centerIn: parent
            text: root.initials(parent.name)
            color: root.tintOf(parent.tintIndex)[1]
            font { family: root.family; pixelSize: parent.fontSize; weight: root.weight(Font.Medium); styleName: root.style(Font.Medium) }
        }
    }

    // --- El fondo ----------------------------------------------------------------------------------
    // El mismo que el del escritorio (shell/wallpaper/Wallpaper.qml). Sin fondo, las cinco luces del
    // color de acento que flotan despacio sobre el color base; con uno (`background`, lo copia
    // `foo greeter sync` cada vez que cambia el del escritorio), la imagen, el GIF (animado) o el video
    // (se repite, sin sonido). Si el fondo no carga, se ven las luces. Encima, el velo negro al 38 %.
    readonly property int fillMode: {
        switch (backgroundFit) {
        case "fit": return Image.PreserveAspectFit;
        case "stretch": return Image.Stretch;
        case "center": return Image.Pad;
        default: return Image.PreserveAspectCrop;
        }
    }
    readonly property bool mediaReady: {
        if (backgroundImage === "") return false;
        if (backgroundKind === "animated") return gif.item !== null && gif.item.status === Image.Ready;
        if (backgroundKind === "video") return video.status === Loader.Ready;
        return wallpaper.status === Image.Ready;
    }

    Rectangle { anchors.fill: parent; color: root.base }
    Item {
        id: lights
        anchors.fill: parent
        clip: true
        visible: !root.mediaReady
        Repeater {
            model: lights.visible ? 5 : 0
            Rectangle {
                id: orb
                required property int index
                readonly property real size: 220 + index * 70
                width: size; height: size; radius: size / 2
                color: root.primary
                opacity: 0.07 + 0.015 * index
                property real phase: index * 1.3
                x: root.width * (0.15 + 0.17 * index) - size / 2 + Math.sin(phase) * 70
                y: root.height * (0.25 + 0.12 * ((index * 3) % 5)) - size / 2 + Math.cos(phase) * 60
                NumberAnimation on phase {
                    running: lights.visible && root.animate
                    loops: Animation.Infinite
                    from: orb.index * 1.3; to: orb.index * 1.3 + Math.PI * 2
                    duration: 14000 + orb.index * 3000
                }
            }
        }
    }
    Image {
        id: wallpaper
        anchors.fill: parent
        source: root.backgroundKind === "image" ? root.backgroundImage : ""
        fillMode: root.fillMode
        asynchronous: false
        visible: status === Image.Ready
    }
    // Un GIF: se anima solo.
    Loader {
        id: gif
        anchors.fill: parent
        active: root.backgroundKind === "animated" && root.backgroundImage !== ""
        sourceComponent: AnimatedImage {
            source: root.backgroundImage
            fillMode: root.fillMode
            playing: true
        }
    }
    // Un video: necesita QtMultimedia (qt6-multimedia). Si falta, solo falla este fondo y quedan las luces.
    Loader {
        id: video
        anchors.fill: parent
        active: root.backgroundKind === "video" && root.backgroundImage !== ""
        source: "WallpaperVideo.qml"
        onLoaded: { item.source = Qt.resolvedUrl(root.backgroundImage); item.fit = root.backgroundFit; }
    }
    Rectangle { anchors.fill: parent; color: Qt.rgba(0, 0, 0, 0.38) }

    // --- Lo de arriba (el artboard mide 860 de alto: en otra pantalla queda centrado) -------------
    Item {
        id: stage
        width: parent.width
        height: 860
        y: Math.max(0, Math.round((root.height - height) / 2))

        // El reloj y la fecha.
        Column {
            y: 70
            anchors.horizontalCenter: parent.horizontalCenter
            spacing: 4
            // La hora: 120 px, liviana, letter-spacing −2 y text-shadow 0 2px 12px negro al 35 %. Va en un
            // Canvas porque su sombra borrosa anda en cualquier backend (MultiEffect no dibuja sin GPU).
            Item {
                anchors.horizontalCenter: parent.horizontalCenter
                width: clockCanvas.textWidth
                height: 124
                FontMetrics { id: clockMetrics; font: clockCanvas.clockFont }
                // Dónde cae la línea de base si el texto va centrado en su línea de 124 (como en CSS).
                Text {
                    id: clockLine
                    visible: false
                    height: 124
                    verticalAlignment: Text.AlignVCenter
                    text: clockCanvas.text
                    font.family: root.family
                    font.pixelSize: 120
                    font.weight: root.weight(Font.Light)
                    font.styleName: root.style(Font.Light)
                    font.letterSpacing: -2
                    onImplicitWidthChanged: clockCanvas.requestPaint()
                }
                Canvas {
                    id: clockCanvas
                    readonly property string text: Qt.formatTime(now.date, "HH:mm")
                    readonly property font clockFont: Qt.font({ family: root.family, pixelSize: 120, weight: root.weight(Font.Light), styleName: root.style(Font.Light) })
                    readonly property real spacing: -2
                    // El ancho sale del Text de abajo (con el mismo espaciado): se recalcula solo cuando
                    // carga la letra, cosa que una cuenta con FontMetrics no hace.
                    readonly property real textWidth: Math.ceil(clockLine.implicitWidth)
                    x: -24
                    y: -24
                    width: parent.width + 48
                    height: parent.height + 48
                    onTextChanged: requestPaint()
                    onWidthChanged: requestPaint()
                    onHeightChanged: requestPaint()
                    onAvailableChanged: if (available) requestPaint()
                    onPaint: {
                        const ctx = getContext("2d");
                        ctx.reset();
                        ctx.clearRect(0, 0, width, height);
                        ctx.font = "300 120px \"" + root.family + "\", sans-serif";
                        ctx.fillStyle = root.wallpaperInk;
                        ctx.shadowColor = Qt.rgba(0, 0, 0, 0.35);
                        ctx.shadowBlur = 12;
                        ctx.shadowOffsetY = 2;
                        const base = 24 + clockLine.baselineOffset;
                        let x = 24;
                        for (const ch of text) {
                            ctx.fillText(ch, x, base);
                            x += clockMetrics.advanceWidth(ch) + spacing;
                        }
                    }
                }
                Accessible.role: Accessible.StaticText
                Accessible.name: clockCanvas.text
            }
            Text {
                anchors.horizontalCenter: parent.horizontalCenter
                text: {
                    const d = now.date;
                    const day = root.locale.standaloneDayName(d.getDay(), Locale.LongFormat);
                    return tr("greeter-date", {
                        weekday: day.charAt(0).toLocaleUpperCase() + day.slice(1),
                        day: d.getDate(),
                        month: root.locale.standaloneMonthName(d.getMonth(), Locale.LongFormat)
                    });
                }
                color: Qt.alpha(root.wallpaperInk, 0.88)
                font { family: root.family; pixelSize: 22 }
            }
            QtObject { id: now; property date date: new Date() }
            Timer { id: clockTimer; interval: 1000; running: true; repeat: true; onTriggered: now.date = new Date() }
        }

        // La tarjeta: 420 de ancho, radio 32, relleno 28 · 28 · 22 y 12 entre las partes.
        Item {
            id: cardBox
            y: 300
            x: Math.round((parent.width - width) / 2) + shakeX
            width: 420
            height: card.height
            property real shakeX: 0

            SequentialAnimation {
                id: shake
                NumberAnimation { target: cardBox; property: "shakeX"; to: -6; duration: 80; easing.type: Easing.InOutQuad }
                NumberAnimation { target: cardBox; property: "shakeX"; to: 6; duration: 160; easing.type: Easing.InOutQuad }
                NumberAnimation { target: cardBox; property: "shakeX"; to: 0; duration: 80; easing.type: Easing.InOutQuad }
            }

            SoftShadow {
                target: card
                cornerRadius: card.radius
                offsetY: 12
                blur: 40
                shadowColor: Qt.rgba(0, 0, 0, 0.45)
            }
            Rectangle {
                id: card
                width: parent.width
                height: column.implicitHeight + 28 + 22
                radius: 32
                color: Qt.alpha(root.surface, 0.94)

                Column {
                    id: column
                    x: 28
                    y: 28
                    width: parent.width - 56
                    spacing: 12

                    Initials {
                        anchors.horizontalCenter: parent.horizontalCenter
                        visible: root.user !== null
                        width: 96
                        height: 96
                        name: root.user ? root.user.full : ""
                        tintIndex: root.userIndex
                    }

                    Column {
                        anchors.horizontalCenter: parent.horizontalCenter
                        visible: root.user !== null
                        spacing: 2
                        Text {
                            anchors.horizontalCenter: parent.horizontalCenter
                            text: root.user ? root.user.full : ""
                            color: root.surfaceInk
                            font { family: root.family; pixelSize: 22; weight: root.weight(Font.Medium); styleName: root.style(Font.Medium) }
                            // El alto de línea «normal» del diseño (25 y 15 px): así todo cae donde en el artboard.
                            height: 25
                            verticalAlignment: Text.AlignVCenter
                        }
                        Text {
                            anchors.horizontalCenter: parent.horizontalCenter
                            text: root.user ? root.user.login : ""
                            color: root.surfaceVariantInk
                            font { family: root.family; pixelSize: 13 }
                            height: 15
                            verticalAlignment: Text.AlignVCenter
                        }
                    }

                    // Sin lista de usuarios (SDDM los puede esconder) se escribe el nombre: el artboard
                    // no lo muestra, pero sin esto no se podría entrar.
                    Rectangle {
                        visible: root.user === null
                        width: parent.width
                        height: 56
                        radius: 28
                        color: root.surfaceHighest
                        border { width: 2; color: root.primary }
                        TextInput {
                            id: typedUser
                            anchors { fill: parent; leftMargin: 22; rightMargin: 22 }  // borde 2 + relleno 20
                            verticalAlignment: TextInput.AlignVCenter
                            color: root.surfaceInk
                            font { family: root.family; pixelSize: 16 }
                            onAccepted: password.forceActiveFocus()
                            Accessible.name: tr("greeter-username")
                            Text {
                                visible: parent.text === ""
                                anchors.verticalCenter: parent.verticalCenter
                                text: tr("greeter-username")
                                color: Qt.alpha(root.surfaceInk, 0.54)
                                font: parent.font
                            }
                        }
                    }

                    HovButton {
                        id: switchUser
                        anchors.horizontalCenter: parent.horizontalCenter
                        visible: root.user !== null
                        height: 32
                        width: switchLabel.implicitWidth + 24
                        radius: 16
                        label: tr("greeter-switch-user")
                        Accessible.role: Accessible.ButtonMenu
                        onActivated: { root.usersOpen = !root.usersOpen; root.sessionsOpen = false; }
                        Text {
                            id: switchLabel
                            anchors.centerIn: parent
                            text: switchUser.label
                            color: root.bright(root.primary, switchUser.hovered)
                            font { family: root.family; pixelSize: 13; weight: root.weight(Font.Medium); styleName: root.style(Font.Medium) }
                        }
                    }

                    // La contraseña y el botón de entrar (4 px más abajo, el margin-top del diseño).
                    Item {
                        width: parent.width
                        height: 60
                        Rectangle {
                            id: field
                            y: 4
                            width: parent.width - 56 - 10
                            height: 56
                            radius: 28
                            color: root.surfaceHighest
                            border { width: 2; color: root.err !== "" ? root.error : root.primary }
                            TextInput {
                                id: password
                                anchors { fill: parent; leftMargin: 22; rightMargin: 22 }  // borde 2 + relleno 20
                                verticalAlignment: TextInput.AlignVCenter
                                echoMode: TextInput.Password
                                passwordCharacter: "•"
                                passwordMaskDelay: 0
                                clip: true
                                color: root.surfaceInk
                                font { family: root.family; pixelSize: 16 }
                                enabled: !root.busy
                                focus: true
                                Accessible.name: tr("greeter-password")
                                onAccepted: root.submit()
                                onTextChanged: if (text !== "" && root.err !== "") { root.err = ""; }
                                Keys.onEscapePressed: { text = ""; root.err = ""; }
                                Text {
                                    visible: parent.text === ""
                                    anchors.verticalCenter: parent.verticalCenter
                                    text: tr("greeter-password")
                                    color: Qt.alpha(root.surfaceInk, 0.54)
                                    font: parent.font
                                }
                            }
                        }
                        HovButton {
                            id: go
                            y: 4
                            anchors.right: parent.right
                            width: 56
                            height: 56
                            radius: 28
                            fill: root.primary
                            label: tr("greeter-login")
                            onActivated: root.submit()
                            StrokeIcon {
                                anchors.centerIn: parent
                                visible: !root.busy
                                size: 22
                                strokeWidth: 2.4
                                stroke: root.primaryInk
                                path: "M5 12h14M13 6l6 6-6 6"
                            }
                            StrokeIcon {
                                anchors.centerIn: parent
                                visible: root.busy
                                size: 22
                                strokeWidth: 2.6
                                stroke: root.primaryInk
                                path: "M12 3a9 9 0 1 1-9 9"
                                RotationAnimation on rotation {
                                    running: root.busy
                                    loops: Animation.Infinite
                                    from: 0; to: 360
                                    duration: 900
                                }
                            }
                        }
                    }

                    // El mensaje (error u «Iniciando…»): siempre ocupa su lugar (min-height 18).
                    Text {
                        width: parent.width
                        horizontalAlignment: Text.AlignHCenter
                        height: Math.max(18, implicitHeight)
                        text: root.err || root.ok
                        color: root.err !== "" ? root.error : root.surfaceVariantInk
                        font { family: root.family; pixelSize: 13 }
                        Accessible.role: Accessible.StaticText
                        Accessible.name: text
                    }

                    // La sesión: borde outline, radio 8, ícono de monitor y flecha.
                    HovButton {
                        id: sessionButton
                        anchors.horizontalCenter: parent.horizontalCenter
                        visible: sessions.count > 0
                        height: 32
                        width: sessionRow.implicitWidth + 20
                        radius: 8
                        border { width: 1; color: root.outline }
                        label: tr("greeter-sessions")
                        Accessible.role: Accessible.ButtonMenu
                        Accessible.description: root.sessionName
                        onActivated: { root.sessionsOpen = !root.sessionsOpen; root.usersOpen = false; }
                        Row {
                            id: sessionRow
                            anchors.centerIn: parent
                            spacing: 6
                            StrokeIcon {
                                anchors.verticalCenter: parent.verticalCenter
                                size: 16
                                stroke: root.bright(root.surfaceVariantInk, sessionButton.hovered)
                                path: "M3 4h18v12H3zM8 20h8M12 16v4"
                            }
                            Text {
                                anchors.verticalCenter: parent.verticalCenter
                                text: root.sessionName
                                color: root.bright(root.surfaceInk, sessionButton.hovered)
                                font { family: root.family; pixelSize: 13; weight: root.weight(Font.Medium); styleName: root.style(Font.Medium) }
                            }
                            StrokeIcon {
                                anchors.verticalCenter: parent.verticalCenter
                                size: 14
                                strokeWidth: 2.4
                                stroke: root.bright(root.surfaceVariantInk, sessionButton.hovered)
                                path: "M6 9l6 6 6-6"
                            }
                        }
                    }
                }
            }

            // Robotín sobre la tarjeta (opción `foodie`, apagada: no está en el artboard).
            Loader {
                active: root.showFoodie
                anchors.horizontalCenter: parent.horizontalCenter
                anchors.bottom: card.top
                anchors.bottomMargin: -4
                sourceComponent: Foodie {
                    width: 64
                    species: "robot"
                    foodieState: root.mood
                }
            }
        }

        // El menú de usuarios: 260 de ancho, arriba en y = 470.
        Item {
            visible: root.usersOpen
            y: 470
            x: Math.round((parent.width - width) / 2)
            width: 260
            height: usersMenu.height
            SoftShadow {
                target: usersMenu
                cornerRadius: usersMenu.radius
                offsetY: 6
                blur: 18
                shadowColor: Qt.rgba(0, 0, 0, 0.4)
            }
            Rectangle {
                id: usersMenu
                width: parent.width
                height: usersColumn.implicitHeight + 12
                radius: 16
                color: root.surface
                Accessible.role: Accessible.PopupMenu
                Accessible.name: tr("greeter-users")
                Column {
                    id: usersColumn
                    x: 6; y: 6
                    width: parent.width - 12
                    spacing: 2
                    Repeater {
                        model: users.count
                        HovButton {
                            id: userItem
                            required property int index
                            readonly property var entry: users.objectAt(index)
                            width: usersColumn.width
                            height: 52
                            radius: 12
                            fill: index === root.userIndex ? root.secondaryContainer : "transparent"
                            label: entry ? entry.full : ""
                            Accessible.role: Accessible.MenuItem
                            onActivated: {
                                root.userIndex = index;
                                root.usersOpen = false;
                                password.text = "";
                                root.err = "";
                                root.ok = "";
                                password.forceActiveFocus();
                            }
                            Row {
                                x: 12
                                anchors.verticalCenter: parent.verticalCenter
                                spacing: 12
                                Initials {
                                    width: 36
                                    height: 36
                                    fontSize: 14
                                    name: userItem.label
                                    tintIndex: userItem.index
                                }
                                Text {
                                    anchors.verticalCenter: parent.verticalCenter
                                    text: userItem.label
                                    color: root.bright(root.surfaceInk, userItem.hovered)
                                    font { family: root.family; pixelSize: 14 }
                                }
                            }
                        }
                    }
                }
            }
        }

        // El menú de sesiones: 220 de ancho, arriba en y = 650.
        Item {
            visible: root.sessionsOpen
            y: 650
            x: Math.round((parent.width - width) / 2)
            width: 220
            height: sessionsMenu.height
            SoftShadow {
                target: sessionsMenu
                cornerRadius: sessionsMenu.radius
                offsetY: 6
                blur: 18
                shadowColor: Qt.rgba(0, 0, 0, 0.4)
            }
            Rectangle {
                id: sessionsMenu
                width: parent.width
                height: sessionsColumn.implicitHeight + 12
                radius: 16
                color: root.surface
                Accessible.role: Accessible.PopupMenu
                Accessible.name: tr("greeter-sessions")
                Column {
                    id: sessionsColumn
                    x: 6; y: 6
                    width: parent.width - 12
                    spacing: 2
                    Repeater {
                        model: sessions.count
                        HovButton {
                            id: sessionItem
                            required property int index
                            readonly property var entry: sessions.objectAt(index)
                            readonly property bool checked: index === root.sessionIndex
                            width: sessionsColumn.width
                            height: 44
                            radius: 12
                            fill: checked ? root.secondaryContainer : "transparent"
                            label: entry ? entry.name : ""
                            Accessible.role: Accessible.RadioButton
                            Accessible.checked: checked
                            onActivated: { root.sessionIndex = index; root.sessionsOpen = false; }
                            Text {
                                x: 12
                                anchors.verticalCenter: parent.verticalCenter
                                text: sessionItem.label
                                color: root.bright(sessionItem.checked ? root.secondaryContainerInk : root.surfaceInk, sessionItem.hovered)
                                font { family: root.family; pixelSize: 14 }
                            }
                        }
                    }
                }
            }
        }
    }

    // --- Abajo: la máquina y los botones de energía ------------------------------------------------
    Item {
        anchors { left: parent.left; right: parent.right; bottom: parent.bottom; leftMargin: 24; rightMargin: 24; bottomMargin: 20 }
        height: 48
        Text {
            anchors { left: parent.left; right: powerRow.left; rightMargin: 10; verticalCenter: parent.verticalCenter }
            elide: Text.ElideRight
            // Sin nombre de máquina (el modo de prueba de SDDM no lo da) queda solo el tipo de sesión.
            readonly property string kind: root.session && root.session.type === 1 ? "X11" : "Wayland"   // i18n: no (nombres propios)
            text: sddm.hostName ? tr("greeter-host-session", { host: sddm.hostName, kind: kind }) : kind
            color: Qt.alpha(root.wallpaperInk, 0.85)
            font { family: root.family; pixelSize: 14 }
        }
        Row {
            id: powerRow
            anchors.right: parent.right
            spacing: 10
            Repeater {
                model: [
                    { id: "suspend", label: tr("greeter-suspend"), can: sddm.canSuspend,
                      icon: "M20 15A8 8 0 1 1 9 4a6 6 0 0 0 11 11z" },
                    { id: "reboot", label: tr("greeter-reboot"), can: sddm.canReboot,
                      icon: "M20 12a8 8 0 1 1-2.3-5.6M20 4v5h-5" },
                    { id: "poweroff", label: tr("greeter-poweroff"), can: sddm.canPowerOff,
                      icon: "M12 3v8M6.3 6.3a8 8 0 1 0 11.4 0" }
                ]
                HovButton {
                    id: powerButton
                    required property var modelData
                    readonly property bool armed: root.confirm === modelData.id
                    visible: modelData.can
                    width: 48
                    height: 48
                    radius: 24
                    fill: armed ? root.error : Qt.alpha(root.surface, 0.85)
                    label: armed ? tr("greeter-confirm", { action: modelData.label }) : modelData.label
                    onActivated: root.power(modelData.id)
                    StrokeIcon {
                        anchors.centerIn: parent
                        size: 20
                        stroke: root.bright(powerButton.armed ? root.errorInk : root.surfaceInk, powerButton.hovered)
                        path: powerButton.modelData.icon
                    }
                }
            }
        }
    }

    Component.onCompleted: { password.forceActiveFocus() }
}
