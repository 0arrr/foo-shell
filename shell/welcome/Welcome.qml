// La bienvenida de foo: una guía animada de pocas páginas que se muestra sola la primera vez que arranca
// la shell después de instalarla (y cuando se pide con `foo welcome`). Ver docs/welcome.md.
//
// Una tarjeta centrada, en el monitor enfocado, sobre un fondo atenuado con luces que flotan. Cada página
// cuenta una parte de foo (la barra, el lanzador, los ajustes, fondos y colores, los foodies) con un dibujo
// animado y las teclas que hacen falta. Con el teclado: → / Enter / Espacio avanzan, ← retrocede y Esc
// la cierra; con el mouse, los botones y los puntos de abajo.
//
// Solo dibuja: no habla con `food` más que para abrirse y cerrarse (el evento `welcome`). Que sea la
// primera vez lo decide shell.qml con `foo welcome check`.
import QtQuick
import Quickshell
import Quickshell.Wayland
import "../"
import "../foodies"

PanelWindow {
    id: win

    required property var foo
    required property var palette_
    // Un AgentClient. Robotín no lo usa (acá se le fija el estado a mano); queda por compatibilidad.
    property var agent: null

    // Se muestra en el monitor enfocado (o en el primero si todavía no se sabe cuál es).
    readonly property bool onThisScreen: foo.focusedOutputName === ""
        ? screen === Quickshell.screens[0] : foo.focusedOutputName === screen.name
    readonly property bool shown: foo.welcomeOpen && onThisScreen

    // Cuánto se ve (0 a 1): entra y sale animado. La ventana sigue visible mientras sale.
    property real reveal: shown ? 1 : 0
    Behavior on reveal {
        NumberAnimation { duration: Motion.welcomeMs * 2; easing.type: win.shown ? Motion.easeIn : Motion.easeOut; easing.bezierCurve: Motion.curve }
    }

    visible: shown || reveal > 0.001
    anchors { top: true; bottom: true; left: true; right: true }
    color: "transparent"
    exclusionMode: ExclusionMode.Ignore
    WlrLayershell.namespace: "foo-welcome"
    WlrLayershell.layer: WlrLayer.Overlay
    WlrLayershell.keyboardFocus: shown ? WlrKeyboardFocus.Exclusive : WlrKeyboardFocus.None

    // En vidrio (`theme.style`), niri desenfoca lo que queda detrás del panel.
    BackgroundEffect.blurRegion: Region {
        item: Style.glass ? card : null
        radius: card.radius
    }


    // --- Las páginas -------------------------------------------------------------------------------
    // `art` es el dibujo (un componente de más abajo); `keys` las teclas a mostrar; `mood` el estado de
    // Robotín (uno de los 13 de los foodies, ver foodies/FoodieDraw.js).
    readonly property var pages: [
        { art: "hello", mood: "hello",
          title: Tr.t("welcome-hello-title"),
          text: Tr.t("welcome-hello-text"),
          keys: [] },
        { art: "bar", mood: "thinking",
          title: Tr.t("welcome-bar-title"),
          text: Tr.t("welcome-bar-text"),
          keys: [] },
        { art: "launcher", mood: "reading",
          title: Tr.t("welcome-launcher-title"),
          text: Tr.t("welcome-launcher-text"),
          keys: ["Mod", "Space"] },
        { art: "settings", mood: "building",
          title: Tr.t("welcome-settings-title"),
          text: Tr.t("welcome-settings-text"),
          keys: ["Mod", "H"] },
        { art: "colors", mood: "idle",
          title: Tr.t("welcome-colors-title"),
          text: Tr.t("welcome-colors-text"),
          keys: ["Mod", "W"] },
        { art: "agents", mood: "running",
          title: Tr.t("welcome-agents-title"),
          text: Tr.t("welcome-agents-text"),
          keys: ["foo", "--json"] },
        { art: "done", mood: "done",
          title: Tr.t("welcome-done-title"),
          text: Tr.t("welcome-done-text"),
          keys: [] }
    ]

    property int page: 0
    // La que se está dibujando: va un paso atrás de `page` mientras la anterior se desvanece.
    property int drawn: 0
    property int direction: 1
    readonly property int last: pages.length - 1

    function go(to) {
        const target = Math.max(0, Math.min(last, to));
        if (target === page) return;
        direction = target > page ? 1 : -1;
        page = target;
        pageChange.restart();
    }
    function next() { if (page >= last) close(); else go(page + 1); }
    function back() { go(page - 1); }
    function close() { foo.closeWelcome(); }

    // Al abrirse siempre empieza por la primera página.
    onShownChanged: if (shown) { page = 0; drawn = 0; body.opacity = 1; body.shift = 0; }

    // El cambio de página: la actual sale hacia un lado y la nueva entra desde el otro.
    SequentialAnimation {
        id: pageChange
        ParallelAnimation {
            NumberAnimation { target: body; property: "opacity"; to: 0; duration: Motion.welcomeMs * 0.6; easing.type: Easing.InCubic }
            NumberAnimation { target: body; property: "shift"; to: -win.direction * 36; duration: Motion.welcomeMs * 0.6; easing.type: Easing.InCubic }
        }
        ScriptAction { script: { win.drawn = win.page; body.shift = win.direction * 36; } }
        ParallelAnimation {
            NumberAnimation { target: body; property: "opacity"; to: 1; duration: Motion.welcomeMs * 1.4; easing.type: Easing.OutCubic }
            NumberAnimation { target: body; property: "shift"; to: 0; duration: Motion.welcomeMs * 1.4; easing.type: Easing.OutCubic }
        }
    }

    // --- El fondo ----------------------------------------------------------------------------------
    Rectangle {
        // Derecha a izquierda: los anclajes y las filas de adentro se espejan solos (el
        // atributo no anda en la ventana, solo en Items).
        LayoutMirroring.enabled: Tr.rtl
        LayoutMirroring.childrenInherit: true
        anchors.fill: parent
        color: win.palette_.base
        opacity: 0.82 * win.reveal
        MouseArea { anchors.fill: parent; enabled: win.shown; onClicked: {} }
    }

    // Luces que flotan despacio detrás de la tarjeta.
    Item {
        // Derecha a izquierda: los anclajes y las filas de adentro se espejan solos (el
        // atributo no anda en la ventana, solo en Items).
        LayoutMirroring.enabled: Tr.rtl
        LayoutMirroring.childrenInherit: true
        anchors.fill: parent
        opacity: win.reveal
        clip: true
        Repeater {
            model: 5
            Rectangle {
                id: orb
                required property int index
                readonly property real size: 220 + index * 70
                width: size; height: size; radius: size / 2
                color: win.palette_.accent
                opacity: 0.07 + 0.015 * index
                property real phase: index * 1.3
                x: win.width * (0.15 + 0.17 * index) - size / 2 + Math.sin(phase) * 70
                y: win.height * (0.25 + 0.12 * ((index * 3) % 5)) - size / 2 + Math.cos(phase) * 60
                NumberAnimation on phase {
                    running: win.visible && Motion.enabled
                    loops: Animation.Infinite
                    from: orb.index * 1.3; to: orb.index * 1.3 + Math.PI * 2
                    duration: 14000 + orb.index * 3000
                }
            }
        }
    }

    // --- La tarjeta --------------------------------------------------------------------------------
    Rectangle {
        // Derecha a izquierda: los anclajes y las filas de adentro se espejan solos (el
        // atributo no anda en la ventana, solo en Items).
        LayoutMirroring.enabled: Tr.rtl
        LayoutMirroring.childrenInherit: true
        id: card
        // El borde y la sombra del estilo (`theme.style`, Style.qml).
        StyleEdge { c: win.palette_ }
        StyleShadow { c: win.palette_; fill: win.palette_.surface }
        width: Math.min(760, win.width - 48)
        height: Math.min(500, win.height - 48)
        anchors.centerIn: parent
        radius: Style.r(22)
        color: Style.pixel ? "transparent" : (win.palette_.surface)
        border { width: Style.pixel ? 0 : 1; color: Qt.alpha(win.palette_.accent, 0.35) }
        opacity: win.reveal
        scale: Motion.from + (1 - Motion.from) * win.reveal
        transform: Translate { y: (1 - win.reveal) * 14 }

        Item {
            id: keyboard
            anchors.fill: parent
            focus: true
            Connections {
                target: win
                function onShownChanged() { if (win.shown) keyboard.forceActiveFocus(); }
            }
            Keys.onPressed: event => {
                if (event.key === Qt.Key_Right || event.key === Qt.Key_Return || event.key === Qt.Key_Enter
                    || event.key === Qt.Key_Space) win.next();
                else if (event.key === Qt.Key_Left || event.key === Qt.Key_Backspace) win.back();
                else if (event.key === Qt.Key_Escape) win.close();
                else return;
                event.accepted = true;
            }
        }

        // La página: dibujo, título, texto y teclas.
        Item {
            id: body
            property real shift: 0
            anchors { left: parent.left; right: parent.right; top: parent.top; bottom: footer.top }
            anchors.margins: 28
            transform: Translate { x: body.shift }

            readonly property var current: win.pages[win.drawn]

            // El dibujo de la página.
            Item {
                id: stage
                anchors { top: parent.top; left: parent.left; right: parent.right }
                height: parent.height * 0.5

                Loader {
                    anchors.centerIn: parent
                    sourceComponent: ({
                        hello: helloArt, bar: barArt, launcher: launcherArt, settings: settingsArt,
                        colors: colorsArt, agents: agentsArt, done: doneArt
                    })[body.current.art]
                }
            }

            Column {
                anchors { top: stage.bottom; left: parent.left; right: parent.right; topMargin: 6 }
                spacing: 10

                Text {
                    width: parent.width
                    horizontalAlignment: Text.AlignHCenter
                    text: body.current.title
                    color: win.palette_.text
                    font { family: Fonts.face(26); pixelSize: 26; bold: Fonts.strong(26); styleName: Fonts.strongStyle(26); features: Fonts.features(26) }
                    wrapMode: Text.WordWrap
                }
                Text {
                    width: parent.width
                    horizontalAlignment: Text.AlignHCenter
                    text: body.current.text
                    color: win.palette_.dim
                    font { family: Fonts.family; pixelSize: 14 }
                    lineHeight: 1.25
                    wrapMode: Text.WordWrap
                }
                // Las teclas, como botones de teclado que se hunden de a uno.
                Row {
                    spacing: 8
                    visible: body.current.keys.length > 0
                    layoutDirection: Qt.LeftToRight
                    x: (parent.width - width) / 2
                    Repeater {
                        model: body.current.keys
                        Rectangle {
                            id: cap
                            required property string modelData
                            required property int index
                            width: capText.implicitWidth + 28; height: 34; radius: Style.r(8)
                            color: Qt.alpha(win.palette_.accent, 0.12 + 0.2 * press)
                            border { width: 1; color: win.palette_.accent }
                            property real press: 0
                            transform: Translate { y: cap.press * 2 }
                            SequentialAnimation on press {
                                running: win.shown && Motion.enabled
                                loops: Animation.Infinite
                                PauseAnimation { duration: cap.index * 260 }
                                NumberAnimation { to: 1; duration: 140 }
                                NumberAnimation { to: 0; duration: 260 }
                                PauseAnimation { duration: 1700 - cap.index * 260 }
                            }
                            Text {
                                id: capText
                                anchors.centerIn: parent
                                text: cap.modelData
                                color: win.palette_.text
                                font { family: Fonts.family; pixelSize: 14; bold: true }
                            }
                        }
                    }
                }
            }
        }

        // Los puntos y los botones.
        Item {
            id: footer
            anchors { left: parent.left; right: parent.right; bottom: parent.bottom; margins: 22 }
            height: 40

            Text {
                anchors { left: parent.left; verticalCenter: parent.verticalCenter }
                visible: win.page < win.last
                text: Tr.t("welcome-skip")
                color: skipArea.containsMouse ? win.palette_.text : win.palette_.dim
                font { family: Fonts.family; pixelSize: 13 }
                MouseArea { id: skipArea; anchors.fill: parent; anchors.margins: -8; hoverEnabled: true; onClicked: win.close() }
            }

            Row {
                anchors.centerIn: parent
                spacing: 8
                Repeater {
                    model: win.pages.length
                    Rectangle {
                        required property int index
                        readonly property bool active: index === win.page
                        width: active ? 26 : 8; height: 8; radius: Style.r(4)
                        color: active ? win.palette_.accent : Qt.alpha(win.palette_.dim, 0.5)
                        Behavior on width { NumberAnimation { duration: Motion.fast * 2; easing.type: Easing.OutCubic } }
                        Behavior on color { ColorAnimation { duration: Motion.fast } }
                        MouseArea { anchors.fill: parent; anchors.margins: -5; onClicked: win.go(parent.index) }
                    }
                }
            }

            Row {
                anchors { right: parent.right; verticalCenter: parent.verticalCenter }
                spacing: 10
                Rectangle {
                    visible: win.page > 0
                    width: 40; height: 36; radius: Style.r(18)
                    color: backArea.containsMouse ? Qt.alpha(win.palette_.accent, 0.2) : "transparent"
                    border { width: 1; color: Qt.alpha(win.palette_.accent, 0.5) }
                    Text { anchors.centerIn: parent; text: "←"; color: win.palette_.text; font { family: Fonts.family; pixelSize: 16 } }
                    MouseArea { id: backArea; anchors.fill: parent; hoverEnabled: true; onClicked: win.back() }
                }
                Rectangle {
                    width: nextText.implicitWidth + 40; height: 36; radius: Style.r(18)
                    color: win.palette_.accent
                    opacity: nextArea.containsMouse ? 0.85 : 1
                    Text {
                        id: nextText
                        anchors.centerIn: parent
                        text: win.page >= win.last ? Tr.t("welcome-start") : Tr.t("common-next")
                        color: win.palette_.base
                        font { family: Fonts.family; pixelSize: 14; bold: true }
                    }
                    MouseArea { id: nextArea; anchors.fill: parent; hoverEnabled: true; onClicked: win.next() }
                }
            }
        }
    }

    // --- Los dibujos de cada página ----------------------------------------------------------------

    // El nombre con una ola de letras y Robotín al lado.
    Component {
        id: helloArt
        Row {
            spacing: 22
            Foodie {
                anchors.verticalCenter: parent.verticalCenter
                width: 128
                species: "robot"
                foodieState: win.pages[win.drawn].mood
                running: win.visible && Motion.enabled
            }
            Row {
                anchors.verticalCenter: parent.verticalCenter
                Repeater {
                    model: ["f", "o", "o"]   // i18n: no (el nombre)
                    Text {
                        id: letter
                        required property string modelData
                        required property int index
                        text: modelData
                        color: win.palette_.accent
                        font { family: Fonts.face(96); pixelSize: 96; bold: Fonts.strong(96); styleName: Fonts.strongStyle(96); features: Fonts.features(96) }
                        property real wave: 0
                        transform: Translate { y: Math.sin(letter.wave + letter.index * 1.1) * 8 }
                        NumberAnimation on wave {
                            running: win.visible && Motion.enabled
                            loops: Animation.Infinite
                            from: 0; to: Math.PI * 2; duration: 2600
                        }
                    }
                }
            }
        }
    }

    // Una barra de mentira: las pastillas se iluminan una tras otra.
    Component {
        id: barArt
        Rectangle {
            id: mock
            width: 520; height: 54; radius: Style.r(27)
            color: win.palette_.base
            border { width: 1; color: Qt.alpha(win.palette_.accent, 0.4) }
            property int lit: 0
            Timer {
                interval: 520; repeat: true; running: win.visible
                onTriggered: mock.lit = (mock.lit + 1) % 8
            }
            Row {
                anchors { left: parent.left; leftMargin: 14; verticalCenter: parent.verticalCenter }
                spacing: 8
                Repeater {
                    model: [38, 26, 26, 26]
                    Rectangle {
                        required property int modelData
                        required property int index
                        width: modelData; height: 26; radius: Style.r(13)
                        color: mock.lit === index ? win.palette_.accent : Qt.alpha(win.palette_.accent, 0.18)
                        Behavior on color { ColorAnimation { duration: Motion.normal } }
                    }
                }
            }
            Rectangle {
                anchors.centerIn: parent
                width: 90; height: 26; radius: Style.r(13)
                color: mock.lit === 4 ? win.palette_.accent : Qt.alpha(win.palette_.accent, 0.18)
                Behavior on color { ColorAnimation { duration: Motion.normal } }
                Text { anchors.centerIn: parent; text: "12:30"; color: mock.lit === 4 ? win.palette_.base : win.palette_.text; font { family: Fonts.family; pixelSize: 13 } }
            }
            Row {
                anchors { right: parent.right; rightMargin: 14; verticalCenter: parent.verticalCenter }
                spacing: 8
                Repeater {
                    model: [26, 26, 38]
                    Rectangle {
                        required property int modelData
                        required property int index
                        width: modelData; height: 26; radius: Style.r(13)
                        color: mock.lit === index + 5 ? win.palette_.accent : Qt.alpha(win.palette_.accent, 0.18)
                        Behavior on color { ColorAnimation { duration: Motion.normal } }
                    }
                }
            }
        }
    }

    // Un lanzador de mentira que «escribe» una búsqueda y muestra resultados.
    Component {
        id: launcherArt
        Rectangle {
            id: mock
            width: 420; height: 150; radius: Style.r(14)
            color: win.palette_.base
            border { width: 1; color: Qt.alpha(win.palette_.accent, 0.4) }
            readonly property string query: "firefox"
            property int typed: 0
            SequentialAnimation on typed {
                running: win.visible && Motion.enabled
                loops: Animation.Infinite
                NumberAnimation { from: 0; to: 7; duration: 1100 }
                PauseAnimation { duration: 1800 }
                NumberAnimation { to: 0; duration: 200 }
                PauseAnimation { duration: 400 }
            }
            Row {
                x: 20; y: 16
                spacing: 8
                Icon {
                    anchors.verticalCenter: parent.verticalCenter
                    name: "search"
                    size: 18
                    color: win.palette_.text
                }
                Text {
                    anchors.verticalCenter: parent.verticalCenter
                    text: mock.query.substring(0, mock.typed) + (mock.typed < 7 ? "▏" : "")
                    color: win.palette_.text
                    font { family: Fonts.family; pixelSize: 17 }
                }
            }
            Column {
                x: 20; y: 56; spacing: 8
                Repeater {
                    model: 3
                    Rectangle {
                        required property int index
                        width: 380; height: 24; radius: Style.r(8)
                        opacity: mock.typed >= 3 ? 1 : 0.0
                        color: index === 0 ? Qt.alpha(win.palette_.accent, 0.35) : Qt.alpha(win.palette_.dim, 0.15)
                        Behavior on opacity { NumberAnimation { duration: Motion.normal } }
                    }
                }
            }
        }
    }

    // La ventana de ajustes: una lista con un interruptor que se prende y se apaga.
    Component {
        id: settingsArt
        Rectangle {
            width: 420; height: 150; radius: Style.r(14)
            color: win.palette_.base
            border { width: 1; color: Qt.alpha(win.palette_.accent, 0.4) }
            Column {
                anchors.fill: parent; anchors.margins: 20; spacing: 14
                Repeater {
                    model: 3
                    Item {
                        id: row
                        required property int index
                        width: parent.width; height: 24
                        property bool on: false
                        Timer {
                            interval: 1400 + row.index * 450; repeat: true; running: win.visible
                            onTriggered: row.on = !row.on
                        }
                        Rectangle { width: 150 + row.index * 40; height: 10; radius: Style.r(5); anchors.verticalCenter: parent.verticalCenter; color: Qt.alpha(win.palette_.dim, 0.35) }
                        Rectangle {
                            width: 44; height: 24; radius: Style.r(12); anchors.right: parent.right
                            color: row.on ? win.palette_.accent : Qt.alpha(win.palette_.dim, 0.3)
                            Behavior on color { ColorAnimation { duration: Motion.normal } }
                            Rectangle {
                                width: 18; height: 18; radius: Style.r(9); y: 3
                                x: row.on ? 23 : 3
                                color: win.palette_.text
                                Behavior on x { NumberAnimation { duration: Motion.normal; easing.type: Easing.OutCubic } }
                            }
                        }
                    }
                }
            }
        }
    }

    // Cuatro muestras de color que se van pasando el acento, como al cambiar de fondo.
    Component {
        id: colorsArt
        Row {
            id: swatches
            spacing: 14
            property int lit: 0
            Timer { interval: 700; repeat: true; running: win.visible; onTriggered: swatches.lit = (swatches.lit + 1) % 4 }
            Repeater {
                model: ["#e06c75", "#e5c07b", "#56b6c2", "#c678dd"]
                Rectangle {
                    required property string modelData
                    required property int index
                    width: 78; height: 100; radius: Style.r(14)
                    color: modelData
                    scale: swatches.lit === index ? 1.12 : 1
                    opacity: swatches.lit === index ? 1 : 0.55
                    Behavior on scale { NumberAnimation { duration: Motion.normal; easing.type: Easing.OutBack } }
                    Behavior on opacity { NumberAnimation { duration: Motion.normal } }
                }
            }
        }
    }

    // Robotín trabajando y una línea de terminal que escribe un comando.
    Component {
        id: agentsArt
        Row {
            spacing: 26
            Foodie {
                anchors.verticalCenter: parent.verticalCenter
                width: 128
                species: "robot"
                foodieState: win.pages[win.drawn].mood
                running: win.visible && Motion.enabled
            }
            Rectangle {
                id: term
                anchors.verticalCenter: parent.verticalCenter
                width: 300; height: 92; radius: Style.r(10)
                color: win.palette_.base
                border { width: 1; color: Qt.alpha(win.palette_.accent, 0.4) }
                readonly property string command: "$ foo agent status"
                property int typed: 0
                SequentialAnimation on typed {
                    running: win.visible && Motion.enabled
                    loops: Animation.Infinite
                    NumberAnimation { from: 0; to: 17; duration: 1200 }
                    PauseAnimation { duration: 2200 }
                    NumberAnimation { to: 0; duration: 150 }
                    PauseAnimation { duration: 300 }
                }
                Text {
                    x: 16; y: 14
                    text: term.command.substring(0, term.typed)
                    color: win.palette_.text
                    font { family: Fonts.family; pixelSize: 15 }
                }
                Text {
                    x: 16; y: 44
                    opacity: term.typed >= 17 ? 1 : 0
                    Behavior on opacity { NumberAnimation { duration: Motion.normal } }
                    text: "building  claude  Bash"   // i18n: no (salida de `foo agent status`, no se traduce)
                    color: win.palette_.accent
                    font { family: Fonts.family; pixelSize: 15 }
                }
            }
        }
    }

    // El cierre: Robotín contento y confeti de cuadraditos que suben.
    Component {
        id: doneArt
        Item {
            width: 320; height: 130
            Foodie {
                anchors.centerIn: parent
                width: 128
                species: "robot"
                foodieState: win.pages[win.drawn].mood
                running: win.visible && Motion.enabled
            }
            Repeater {
                model: 14
                Rectangle {
                    id: bit
                    required property int index
                    width: 7; height: 7; radius: Style.r(2)
                    color: ["#e06c75", "#e5c07b", "#56b6c2", "#c678dd", win.palette_.accent][index % 5]
                    x: 20 + (index * 53) % 280
                    property real t: 0
                    y: 120 - t * 140
                    opacity: 1 - t
                    rotation: t * 220 * (index % 2 ? 1 : -1)
                    SequentialAnimation on t {
                        running: win.visible && Motion.enabled
                        loops: Animation.Infinite
                        PauseAnimation { duration: (bit.index * 137) % 1200 }
                        NumberAnimation { from: 0; to: 1; duration: 1800; easing.type: Easing.OutQuad }
                    }
                }
            }
        }
    }
}
