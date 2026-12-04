// El contenido de la barra del diseño (la ventana es TopBar.qml): el artboard «Topbar.dc.html» del canvas, copiado medida por medida
// (docs/adr/0009-identical-to-design.md).
//
// Arriba de todo, sin franja (`bar.style` modular) o con una franja de fondo (solid). Dos formas
// (`bar.island`):
//  - partida: a la izquierda, el launcher, los workspaces como puntos y la música; en el centro, el
//    notch con la fecha y la hora; a la derecha, la bandeja, CPU/RAM/TEMP, teclado, Wi-Fi,
//    Bluetooth y volumen, el botón que cambia de forma y el de energía.
//  - isla: todo eso adentro del notch.
// Al pasar el mouse por el notch muestra la fecha larga; un clic en la hora, la música, el CPU, el
// Wi-Fi, el Bluetooth o el volumen lo despliega con su panel. Esc o un clic afuera lo pliega.
//
// Solo dibuja: los datos salen de food (FooClient, MediaClient, StatsClient) y las acciones van por
// `foo`. Lo que no hay (una música que no suena, la temperatura, el clima) no se muestra.
//
// En otro borde (`bar.position`, docs/adr/0037-bar-toggle-and-edges.md), el artboard no dice cómo se
// ve: abajo es la misma barra espejada (el notch y los paneles se abren hacia arriba); a un costado,
// las cápsulas van una debajo de la otra, solo con íconos (la hora en dos renglones) y el notch, en el
// medio del costado, abre los paneles hacia el centro de la pantalla.
import QtQuick
import QtQuick.Effects
import "../"
import "../foodies"
import "../notifications"

Item {
    id: bar

    // El nombre del monitor (para quedarse con sus workspaces).
    property string screenName: ""
    // La bandeja del sistema (TrayItems), que la ventana le pasa armada; sin ella no hay bandeja.
    property Component trayComponent: null

    required property var foo
    required property var theme
    property var media: null
    property var stats: null
    // Las notificaciones (NotifyClient), para la campana y el centro; sin él no hay campana.
    property var notify: null
    // La campana del artboard «NotifyOSD» va primera a la derecha, pero solo si hay algo guardado, con
    // «no molestar» o con el centro abierto: sin notificaciones, la barra queda como el artboard «Topbar».
    readonly property bool showBell: notify !== null && ((notify.items || []).length > 0 || notify.dnd === true || panel === "notif")
    Connections {
        target: bar.notify
        ignoreUnknownSignals: true
        // `foo notify center open|close|toggle`.
        function onCenterRequested(action) {
            if (action === "open") bar.panel = "notif";
            else if (action === "close") { if (bar.panel === "notif") bar.panel = ""; }
            else bar.open("notif");
        }
    }

    // Los agentes de código (AgentClient), para los mini-foodies del notch; sin él no hay foodies.
    property var agent: null

    readonly property var c: theme.colors
    // Las cápsulas que se ven (para el desenfoque del vidrio, TopBar.qml).
    property var capsules: []
    function track(item, on) {
        const rest = capsules.filter(x => x !== item);
        capsules = on ? rest.concat([item]) : rest;
    }
    readonly property alias notchBodyItem: notchBody
    readonly property alias notchEdgeItem: notchEdgeHalf
    readonly property alias panelCardItem: panelCard
    readonly property var barConfig: foo.config && foo.config.bar ? foo.config.bar : ({})
    readonly property bool solid: barConfig.style === "solid"
    readonly property bool island: barConfig.island === true
    // `bar.notch` apagado (solo en la barra partida): el centro va en cápsulas como los costados y los
    // paneles bajan en una tarjeta suelta.
    readonly property bool notchOn: island || barConfig.notch !== false
    // `bar.modules`: qué módulo va en cada lado; los de un grupo comparten cápsula (página Barra de Ajustes).
    readonly property var modules: barConfig.modules || ({
        left: [["launcher"], ["workspaces"], ["media"]],
        center: [["clock", "weather"]],
        right: [["tray"], ["sysmon"], ["keyboard", "network", "bluetooth", "volume", "battery"], ["layout", "power"]]
    })
    // `bar.styles`: el diseño de cada módulo.
    readonly property var styles: Object.assign({ workspaces: "pills", clock: "classic", media: "classic", sysmon: "text",
        network: "both", volume: "both" }, barConfig.styles || {})
    // `bar.height` (28 a 56): el alto de la fila del notch; las cápsulas miden 8 menos y la franja 4 más.
    readonly property int barH: Math.max(28, Math.min(56, barConfig.height || 40))
    readonly property int pillH: barH - 8
    readonly property int stripH: barH + 4
    readonly property int notchBtnH: barH - 12
    // El borde (lo pone la ventana): `top`, `bottom`, `left` o `right`. Las medidas de arriba valen igual
    // a un costado, pero del otro eje: `barH` es el ancho del notch y `pillH` el de las cápsulas.
    property string edge: "top"
    readonly property bool vertical: edge === "left" || edge === "right"
    // La barra va al final de la ventana (abajo o a la derecha), no al principio.
    readonly property bool atEnd: edge === "bottom" || edge === "right"
    // Dónde empieza, en el eje que cruza la barra, algo de `size` centrado en la franja.
    function cross(size) {
        const along = (stripH - size) / 2;
        return atEnd ? (vertical ? everything.width : everything.height) - stripH + along : along;
    }
    // Oscuro o claro: el notch del diseño queda oscuro también en el tema claro.
    readonly property bool dark: c.base.hslLightness < 0.4

    // Los colores del notch (palette().notch del artboard).
    function tint(base, over, amount) { return Qt.tint(base, Qt.rgba(over.r, over.g, over.b, amount)); }
    readonly property color notch: dark ? c.surfaceContainerLowest : tint(c.onSurface, c.surfaceContainerHighest, 0.12)
    readonly property color notchText: dark ? c.onSurface : c.surfaceContainerHighest
    readonly property color notchTextVariant: dark ? c.onSurfaceVariant : c.outlineVariant
    readonly property color notchRaised: dark ? c.surfaceContainer : tint(notch, notchText, 0.06)
    readonly property color notchTrack: dark ? c.surfaceContainerHighest : tint(notch, notchText, 0.12)
    readonly property color notchActive: tint(notch, c.primary, dark ? 0.19 : 0.12)
    readonly property color pill: solid ? "transparent" : c.surfaceContainerHigh

    // Los mini-foodies (artboard «Mascotas de IA»): en el notch, a 18 px de lo del centro, solo si hay
    // agentes (el artboard «Topbar», sin agentes, no los muestra). `foodies.bar` los apaga.
    readonly property var foodiesConfig: foo.config && foo.config.foodies ? foo.config.foodies : ({})
    readonly property var agents: agent ? agent.agents : []
    readonly property bool showFoodies: foodiesConfig.enabled !== false && foodiesConfig.bar !== false && agents.length > 0

    // Qué panel está abierto: "cal", "media", "wifi", "bt", "vol", "sys", "agents", "notif" o "".
    property string panel: ""
    function open(id) { panel = panel === id ? "" : id; }
    property bool hover: false

    // Solo los workspaces de este monitor.
    readonly property var workspaces: foo.snapshot.workspaces.filter(w => !w.output || bar.screenName === "" || w.output === bar.screenName)
    readonly property var player: media && media.available ? media.current : null
    readonly property bool playing: player !== null && player.state === "playing"
    readonly property var net: foo.system.network
    readonly property var wifiLink: net.active && net.active.kind === "wifi" ? net.active : null
    readonly property var audio: foo.system.audio
    readonly property var bt: foo.system.bluetooth
    readonly property string keyboard: foo.snapshot.keyboard ? (foo.snapshot.keyboard.short || "") : ""

    property date now: new Date()
    Timer { interval: 1000; running: true; repeat: true; onTriggered: bar.now = new Date() }
    // El clima (Open-Meteo, `foo weather`): null si está apagado o todavía no llegó.
    readonly property var weather: foo.system && foo.system.weather && foo.system.weather.available ? foo.system.weather : null
    function weatherIcon(icon) {
        switch (icon) {
        case "clear": return "weather-clear";
        case "partly": return "weather-partly";
        case "fog": return "weather-fog";
        case "drizzle": case "rain": return "weather-rain";
        case "snow": return "weather-snow";
        case "storm": return "weather-storm";
        }
        return "cloud";
    }
    function degrees(t) { return Tr.t("topbar-weather-degrees", { temp: Math.round(t) }); }

    // «lun 30 nov» (sin los puntos de las abreviaturas).
    readonly property string shortDate: Tr.locale.toString(now, "ddd d MMM").replace(/\./g, "")

    // Lo que se ve, para la máscara de la ventana (TopBar.qml).
    readonly property alias stripItem: stripBg
    readonly property alias leftItem: leftGroup
    readonly property alias rightItem: rightGroup
    readonly property alias notchItem: notchBox

    Item {
        id: everything
        anchors.fill: parent
        focus: true
        Keys.onEscapePressed: bar.panel = ""
        LayoutMirroring.enabled: Tr.rtl
        LayoutMirroring.childrenInherit: true

        MouseArea {
            anchors.fill: parent
            enabled: bar.panel !== ""
            onClicked: bar.panel = ""
        }

        // La franja de la barra sólida, contra el borde.
        Rectangle {
            id: stripBg
            visible: bar.solid && !bar.island
            x: bar.edge === "right" ? parent.width - bar.stripH : 0
            y: bar.edge === "bottom" ? parent.height - bar.stripH : 0
            width: bar.vertical ? bar.stripH : parent.width
            height: bar.vertical ? parent.height : bar.stripH
            color: bar.c.surfaceContainer
        }

        // --- Piezas ---

        // Un botón redondo con un ícono.
        component RoundButton: Rectangle {
            id: rb
            transform: Translate { x: Style.press(rbArea.pressed); y: Style.press(rbArea.pressed) }   // pixel art: se hunde al apretar
            property string icon: ""
            property real iconSize: 16
            property real stroke: 2.2
            property color fg: bar.c.onSurface
            property string label: ""
            signal clicked()
            implicitWidth: 32
            implicitHeight: 32
            radius: Style.r(height / 2)
            // Pixel art: los rellenos (launcher, apagado…) con borde de 2 px y sombra de 2 que se va al
            // apretar (artboard TopbarPixel).
            border.width: Style.pixel && rb.color.a > 0 ? Style.edgeWidth : 0
            border.color: bar.c.outline
            StyleShadow { c: bar.c; visible: Style.pixel && rb.color.a > 0; step: 0; offset: rbArea.pressed ? 0 : Style.smallShadow }
            Accessible.role: Accessible.Button
            Accessible.name: label
            Icon { anchors.centerIn: parent; name: rb.icon; size: rb.iconSize; color: rb.fg; strokeWidth: rb.stroke }
            HoverLayer { target: rb }
            MouseArea { id: rbArea; anchors.fill: parent; cursorShape: Qt.PointingHandCursor; onClicked: rb.clicked() }
        }

        // El brillo al pasar el mouse (`.mod:hover { filter: brightness(1.2) }`).
        component HoverLayer: Rectangle {
            required property Item target
            anchors.fill: parent
            radius: parent.radius
            color: "white"
            opacity: hh.hovered ? 0.08 : 0
            Behavior on opacity { NumberAnimation { duration: Motion.enabled ? Motion.cap(150) : 0 } }
            HoverHandler { id: hh; cursorShape: Qt.PointingHandCursor }
        }

        // Un texto de la barra.
        component Label: Text {
            id: lbl
            property int size: 12
            property int weight: Font.Normal
            property real letterSpacing: 0
            font { family: Fonts.face(lbl.size); pixelSize: lbl.size; weight: Fonts.weight(lbl.weight, lbl.size); styleName: Fonts.style(lbl.weight, lbl.size); letterSpacing: lbl.letterSpacing; features: Fonts.features(lbl.size) }
            color: bar.c.onSurface
        }

        // CPU 12%: la sigla chica y el número.
        component Stat: Row {
            property string tag: ""
            property string value: ""
            property color tagColor: bar.c.onSurfaceVariant
            property color valueColor: bar.c.onSurface
            spacing: 4
            Label { anchors.baseline: v.baseline; text: parent.tag; size: 10; weight: Font.Bold; color: parent.tagColor }
            Label { id: v; text: parent.value; size: 12; weight: Font.Medium; color: parent.valueColor }
        }

        // Los workspaces (`bar.styles.workspaces`): píldoras (el activo se estira), puntos o números. A un
        // costado, uno debajo del otro (el activo se estira hacia abajo).
        //
        // Al cambiar de workspace se anima según `animations.workspace` (Motion.workspace):
        //  - slide: la pastilla de color (`marker`) viaja hasta el nuevo estirándose: el borde que va
        //    adelante llega antes que el de atrás.
        //  - pop: el nuevo aparece con un rebote.
        //  - explode: el que se deja estalla (un destello, una onda y chispas que salen volando), vuelve a
        //    armarse apagado, y el nuevo aparece con un rebote.
        // El modelo es la cantidad de workspaces y no la lista (que llega nueva con cada instantánea de
        // food): así los delegados no se rehacen en cada cambio y sus animaciones llegan a verse.
        component Workspaces: Item {
            id: wsRow
            property bool inNotch: false
            readonly property string style: bar.styles.workspaces
            readonly property string anim: Motion.workspace
            readonly property bool numbers: style === "numbers"
            // El grosor de cada uno y el largo del activo (en el sentido de la barra).
            readonly property real side: numbers ? (inNotch ? 18 : 22) : (inNotch ? 8 : 10)
            readonly property real activeAlong: numbers ? (inNotch ? 24 : 30) : style === "pills" ? (inNotch ? 22 : 28) : side
            readonly property real gap: numbers ? 2 : (inNotch ? 5 : 6)
            readonly property int count: bar.workspaces.length
            readonly property int activeIndex: bar.workspaces.findIndex(w => w.active)
            // Con `slide`, el color del activo lo pone la pastilla que viaja y no el delegado.
            readonly property bool sliding: anim === "slide" && activeIndex >= 0
            implicitWidth: grid.implicitWidth
            implicitHeight: grid.implicitHeight

            // El último activo que se acomodó, para saber de dónde viene el cambio.
            property int shownIndex: -1
            Component.onCompleted: { shownIndex = activeIndex; place(false, true); }
            onActiveIndexChanged: switched()
            // Si cambian las medidas o la cantidad sin cambiar de workspace, la pastilla se acomoda sin viajar.
            onCountChanged: place(false, true)
            onSideChanged: place(false, true)
            onActiveAlongChanged: place(false, true)
            onGapChanged: place(false, true)

            // Dónde empieza el workspace `i` (en el sentido de la barra) cuando todo ya se acomodó.
            function startOf(i) {
                let at = 0;
                for (let j = 0; j < i; j++) at += (j === activeIndex ? activeAlong : side) + gap;
                return at;
            }
            // Lleva la pastilla al activo: con `animated`, el borde que va adelante (`forward`: hacia el
            // final de la barra) llega primero y el de atrás lo alcanza después.
            function place(animated, forward) {
                if (activeIndex < 0) return;
                marker.animate = animated;
                marker.startMs = forward ? Motion.ms(380) : Motion.ms(200);
                marker.endMs = forward ? Motion.ms(200) : Motion.ms(380);
                const a = startOf(activeIndex);
                marker.start = a;
                marker.end = a + activeAlong;
            }
            function switched() {
                const from = shownIndex, to = activeIndex;
                shownIndex = to;
                if (from < 0 || to < 0 || from === to || anim === "off") { place(false, true); return; }
                place(anim === "slide", to > from);
                if (anim === "explode") burst(from);
                if (anim === "pop" || anim === "explode") {
                    const d = rep.itemAt(to);
                    if (d) d.pop();
                }
            }
            // La explosión en el workspace `i`: el delegado se rompe y las chispas salen de su centro.
            function burst(i) {
                const d = rep.itemAt(i);
                if (!d) return;
                d.shatter();
                burstFx.createObject(fx, { x: d.x + d.width / 2, y: d.y + d.height / 2, size: side });
            }

            // La pastilla que viaja (solo con `slide`). Con números va debajo, para que se lean.
            Rectangle {
                id: marker
                property real start: 0
                property real end: 0
                property bool animate: false
                property int startMs: 0
                property int endMs: 0
                visible: wsRow.sliding
                z: wsRow.numbers ? -1 : 1
                x: bar.vertical ? 0 : start
                y: bar.vertical ? start : 0
                width: bar.vertical ? wsRow.side : end - start
                height: bar.vertical ? end - start : wsRow.side
                radius: Style.r(wsRow.side / 2)
                color: bar.c.primary
                Behavior on start { enabled: marker.animate; NumberAnimation { duration: marker.startMs; easing.type: Easing.BezierSpline; easing.bezierCurve: Motion.emphasized } }
                Behavior on end { enabled: marker.animate; NumberAnimation { duration: marker.endMs; easing.type: Easing.BezierSpline; easing.bezierCurve: Motion.emphasized } }
            }

            Grid {
                id: grid
                // Todas las filas de la barra son Grid: una columna a un costado, una fila (64 columnas, más
                // de las que hay) si no. Solo `columns`: con `rows` también, al cambiar de borde en vivo hay
                // un momento en que valen 1 las dos.
                columns: bar.vertical ? 1 : 64
                horizontalItemAlignment: Grid.AlignHCenter
                verticalItemAlignment: Grid.AlignVCenter
                spacing: wsRow.gap
                Repeater {
                    id: rep
                    model: wsRow.count
                    delegate: Rectangle {
                        id: pill
                        required property int index
                        readonly property var ws: bar.workspaces[index] || ({})
                        readonly property bool active: ws.active === true
                        readonly property bool occupied: ws.windows > 0
                        readonly property real along: active ? wsRow.activeAlong : wsRow.side
                        readonly property color idle: wsRow.numbers ? "transparent"
                            : (occupied ? (wsRow.inNotch ? bar.notchTextVariant : bar.c.onSurfaceVariant)
                                        : (wsRow.inNotch ? bar.notchTrack : bar.c.outlineVariant))
                        width: bar.vertical ? wsRow.side : along
                        height: bar.vertical ? along : wsRow.side
                        radius: Style.r(wsRow.side / 2)
                        color: active && !wsRow.sliding ? bar.c.primary : idle
                        Behavior on width { NumberAnimation { duration: Motion.enabled ? Motion.cap(260) : 0; easing.type: Easing.BezierSpline; easing.bezierCurve: Motion.emphasized } }
                        Behavior on height { NumberAnimation { duration: Motion.enabled ? Motion.cap(260) : 0; easing.type: Easing.BezierSpline; easing.bezierCurve: Motion.emphasized } }
                        Behavior on color { ColorAnimation { duration: Motion.enabled ? Motion.cap(200) : 0 } }

                        // Aparecer con un rebote (después de la explosión, si la hay).
                        function pop() { shatterAnim.stop(); opacity = 1; popAnim.restart(); }
                        // Romperse: se infla, desaparece y se vuelve a armar, ya apagado.
                        function shatter() { popAnim.stop(); shatterAnim.restart(); }
                        SequentialAnimation {
                            id: popAnim
                            PropertyAction { target: pill; property: "scale"; value: 0.2 }
                            PauseAnimation { duration: wsRow.anim === "explode" ? Motion.ms(140) : 0 }
                            NumberAnimation { target: pill; property: "scale"; to: 1; duration: Motion.ms(420); easing.type: Easing.OutBack; easing.overshoot: 3 }
                        }
                        SequentialAnimation {
                            id: shatterAnim
                            NumberAnimation { target: pill; property: "scale"; to: 1.6; duration: Motion.ms(80); easing.type: Easing.OutQuad }
                            PropertyAction { target: pill; property: "opacity"; value: 0 }
                            PropertyAction { target: pill; property: "scale"; value: 0.3 }
                            PauseAnimation { duration: Motion.ms(300) }
                            ParallelAnimation {
                                NumberAnimation { target: pill; property: "opacity"; to: 1; duration: Motion.ms(220) }
                                NumberAnimation { target: pill; property: "scale"; to: 1; duration: Motion.ms(320); easing.type: Easing.OutBack }
                            }
                        }

                        Label {
                            visible: wsRow.numbers
                            anchors.centerIn: parent
                            text: pill.ws.idx || pill.ws.id || ""
                            size: wsRow.inNotch ? 11 : 12; weight: Font.Medium
                            color: pill.active ? bar.c.onPrimary
                                : wsRow.inNotch ? bar.notchText
                                : (pill.occupied ? bar.c.onSurface : bar.c.outline)
                            Behavior on color { ColorAnimation { duration: wsRow.sliding ? Motion.ms(300) : 0 } }
                        }
                        Accessible.role: Accessible.Button
                        Accessible.name: active ? Tr.t("topbar-workspace-active", { n: ws.idx || ws.id })
                                                : Tr.t("topbar-workspace", { n: ws.idx || ws.id })
                        MouseArea { anchors.fill: parent; anchors.margins: -3; cursorShape: Qt.PointingHandCursor; onClicked: bar.foo.focusWorkspace(pill.ws) }
                    }
                }
            }

            // Las explosiones van arriba de todo y no reciben clics.
            Item { id: fx; anchors.fill: parent; z: 2 }
            Component {
                id: burstFx
                // Una explosión centrada en (x, y): un destello, una onda que se abre y chispas que salen
                // volando (más lejos en el sentido de la barra, donde hay lugar) y caen un poco. Se borra
                // sola al terminar.
                Item {
                    id: boom
                    property real size: 10
                    property real t: 0
                    readonly property real alongStretch: 1.7
                    readonly property var tints: [bar.c.primary, bar.c.onPrimaryContainer, bar.c.onTertiaryContainer]
                    Rectangle {
                        anchors.centerIn: parent
                        width: boom.size * (0.6 + 1.6 * boom.t); height: width; radius: Style.r(width / 2)
                        color: bar.c.primary
                        opacity: Math.max(0, 0.9 - boom.t * 3)
                    }
                    Rectangle {
                        anchors.centerIn: parent
                        width: bar.vertical ? boom.size * (1 + 2.2 * boom.t) : boom.size * (1 + 2.2 * boom.t) * boom.alongStretch
                        height: bar.vertical ? boom.size * (1 + 2.2 * boom.t) * boom.alongStretch : boom.size * (1 + 2.2 * boom.t)
                        radius: Style.r(Math.min(width, height) / 2)
                        color: "transparent"
                        border.width: Math.max(0.5, 2 * (1 - boom.t))
                        border.color: bar.c.primary
                        opacity: 0.8 * (1 - boom.t)
                    }
                    Repeater {
                        model: 18
                        Rectangle {
                            required property int index
                            readonly property real angle: index * Math.PI * 2 / 18 + (Math.random() - 0.5) * 0.6
                            readonly property real reach: boom.size * (0.9 + Math.random() * 0.8)
                            readonly property real speed: 0.8 + Math.random() * 0.4
                            readonly property real k: Math.min(1, boom.t * speed)
                            readonly property real dist: boom.size * 0.3 + reach * k
                            readonly property real dx: Math.cos(angle) * dist * (bar.vertical ? 1 : boom.alongStretch)
                            readonly property real dy: Math.sin(angle) * dist * (bar.vertical ? boom.alongStretch : 1)
                            // Un poco de gravedad (solo en la barra horizontal: a un costado no hay «abajo» que se vea).
                            readonly property real fall: bar.vertical ? 0 : boom.size * 0.5 * boom.t * boom.t
                            width: Math.max(1, (index % 3 === 0 ? 4 : 3) * (1 - 0.6 * k)); height: width; radius: Style.r(width / 2)
                            x: dx - width / 2
                            y: dy + fall - height / 2
                            color: boom.tints[index % 3]
                            opacity: 1 - boom.t
                        }
                    }
                    ParallelAnimation {
                        running: true
                        NumberAnimation { target: boom; property: "t"; from: 0; to: 1; duration: Motion.ms(560); easing.type: Easing.OutCubic }
                        onFinished: boom.destroy()
                    }
                }
            }
        }

        // --- Los módulos (`bar.modules`) ---
        //
        // Cada módulo dice si se muestra (`shown`) y cuánto margen pide a la cápsula si queda en un borde
        // (`lpad`, `rpad`): los botones de 28 piden 4; los que traen su propio margen (workspaces, música,
        // sistema, bandeja), nada. Adentro del notch (`inNotch`) usan los colores y medidas del notch.

        // Un módulo por id.
        component Slot: Loader {
            required property string mod
            property bool inNotch: false
            readonly property real lpad: item ? item.lpad : 0
            readonly property real rpad: item ? item.rpad : 0
            visible: item !== null && item.shown
            sourceComponent: ({
                launcher: mLauncher, workspaces: mWorkspaces, media: mMedia, clock: mClock, weather: mWeather,
                tray: mTray, sysmon: mSysmon, keyboard: mKeyboard, network: mNetwork, bluetooth: mBluetooth,
                volume: mVolume, battery: mBattery, layout: mLayout, power: mPower
            })[mod] || null
        }

        // Un grupo: una cápsula con sus módulos (transparente en el notch, en la barra sólida o si son
        // solo botones redondos). A un costado, los módulos van uno debajo del otro, y `lpad`/`rpad` son
        // el margen de arriba y el de abajo.
        component Group: Rectangle {
            id: grp
            required property var mods
            property bool inNotch: false
            // Lo que se separa del grupo anterior adentro del notch (antes del botón de forma y el de energía).
            property real extraL: 0
            readonly property bool roundOnly: mods.every(m => ["launcher", "power", "layout"].indexOf(m) >= 0)
            function edge(first) {
                for (let i = 0; i < grpRep.count; i++) {
                    const s = grpRep.itemAt(first ? i : grpRep.count - 1 - i);
                    if (s && s.visible) return s;
                }
                return null;
            }
            readonly property var firstSlot: { grpRow.implicitWidth; grpRow.implicitHeight; return edge(true); }
            readonly property var lastSlot: { grpRow.implicitWidth; grpRow.implicitHeight; return edge(false); }
            // El grosor (alto en la barra horizontal, ancho a un costado) y el largo.
            readonly property real thick: inNotch ? bar.barH : bar.pillH
            readonly property real lead: extraL + (firstSlot ? firstSlot.lpad : 0)
            readonly property real length: lead + (bar.vertical ? grpRow.implicitHeight : grpRow.implicitWidth) + (lastSlot ? lastSlot.rpad : 0)
            visible: grpRow.implicitWidth > 0
            height: bar.vertical ? length : thick
            width: bar.vertical ? thick : length
            radius: Style.r(thick / 2)
            color: inNotch || roundOnly ? "transparent" : bar.pill
            // Una cápsula de verdad (no las del notch ni los botones sueltos): lleva el borde y la sombra
            // del estilo (`theme.style`) y la ventana le pide a niri el desenfoque de lo de atrás.
            readonly property bool capsule: !inNotch && !roundOnly && bar.pill.a > 0
            onCapsuleChanged: bar.track(grp, capsule)
            Component.onCompleted: bar.track(grp, capsule)
            Component.onDestruction: bar.track(grp, false)
            StyleEdge { c: bar.c; visible: grp.capsule && (Style.glass || Style.pixel); step: 0 }
            StyleShadow { c: bar.c; visible: grp.capsule && Style.pixel; step: 0; offset: Style.smallShadow }
            Grid {
                id: grpRow
                x: bar.vertical ? (grp.width - implicitWidth) / 2 : grp.lead
                y: bar.vertical ? grp.lead : (grp.height - implicitHeight) / 2
                columns: bar.vertical ? 1 : 64
                horizontalItemAlignment: Grid.AlignHCenter
                verticalItemAlignment: Grid.AlignVCenter
                spacing: grp.roundOnly && !grp.inNotch ? 6 : 2
                Repeater {
                    id: grpRep
                    model: grp.mods
                    delegate: Slot {
                        required property var modelData
                        mod: modelData
                        inNotch: grp.inNotch
                    }
                }
            }
        }

        Component {
            id: mLauncher
            RoundButton {
                readonly property bool inNotch: parent ? parent.inNotch : false
                readonly property bool shown: true
                readonly property real lpad: 0
                readonly property real rpad: 0
                implicitWidth: inNotch ? bar.notchBtnH : bar.pillH
                implicitHeight: implicitWidth
                icon: "apps"; iconSize: inNotch ? 15 : 18; stroke: inNotch ? 2.4 : 2.2
                color: bar.c.primaryContainer; fg: bar.c.onPrimaryContainer
                label: Tr.t("topbar-open-launcher")
                onClicked: bar.foo.toggleLauncher()
            }
        }
        Component {
            id: mLayout
            RoundButton {
                readonly property bool inNotch: parent ? parent.inNotch : false
                readonly property bool shown: true
                readonly property real lpad: 0
                readonly property real rpad: 0
                implicitWidth: inNotch ? bar.notchBtnH : bar.pillH
                implicitHeight: implicitWidth
                icon: "layout-toggle"; iconSize: inNotch ? 16 : 18; stroke: 2
                color: bar.c.secondaryContainer; fg: bar.c.onSecondaryContainer
                label: bar.island ? Tr.t("topbar-to-split") : Tr.t("topbar-to-island")
                onClicked: bar.foo.act(["config", "set", "bar.island", bar.island ? "false" : "true"])
            }
        }
        Component {
            id: mPower
            RoundButton {
                readonly property bool inNotch: parent ? parent.inNotch : false
                readonly property bool shown: true
                readonly property real lpad: 0
                readonly property real rpad: 0
                implicitWidth: inNotch ? bar.notchBtnH : bar.pillH
                implicitHeight: implicitWidth
                icon: "power"; iconSize: inNotch ? 14 : 16; stroke: inNotch ? 2.6 : 2.4
                color: bar.c.errorContainer; fg: bar.c.onErrorContainer
                label: Tr.t("topbar-power-menu")
                onClicked: bar.foo.openPowerMenu()
            }
        }
        Component {
            id: mWorkspaces
            Item {
                id: mw
                readonly property bool inNotch: parent ? parent.inNotch : false
                readonly property bool shown: bar.workspaces.length > 0
                readonly property real lpad: 0
                readonly property real rpad: 0
                readonly property real thick: inNotch ? bar.notchBtnH : bar.pillH
                implicitWidth: bar.vertical ? thick : wsDots.implicitWidth + (inNotch ? 0 : 24)
                implicitHeight: bar.vertical ? wsDots.implicitHeight + (inNotch ? 0 : 24) : thick
                Workspaces { id: wsDots; anchors.centerIn: parent; inNotch: mw.inNotch }
            }
        }

        // La música (`bar.styles.media`): clásico (título y artista), compacto (título) u oculto sin música.
        Component {
            id: mMedia
            Rectangle {
                id: mm
                readonly property bool inNotch: parent ? parent.inNotch : false
                readonly property bool shown: bar.player !== null || bar.styles.media !== "hidden"
                readonly property real lpad: 0
                readonly property real rpad: 0
                readonly property bool twoLines: !inNotch && !bar.vertical && bar.styles.media === "classic"
                readonly property real cover: inNotch ? bar.barH - 18 : bar.pillH - 8
                // A un costado, solo la tapa (el título no entra).
                implicitHeight: bar.vertical ? cover + (inNotch ? 6 : 8) : (inNotch ? bar.notchBtnH : bar.pillH)
                implicitWidth: bar.vertical ? (inNotch ? bar.notchBtnH : bar.pillH)
                    : bar.player === null ? cover + (inNotch ? 6 : 8) : mmRow.implicitWidth + (inNotch ? 10 : 16)
                radius: Style.r(Math.min(width, height) / 2)
                color: "transparent"
                Accessible.role: Accessible.Button
                Accessible.name: Tr.t("topbar-media")
                // La portada de fondo, recortada con las esquinas de la pastilla y oscurecida para que se lea el
                // texto (más si está en pausa). Sin portada, o hasta que carga, la pastilla queda como siempre.
                readonly property bool hasArt: bar.player !== null && !!bar.player.art_url && coverImg.status === Image.Ready
                Item {
                    anchors.fill: parent
                    visible: mm.hasArt
                    layer.enabled: true
                    layer.effect: MultiEffect {
                        maskEnabled: true
                        maskSource: coverMask
                        maskThresholdMin: 0.5
                        maskSpreadAtMin: 1.0
                    }
                    Image {
                        id: coverImg
                        anchors.fill: parent
                        source: bar.player && bar.player.art_url ? bar.player.art_url : ""
                        fillMode: Image.PreserveAspectCrop
                        asynchronous: true
                        sourceSize: Qt.size(240, 240)
                    }
                    Rectangle { anchors.fill: parent; color: "black"; opacity: bar.playing ? 0.5 : 0.7 }
                }
                Item {
                    id: coverMask
                    anchors.fill: parent
                    visible: false
                    layer.enabled: true
                    layer.smooth: true
                    Rectangle { anchors.fill: parent; radius: mm.radius; color: "black" }
                }
                Row {
                    id: mmRow
                    x: bar.vertical ? (mm.width - implicitWidth) / 2 : (mm.inNotch ? 2 : 4)
                    anchors.verticalCenter: parent.verticalCenter
                    spacing: mm.inNotch ? 6 : 8
                    Rectangle {
                        anchors.verticalCenter: parent.verticalCenter
                        width: mm.cover; height: mm.cover; radius: Style.r(mm.inNotch ? 7 : 8)
                        color: bar.c.tertiaryContainer
                        Icon {
                            anchors.centerIn: parent; name: "music"
                            size: mm.inNotch ? 12 : 14; strokeWidth: mm.inNotch ? 2.4 : 2.2
                            color: bar.c.onTertiaryContainer
                        }
                    }
                    Column {
                        visible: bar.player !== null && mm.twoLines
                        width: 132
                        anchors.verticalCenter: parent.verticalCenter
                        Label {
                            width: parent.width; elide: Text.ElideRight; size: 12; weight: Font.Medium
                            lineHeight: 14; lineHeightMode: Text.FixedHeight
                            color: mm.hasArt ? "white" : bar.c.onSurface
                            text: bar.player ? (bar.player.title || bar.player.name) : ""
                        }
                        Label {
                            width: parent.width; elide: Text.ElideRight; size: 11
                            color: mm.hasArt ? Qt.rgba(1, 1, 1, 0.78) : bar.c.onSurfaceVariant
                            lineHeight: 13; lineHeightMode: Text.FixedHeight
                            text: !bar.player ? ""
                                : bar.playing ? Tr.t("topbar-media-playing", { artist: bar.player.artist || bar.player.name })
                                : Tr.t("topbar-media-paused", { artist: bar.player.artist || bar.player.name })
                        }
                    }
                    Label {
                        visible: bar.player !== null && !mm.twoLines && !bar.vertical
                        anchors.verticalCenter: parent.verticalCenter
                        width: Math.min(implicitWidth, mm.inNotch ? 110 : 132); elide: Text.ElideRight
                        size: 12; weight: Font.Medium
                        color: mm.hasArt ? "white" : (mm.inNotch ? bar.notchText : bar.c.onSurface)
                        text: bar.player ? (bar.player.title || bar.player.name) : ""
                    }
                }
                HoverLayer { target: mm }
                MouseArea { anchors.fill: parent; cursorShape: Qt.PointingHandCursor; onClicked: if (bar.player) bar.open("media") }
            }
        }

        // La hora (`bar.styles.clock`): fecha corta y hora, hora con la fecha abajo, o solo la hora.
        Component {
            id: mClock
            Rectangle {
                id: ck
                readonly property bool inNotch: parent ? parent.inNotch : false
                readonly property bool shown: true
                readonly property real lpad: 2
                readonly property real rpad: 2
                readonly property string style: bar.styles.clock
                readonly property Item body: bar.vertical ? ckSide : style === "stacked" ? ckStack : ckRow
                implicitHeight: bar.vertical ? body.implicitHeight + 12 : bar.pillH
                implicitWidth: bar.vertical ? (inNotch ? bar.barH : bar.pillH) : body.implicitWidth + 12
                radius: Style.r(Math.min(width, height) / 2)
                color: "transparent"
                Accessible.role: Accessible.Button
                Accessible.name: Tr.t("topbar-calendar")
                // A un costado: la hora y los minutos, uno arriba del otro.
                Column {
                    id: ckSide
                    visible: bar.vertical
                    anchors.centerIn: parent
                    Label {
                        anchors.horizontalCenter: parent.horizontalCenter
                        text: Qt.formatDateTime(bar.now, "HH"); size: 15; weight: Font.Bold
                        lineHeight: 17; lineHeightMode: Text.FixedHeight
                        color: ck.inNotch ? bar.notchText : bar.c.onSurface
                    }
                    Label {
                        anchors.horizontalCenter: parent.horizontalCenter
                        text: Qt.formatDateTime(bar.now, "mm"); size: 15; weight: Font.Bold
                        lineHeight: 17; lineHeightMode: Text.FixedHeight
                        color: ck.inNotch ? bar.notchText : bar.c.onSurface
                    }
                }
                Row {
                    id: ckRow
                    visible: !bar.vertical && ck.style !== "stacked"
                    anchors.centerIn: parent
                    spacing: 14
                    Label {
                        visible: ck.style === "classic"
                        anchors.verticalCenter: parent.verticalCenter
                        text: bar.shortDate; size: 13; color: ck.inNotch ? bar.notchTextVariant : bar.c.onSurfaceVariant
                    }
                    Label {
                        anchors.verticalCenter: parent.verticalCenter
                        text: Qt.formatDateTime(bar.now, "HH:mm"); size: 17; weight: Font.Bold
                        letterSpacing: 0.3; color: ck.inNotch ? bar.notchText : bar.c.onSurface
                    }
                }
                Column {
                    id: ckStack
                    visible: !bar.vertical && ck.style === "stacked"
                    anchors.centerIn: parent
                    Label {
                        anchors.horizontalCenter: parent.horizontalCenter
                        text: Qt.formatDateTime(bar.now, "HH:mm"); size: 15; weight: Font.Bold
                        lineHeight: 17; lineHeightMode: Text.FixedHeight
                        letterSpacing: 0.3; color: ck.inNotch ? bar.notchText : bar.c.onSurface
                    }
                    Label {
                        anchors.horizontalCenter: parent.horizontalCenter
                        text: Tr.t("topbar-day-month", { day: bar.now.getDate(), month: bar.now.getMonth() + 1 })
                        size: 11; lineHeight: 13; lineHeightMode: Text.FixedHeight
                        color: ck.inNotch ? bar.notchTextVariant : bar.c.onSurfaceVariant
                    }
                }
                HoverLayer { target: ck }
                MouseArea { anchors.fill: parent; cursorShape: Qt.PointingHandCursor; onClicked: bar.open("cal") }
            }
        }

        // El clima: el ícono y la temperatura; un clic abre el calendario, que trae el pronóstico.
        Component {
            id: mWeather
            Rectangle {
                id: wt
                readonly property bool inNotch: parent ? parent.inNotch : false
                readonly property bool shown: bar.weather !== null
                readonly property real lpad: 2
                readonly property real rpad: 2
                // A un costado: el ícono y, abajo, la temperatura más chica.
                implicitHeight: bar.vertical ? wtRow.implicitHeight + 12 : bar.pillH
                implicitWidth: bar.vertical ? (inNotch ? bar.barH : bar.pillH) : wtRow.implicitWidth + 12
                radius: Style.r(Math.min(width, height) / 2)
                color: "transparent"
                Accessible.role: Accessible.Button
                Accessible.name: bar.weather ? (bar.weather.description || Tr.t("topbar-calendar")) : ""
                Grid {
                    id: wtRow
                    anchors.centerIn: parent
                    columns: bar.vertical ? 1 : 64
                    horizontalItemAlignment: Grid.AlignHCenter
                    verticalItemAlignment: Grid.AlignVCenter
                    spacing: bar.vertical ? 2 : 4
                    Icon {
                        name: bar.weather ? bar.weatherIcon(bar.weather.icon) : "cloud"
                        size: 16; color: wt.inNotch ? bar.notchTextVariant : bar.c.onSurfaceVariant
                    }
                    Label {
                        text: bar.weather ? bar.degrees(bar.weather.temperature) : ""
                        size: bar.vertical ? 11 : 13; color: wt.inNotch ? bar.notchTextVariant : bar.c.onSurfaceVariant
                    }
                }
                HoverLayer { target: wt }
                MouseArea { anchors.fill: parent; cursorShape: Qt.PointingHandCursor; onClicked: bar.open("cal") }
            }
        }

        // La bandeja: la pone la ventana (TopBar.qml), porque necesita Quickshell.
        Component {
            id: mTray
            Item {
                readonly property bool inNotch: parent ? parent.inNotch : false
                readonly property bool shown: trayLoader.item !== null && trayLoader.item.shown !== undefined
                    ? trayLoader.item.shown.length > 0 : trayLoader.item !== null
                readonly property real lpad: 0
                readonly property real rpad: 0
                readonly property real thick: inNotch ? bar.notchBtnH : bar.pillH
                implicitWidth: bar.vertical ? thick : (trayLoader.item ? trayLoader.item.implicitWidth : 0) + 12
                implicitHeight: bar.vertical ? (trayLoader.item ? trayLoader.item.implicitHeight : 0) + 12 : thick
                Loader {
                    id: trayLoader
                    anchors.centerIn: parent
                    sourceComponent: bar.trayComponent
                }
            }
        }

        // CPU, RAM y temperatura (`bar.styles.sysmon`): etiqueta y valor, solo valores, o barritas.
        component Meter: Row {
            property string tag: ""
            property real percent: 0
            property color tint: bar.c.onSurface
            spacing: 4
            Label { anchors.verticalCenter: parent.verticalCenter; text: parent.tag; size: 10; weight: Font.Bold; color: parent.tint }
            Row {
                anchors.verticalCenter: parent.verticalCenter
                spacing: 2
                Repeater {
                    model: 3
                    delegate: Rectangle {
                        required property int index
                        readonly property bool full: index < Math.round(Math.max(0, Math.min(100, parent.parent.percent)) / 100 * 3)
                        width: 5; height: 11; radius: Style.r(1.5)
                        color: full ? parent.parent.tint : "transparent"
                        border.width: full ? 0 : 1.2
                        border.color: parent.parent.tint
                    }
                }
            }
        }
        Component {
            id: mSysmon
            Rectangle {
                id: sm
                readonly property bool inNotch: parent ? parent.inNotch : false
                readonly property bool shown: bar.stats !== null && bar.stats.available
                readonly property real lpad: 0
                readonly property real rpad: 0
                readonly property string style: bar.styles.sysmon
                readonly property var s: bar.stats
                readonly property color tagColor: inNotch ? bar.notchTextVariant : bar.c.onSurfaceVariant
                readonly property color valueColor: inNotch ? bar.notchText : bar.c.onSurface
                implicitHeight: bar.vertical ? smSide.implicitHeight + 16 : (inNotch ? bar.notchBtnH : bar.pillH)
                implicitWidth: bar.vertical ? (inNotch ? bar.notchBtnH : bar.pillH) : smRow.implicitWidth + (inNotch ? 16 : 28)
                radius: Style.r(Math.min(width, height) / 2)
                color: !inNotch && bar.panel === "sys" ? bar.c.secondaryContainer : "transparent"
                Accessible.role: Accessible.Button
                Accessible.name: Tr.t("topbar-system-monitor")
                // A un costado: la sigla y, abajo, el valor (o las barritas), uno debajo del otro.
                Column {
                    id: smSide
                    visible: bar.vertical
                    anchors.centerIn: parent
                    spacing: 6
                    Repeater {
                        model: !sm.s ? [] : [
                            { tag: Tr.t("topbar-cpu"), value: sm.s.cpu.percent + "%", percent: sm.s.cpu.percent || 0, accent: true },
                            { tag: Tr.t("topbar-ram"), value: sm.s.memory ? sm.s.memory.percent + "%" : "", percent: sm.s.memory ? (sm.s.memory.percent || 0) : 0, accent: false }
                        // En el notch, solo el CPU, como el artboard.
                        ].filter(x => x.value !== "" && (x.accent || !sm.inNotch))
                        delegate: Column {
                            id: smItem
                            required property var modelData
                            anchors.horizontalCenter: parent.horizontalCenter
                            spacing: 1
                            Label {
                                visible: sm.style !== "minimal"
                                anchors.horizontalCenter: parent.horizontalCenter
                                text: modelData.tag; size: 9; weight: Font.Bold
                                color: sm.style === "bars" && modelData.accent ? bar.c.primary : sm.tagColor
                            }
                            Label {
                                visible: sm.style !== "bars"
                                anchors.horizontalCenter: parent.horizontalCenter
                                text: modelData.value; size: 11; weight: Font.Medium; color: sm.valueColor
                            }
                            Row {
                                visible: sm.style === "bars"
                                anchors.horizontalCenter: parent.horizontalCenter
                                spacing: 2
                                Repeater {
                                    model: 3
                                    delegate: Rectangle {
                                        required property int index
                                        readonly property color tint: smItem.modelData.accent ? bar.c.primary : sm.valueColor
                                        readonly property bool full: index < Math.round(Math.max(0, Math.min(100, smItem.modelData.percent)) / 100 * 3)
                                        width: 5; height: 9; radius: Style.r(1.5)
                                        color: full ? tint : "transparent"
                                        border.width: full ? 0 : 1.2
                                        border.color: tint
                                    }
                                }
                            }
                        }
                    }
                }
                Row {
                    id: smRow
                    visible: !bar.vertical
                    anchors.centerIn: parent
                    spacing: sm.style === "minimal" ? 8 : 12
                    // Etiqueta y valor (en el notch, solo el CPU, como el artboard).
                    Stat {
                        visible: sm.style === "text"
                        tag: Tr.t("topbar-cpu"); value: sm.s ? sm.s.cpu.percent + "%" : ""
                        tagColor: sm.tagColor; valueColor: sm.valueColor
                    }
                    Stat {
                        visible: sm.style === "text" && !sm.inNotch
                        tag: Tr.t("topbar-ram"); value: sm.s && sm.s.memory ? sm.s.memory.percent + "%" : ""
                        tagColor: sm.tagColor; valueColor: sm.valueColor
                    }
                    Stat {
                        visible: sm.style === "text" && !sm.inNotch && sm.s !== null && sm.s.temperature !== null
                        tag: Tr.t("topbar-temp"); value: sm.s && sm.s.temperature !== null ? Math.round(sm.s.temperature) + "°" : ""
                        tagColor: sm.tagColor; valueColor: sm.valueColor
                    }
                    // Solo los valores.
                    Label {
                        visible: sm.style === "minimal"
                        anchors.verticalCenter: parent.verticalCenter
                        text: sm.s ? sm.s.cpu.percent + "%" : ""; size: 12; weight: Font.Medium; color: sm.valueColor
                    }
                    Label {
                        visible: sm.style === "minimal" && sm.s !== null && !!sm.s.memory
                        anchors.verticalCenter: parent.verticalCenter
                        text: sm.s && sm.s.memory ? sm.s.memory.percent + "%" : ""; size: 12; weight: Font.Medium; color: sm.valueColor
                    }
                    Label {
                        visible: sm.style === "minimal" && sm.s !== null && sm.s.temperature !== null
                        anchors.verticalCenter: parent.verticalCenter
                        text: sm.s && sm.s.temperature !== null ? Math.round(sm.s.temperature) + "°" : ""
                        size: 12; weight: Font.Medium; color: sm.valueColor
                    }
                    // Barritas: el CPU en el color de acento.
                    Meter {
                        visible: sm.style === "bars"
                        anchors.verticalCenter: parent.verticalCenter
                        tag: Tr.t("topbar-cpu"); percent: sm.s && sm.s.cpu ? (sm.s.cpu.percent || 0) : 0; tint: bar.c.primary
                    }
                    Meter {
                        visible: sm.style === "bars"
                        anchors.verticalCenter: parent.verticalCenter
                        tag: Tr.t("topbar-ram"); percent: sm.s && sm.s.memory ? (sm.s.memory.percent || 0) : 0; tint: sm.valueColor
                    }
                }
                HoverLayer { target: sm }
                MouseArea { anchors.fill: parent; cursorShape: Qt.PointingHandCursor; onClicked: bar.open("sys") }
            }
        }

        // Los botones de 28 (teclado, red, Bluetooth, volumen, batería): en una cápsula piden 4 de margen.
        Component {
            id: mKeyboard
            PillButton {
                readonly property bool shown: bar.keyboard !== ""
                readonly property real lpad: inNotch ? 0 : 4
                readonly property real rpad: lpad
                inNotch: parent ? parent.inNotch : false
                text: bar.keyboard; bold: true; hpad: inNotch ? 8 : 10
                label: Tr.t("topbar-keyboard-layout")
                onClicked: bar.foo.act(["keyboard", "next"])
            }
        }
        // La red (`bar.styles.network`): ícono y nombre, solo ícono o solo nombre. En el notch, «ícono y
        // nombre» muestra solo el ícono, como el artboard; a un costado, siempre solo el ícono.
        Component {
            id: mNetwork
            PillButton {
                readonly property bool shown: bar.net.available
                readonly property real lpad: inNotch ? 0 : 4
                readonly property real rpad: lpad
                readonly property string style: bar.styles.network
                readonly property bool iconOnly: bar.vertical || style === "icon" || (inNotch && style === "both")
                inNotch: parent ? parent.inNotch : false
                icon: style === "text" && !bar.vertical ? "" : (bar.wifiLink || !bar.net.active ? (bar.net.wifi_enabled ? "wifi" : "wifi-off") : "ethernet")
                text: iconOnly ? "" : (bar.wifiLink ? bar.wifiLink.name
                    : (bar.net.active ? Tr.t("topbar-ethernet") : (bar.net.wifi_enabled ? Tr.t("topbar-wifi-disconnected") : Tr.t("topbar-wifi-off"))))
                fixedWidth: iconOnly ? (inNotch ? 30 : 32) : 0
                hpad: inNotch ? 8 : 10
                active: bar.panel === "wifi"
                label: Tr.t("topbar-wifi")
                onClicked: bar.open("wifi")
            }
        }
        Component {
            id: mBluetooth
            PillButton {
                readonly property bool shown: bar.bt.available
                readonly property real lpad: inNotch ? 0 : 4
                readonly property real rpad: lpad
                inNotch: parent ? parent.inNotch : false
                icon: bar.bt.powered ? "bluetooth" : "bluetooth-off"
                fixedWidth: inNotch ? 30 : 32
                active: bar.panel === "bt"
                label: Tr.t("topbar-bluetooth")
                onClicked: bar.open("bt")
            }
        }
        // El volumen (`bar.styles.volume`): ícono y porcentaje, solo ícono o solo porcentaje. A un costado,
        // «ícono y porcentaje» muestra solo el ícono.
        Component {
            id: mVolume
            PillButton {
                readonly property bool shown: bar.audio.available
                readonly property real lpad: inNotch ? 0 : 4
                readonly property real rpad: lpad
                readonly property string style: bar.styles.volume
                readonly property bool iconOnly: style === "icon" || (bar.vertical && style === "both")
                inNotch: parent ? parent.inNotch : false
                icon: style === "text" ? "" : (bar.audio.muted ? "volume-off" : (inNotch ? "volume-medium" : "volume-high"))
                text: iconOnly ? "" : bar.audio.volume + "%"
                fixedWidth: iconOnly ? (inNotch ? 30 : 32) : 0
                hpad: inNotch ? 8 : 10
                active: bar.panel === "vol"
                label: Tr.t("topbar-volume")
                onClicked: bar.open("vol")
                // Rueda: sube o baja de a 5, como los botones del panel y la barra de antes.
                onScrolled: steps => bar.foo.changeVolume(steps * 5)
            }
        }
        // La batería: solo si hay (el artboard es de un equipo de escritorio y no la muestra).
        Component {
            id: mBattery
            PillButton {
                readonly property var battery: bar.foo.system ? bar.foo.system.battery : null
                readonly property bool shown: !!battery && battery.available === true
                readonly property real lpad: inNotch ? 0 : 4
                readonly property real rpad: lpad
                readonly property int percent: shown ? Math.round(battery.percent || 0) : 0
                inNotch: parent ? parent.inNotch : false
                icon: !shown ? "" : battery.state === "charging" ? "battery-charging"
                    : percent >= 90 ? "battery-full" : percent >= 60 ? "battery-high"
                    : percent >= 30 ? "battery-medium" : percent >= 10 ? "battery-low" : "battery-empty"
                text: percent + "%"
                hpad: inNotch ? 8 : 10
                label: Tr.t("topbar-battery", { percent: percent })
                onClicked: bar.foo.openSettings("power")
            }
        }

        // La campana (artboard «NotifyOSD»): un clic abre el centro de notificaciones en el notch.
        component Bell: Loader {
            property bool inNotch: false
            visible: bar.showBell
            active: bar.notify !== null
            sourceComponent: NotificationBell {
                height: bar.pillH
                compact: bar.vertical
                notify: bar.notify
                palette_: bar.c
                open: bar.panel === "notif"
                pillColor: parent && parent.inNotch ? "transparent" : bar.pill
                onClicked: bar.open("notif")
            }
        }

        // --- Izquierda y derecha (barra partida); a un costado, arriba y abajo ---
        Grid {
            id: leftGroup
            visible: !bar.island
            x: bar.vertical ? bar.cross(bar.pillH) : 8
            y: bar.vertical ? 8 : bar.cross(bar.pillH)
            columns: bar.vertical ? 1 : 64
            horizontalItemAlignment: Grid.AlignHCenter
            verticalItemAlignment: Grid.AlignVCenter
            spacing: 6
            Repeater {
                model: bar.island ? [] : bar.modules.left
                delegate: Group { required property var modelData; mods: modelData }
            }
        }
        // Sin anclas: el borde puede cambiar en vivo y un ancla que se suelta deja la posición vieja.
        // (Con escritura de derecha a izquierda va a la izquierda, como hacía el ancla espejada.)
        Grid {
            id: rightGroup
            visible: !bar.island
            x: bar.vertical ? bar.cross(bar.pillH) : (Tr.rtl ? 8 : parent.width - width - 8)
            y: bar.vertical ? parent.height - height - 8 : bar.cross(bar.pillH)
            columns: bar.vertical ? 1 : 64
            horizontalItemAlignment: Grid.AlignHCenter
            verticalItemAlignment: Grid.AlignVCenter
            spacing: 6
            Bell {}
            Repeater {
                model: bar.island ? [] : bar.modules.right
                delegate: Group { required property var modelData; mods: modelData }
            }
        }

        // Un botón adentro de una cápsula (28 de alto con la barra de 40): ícono y/o texto. A un costado,
        // 28 de ancho, con el texto (más chico) debajo del ícono; `fixedWidth` pasa a ser el alto.
        component PillButton: Rectangle {
            id: pb
            property string icon: ""
            property string text: ""
            property bool bold: false
            property bool active: false
            property real hpad: 0
            property real fixedWidth: 0
            property string label: ""
            property bool inNotch: false
            signal clicked()
            // La rueda sobre el botón: `steps` muescas, positivo hacia arriba. Un touchpad manda muchos
            // eventos chicos por gesto: se acumulan hasta una muesca (120) para no pedir uno por evento.
            signal scrolled(int steps)
            readonly property real thick: inNotch ? bar.notchBtnH : bar.pillH - 4
            readonly property real along: fixedWidth > 0 ? fixedWidth
                : bar.vertical ? Math.max(thick, pbRow.implicitHeight + 12) : pbRow.implicitWidth + 2 * hpad
            height: bar.vertical ? along : thick
            width: bar.vertical ? thick : along
            implicitHeight: height
            implicitWidth: width
            radius: Style.r(Math.min(width, height) / 2)
            color: active ? (inNotch ? bar.notchActive : bar.c.secondaryContainer) : "transparent"
            Accessible.role: Accessible.Button
            Accessible.name: label
            Grid {
                id: pbRow
                anchors.centerIn: parent
                columns: bar.vertical ? 1 : 64
                horizontalItemAlignment: Grid.AlignHCenter
                verticalItemAlignment: Grid.AlignVCenter
                spacing: bar.vertical ? 2 : (pb.inNotch ? 5 : 6)
                Icon {
                    visible: pb.icon !== ""
                    name: pb.icon; size: pb.inNotch ? 15 : 16; strokeWidth: 2.2
                    color: pb.inNotch ? bar.notchText : bar.c.onSurface
                }
                Label {
                    visible: pb.text !== ""
                    text: pb.text; size: bar.vertical ? 10 : 12; weight: pb.bold ? Font.Bold : Font.Medium
                    color: pb.inNotch ? bar.notchText : bar.c.onSurface
                }
            }
            HoverLayer { target: pb }
            transform: Translate { x: Style.press(pbArea.pressed); y: Style.press(pbArea.pressed) }   // pixel art: se hunde al apretar
            MouseArea {
                id: pbArea
                anchors.fill: parent
                cursorShape: Qt.PointingHandCursor
                property real rest: 0
                onClicked: pb.clicked()
                onWheel: wheel => {
                    rest += wheel.angleDelta.y;
                    const steps = Math.trunc(rest / 120);
                    if (steps !== 0) {
                        rest -= steps * 120;
                        pb.scrolled(steps);
                    }
                    wheel.accepted = wheel.angleDelta.y !== 0;
                }
            }
        }

        // --- El notch ---
        // Pegado al borde y centrado en él. Arriba (el artboard) se despliega hacia abajo; abajo, hacia
        // arriba; a un costado, hacia el centro de la pantalla, con el panel al lado de la columna del notch.
        Item {
            id: notchBox
            // Sin anclas, por lo mismo que rightGroup.
            x: bar.vertical ? (bar.edge === "right" ? parent.width - width : 0) : (parent.width - width) / 2
            y: bar.vertical ? (parent.height - height) / 2 : (bar.edge === "bottom" ? parent.height - height : 0)
            width: notchBody.width
            height: notchBody.height

            // Las orejas: el cuarto de círculo cóncavo que une el notch con el borde, a cada lado del notch
            // (a la izquierda y a la derecha; a un costado, arriba y abajo).
            Ear {
                visible: bar.notchOn && !Style.pixel
                x: bar.vertical ? (bar.edge === "right" ? notchBody.width - 16 : 0) : -16
                y: bar.vertical ? -16 : (bar.edge === "bottom" ? notchBody.height - 16 : 0)
                corner: ({ top: "tr", bottom: "br", left: "bl", right: "br" })[bar.edge]
            }
            Ear {
                visible: bar.notchOn && !Style.pixel
                x: bar.vertical ? (bar.edge === "right" ? notchBody.width - 16 : 0) : notchBody.width
                y: bar.vertical ? notchBody.height : (bar.edge === "bottom" ? notchBody.height - 16 : 0)
                corner: ({ top: "tl", bottom: "bl", left: "tl", right: "tr" })[bar.edge]
            }

            Rectangle {
                id: notchBody
                // Con el panel de agentes, el notch mide lo que el panel (400, con su propio relleno).
                // `pad` va a los lados del notch (arriba y abajo, a un costado).
                property real pad: !bar.notchOn || bar.panel === "agents" ? 0 : bar.panel !== "" ? 16 : (bar.island ? 14 : 22)
                // A un costado, con un panel abierto: el margen del lado de la pantalla.
                readonly property real farPad: bar.vertical && bar.notchOn && bar.panel !== "" && bar.panel !== "agents" ? 16 : 0
                readonly property real radiusOut: Style.r(bar.panel === "agents" ? 28 : 26)
                width: bar.vertical ? content.width + farPad : content.width + 2 * pad
                height: bar.vertical ? content.height + 2 * pad : content.height
                color: Style.pixel ? "transparent" : (bar.notchOn ? bar.notch : "transparent")
                // Redondeado del lado de la pantalla; recto contra el borde.
                topLeftRadius: bar.edge === "bottom" || bar.edge === "right" ? radiusOut : 0
                topRightRadius: bar.edge === "bottom" || bar.edge === "left" ? radiusOut : 0
                bottomLeftRadius: bar.edge === "top" || bar.edge === "right" ? radiusOut : 0
                bottomRightRadius: bar.edge === "top" || bar.edge === "left" ? radiusOut : 0
                Behavior on pad { NumberAnimation { duration: Motion.enabled ? Motion.cap(320) : 0; easing.type: Easing.BezierSpline; easing.bezierCurve: Motion.emphasized } }
                // El borde y la sombra del estilo (`theme.style`), con las esquinas del notch.
                StyleEdge {
                    c: bar.c
                    visible: bar.notchOn && (Style.glass || Style.pixel)
                    tl: notchBody.topLeftRadius; tr: notchBody.topRightRadius
                    bl: notchBody.bottomLeftRadius; br: notchBody.bottomRightRadius
                    // En pixel art, sin escalón del lado pegado al borde de la pantalla.
                    stepTop: bar.edge !== "top"; stepBottom: bar.edge !== "bottom"
                }
                StyleShadow {
                    c: bar.c; visible: bar.notchOn && Style.pixel; fill: bar.notchOn ? bar.notch : "transparent"
                    stepTop: bar.edge !== "top"; stepBottom: bar.edge !== "bottom"
                }
                // La mitad del notch pegada al borde de la pantalla, recta: el desenfoque del vidrio la
                // suma a la del notch redondeado, así las esquinas contra el borde no quedan sin desenfocar.
                Item {
                    id: notchEdgeHalf
                    x: bar.edge === "right" ? parent.width / 2 : 0
                    y: bar.edge === "bottom" ? parent.height / 2 : 0
                    width: bar.vertical ? parent.width / 2 : parent.width
                    height: bar.vertical ? parent.height : parent.height / 2
                }

                // `bar.expand` apagado: el notch no se despliega al pasar el mouse.
                HoverHandler { onHoveredChanged: bar.hover = hovered && (!bar.foo.config.bar || bar.foo.config.bar.expand !== false) }

                // La fila del notch y, del lado de la pantalla, lo que se despliega.
                Item {
                    id: content
                    readonly property bool hasPanel: panelCard.visible
                    // Sin notch, los paneles van en una tarjeta suelta, a 8 px de la barra.
                    readonly property real gap: hasPanel && !bar.notchOn ? bar.stripH - bar.barH + 8 : 0
                    // Abajo, el panel se corre 14 hacia afuera: su margen grande (18, el de abajo en el
                    // artboard) queda contra la fila del notch y el chico (4) se agranda, como espejado.
                    readonly property real shift: hasPanel && bar.notchOn && bar.edge === "bottom" ? 14 : 0
                    readonly property real panelW: hasPanel ? panelCard.width : 0
                    readonly property real panelH: hasPanel ? panelCard.height : 0
                    x: bar.vertical ? (bar.edge === "right" ? notchBody.farPad : 0) : notchBody.pad
                    y: bar.vertical ? notchBody.pad : 0
                    width: bar.vertical ? header.width + gap + panelW : Math.max(header.width, panelW)
                    height: bar.vertical ? Math.max(header.height, panelH) : header.height + gap + panelH

                    // La fila del notch (40 px con el alto por defecto); a un costado, una columna.
                    Item {
                        id: header
                        x: bar.vertical ? (bar.edge === "right" ? content.panelW + content.gap : 0) : (content.width - width) / 2
                        y: bar.vertical ? (content.height - height) / 2 : (bar.edge === "bottom" ? content.panelH + content.gap : 0)
                        width: bar.vertical ? Math.max(bar.barH, headerGrid.implicitWidth) : headerGrid.implicitWidth
                        height: bar.vertical ? headerGrid.implicitHeight : bar.barH

                        Grid {
                            id: headerGrid
                            anchors.centerIn: parent
                            columns: bar.vertical ? 1 : 64
                            horizontalItemAlignment: Grid.AlignHCenter
                            verticalItemAlignment: Grid.AlignVCenter
                            spacing: 14

                            // Isla: lo de la izquierda (arriba) adentro, separado por una rayita.
                            Grid {
                                id: islandLeft
                                visible: bar.island && (bar.vertical ? implicitHeight : implicitWidth) > 1
                                columns: bar.vertical ? 1 : 64
                                horizontalItemAlignment: Grid.AlignHCenter
                                verticalItemAlignment: Grid.AlignVCenter
                                spacing: 10
                                Repeater {
                                    model: bar.island ? bar.modules.left : []
                                    delegate: Group { required property var modelData; mods: modelData; inNotch: true }
                                }
                                Rectangle { width: bar.vertical ? 18 : 1; height: bar.vertical ? 1 : 18; color: bar.notchTrack }
                            }

                            // El centro: en el notch, o en cápsulas sin él (`bar.notch` apagado).
                            Grid {
                                columns: bar.vertical ? 1 : 64
                                horizontalItemAlignment: Grid.AlignHCenter
                                verticalItemAlignment: Grid.AlignVCenter
                                spacing: bar.notchOn ? 14 : 6
                                Repeater {
                                    model: bar.modules.center
                                    delegate: Group { required property var modelData; mods: modelData; inNotch: bar.notchOn }
                                }
                            }

                            // Los mini-foodies: un clic abre el panel de agentes.
                            Item {
                                visible: bar.showFoodies
                                width: minis.implicitWidth + 4
                                height: minis.implicitHeight
                                FoodiesMini {
                                    id: minis
                                    x: 4
                                    // A un costado, uno solo (y «+N») y sin el resumen: el notch no se ensancha.
                                    maxShown: bar.vertical ? 1 : 4
                                    showSummary: !bar.vertical
                                    agents: bar.agents
                                    colors: bar.c
                                    extras: bar.foodiesConfig.extras === true
                                    open: bar.panel === "agents"
                                    running: Motion.enabled
                                    onClicked: bar.open("agents")
                                }
                            }

                            // Isla: lo de la derecha (abajo); el botón de forma y el de energía, un poco más separados.
                            Grid {
                                id: islandRight
                                visible: bar.island && (bar.vertical ? implicitHeight : implicitWidth) > 1 + 2 + 6 + 2
                                columns: bar.vertical ? 1 : 64
                                horizontalItemAlignment: Grid.AlignHCenter
                                verticalItemAlignment: Grid.AlignVCenter
                                spacing: 2
                                Rectangle { width: bar.vertical ? 18 : 1; height: bar.vertical ? 1 : 18; color: bar.notchTrack }
                                Item { width: bar.vertical ? 1 : 6; height: bar.vertical ? 6 : 1 }
                                Bell { inNotch: true }
                                Repeater {
                                    model: bar.island ? bar.modules.right : []
                                    delegate: Group {
                                        required property var modelData
                                        mods: modelData; inNotch: true; extraL: roundOnly ? 6 : 0
                                    }
                                }
                            }
                        }
                    }

                    // Lo que se despliega: la fecha larga al pasar el mouse, o el panel elegido.
                    Rectangle {
                        id: panelCard
                        readonly property real pad: bar.notchOn ? 0 : 16
                        x: bar.vertical ? (bar.edge === "right" ? 0 : header.width + content.gap) : (content.width - width) / 2
                        y: bar.vertical ? (content.height - height) / 2
                            : bar.edge === "bottom" ? content.shift : header.height + content.gap
                        visible: panelLoader.active && panelLoader.item !== null
                        width: (panelLoader.item ? panelLoader.item.width : 0) + 2 * pad
                        height: (panelLoader.item ? panelLoader.item.height : 0) + (bar.notchOn ? 0 : 12)
                        radius: Style.r(bar.notchOn ? 0 : 26)
                        color: Style.pixel ? "transparent" : (bar.notchOn ? "transparent" : bar.notch)
                        StyleEdge { c: bar.c; visible: !bar.notchOn && (Style.glass || Style.pixel) }
                        StyleShadow { c: bar.c; visible: !bar.notchOn && Style.pixel; fill: bar.notchOn ? "transparent" : bar.notch }
                        Loader {
                            id: panelLoader
                            x: panelCard.pad
                            y: bar.notchOn ? 0 : 12
                            active: bar.panel !== "" || bar.hover
                            sourceComponent: bar.panel === "cal" ? calPanel
                                : bar.panel === "media" ? mediaPanel
                                : bar.panel === "wifi" ? wifiPanel
                                : bar.panel === "bt" ? btPanel
                                : bar.panel === "vol" ? volPanel
                                : bar.panel === "sys" ? sysPanel
                                : bar.panel === "agents" ? agentsPanel
                                : bar.panel === "notif" ? notifPanel
                                : detailPanel
                            // La entrada del panel: baja 8 px y aparece (`@keyframes drop`).
                            onLoaded: if (Motion.enabled) dropIn.restart()
                            NumberAnimation {
                                id: dropIn
                                target: panelLoader.item; property: "opacity"; from: 0; to: 1
                                duration: 320; easing.type: Easing.BezierSpline; easing.bezierCurve: Motion.emphasized
                            }
                        }
                    }
                }
            }
        }

        // Una oreja del notch: cuadrado de 16 menos un cuarto de círculo. `corner` es la esquina que queda
        // llena (la que toca el borde y el notch): `tl`, `tr`, `bl` o `br`; el círculo sale de la opuesta.
        component Ear: Canvas {
            property string corner: "tr"
            width: 16
            height: 16
            onCornerChanged: requestPaint()
            onPaint: {
                const ctx = getContext("2d");
                ctx.reset();
                ctx.fillStyle = bar.notch;
                ctx.fillRect(0, 0, 16, 16);
                ctx.globalCompositeOperation = "destination-out";
                ctx.beginPath();
                ctx.arc(corner.charAt(1) === "l" ? 16 : 0, corner.charAt(0) === "t" ? 16 : 0, 16, 0, 2 * Math.PI);
                ctx.closePath();
                ctx.fill();
            }
            Connections { target: bar; function onNotchChanged() { requestPaint(); } }
        }

        // --- Paneles ---

        // Al pasar el mouse: la fecha larga.
        Component {
            id: detailPanel
            Column {
                spacing: 2
                bottomPadding: 12
                Label {
                    anchors.horizontalCenter: parent.horizontalCenter
                    text: Tr.locale.toString(bar.now, Locale.LongFormat).replace(/ \d+:\d+(:\d+)?.*$/, "")
                    size: 14; color: bar.notchText
                }
                Label {
                    anchors.horizontalCenter: parent.horizontalCenter
                    text: bar.weather ? Tr.t("topbar-detail-hint-weather", { weather: bar.weather.description || "", feels: Math.round(bar.weather.apparent) })
                        : Tr.t("topbar-detail-hint")
                    size: 12; color: bar.notchTextVariant
                }
            }
        }

        // El título de un panel con su interruptor.
        component PanelHeader: Item {
            property string title: ""
            property bool on: false
            property bool hasSwitch: true
            signal toggled()
            width: parent.width
            height: 32
            Label { x: 4; anchors.verticalCenter: parent.verticalCenter; text: parent.title; size: 16; weight: Font.Medium; color: bar.notchText }
            M3Switch {
                visible: parent.hasSwitch
                anchors { right: parent.right; rightMargin: 4; verticalCenter: parent.verticalCenter }
                on: parent.on
                label: parent.title
                onToggled: parent.toggled()
            }
        }

        // El interruptor de Material 3 (52 × 32).
        component M3Switch: Rectangle {
            id: sw
            property bool on: false
            property string label: ""
            signal toggled()
            width: 52
            height: 32
            radius: Style.r(16)
            color: on ? bar.c.primary : bar.notchTrack
            border.width: 2
            border.color: on ? bar.c.primary : bar.c.outline
            Accessible.role: Accessible.CheckBox
            Accessible.checkable: true
            Accessible.checked: on
            Accessible.name: label
            Rectangle {
                readonly property real knob: sw.on ? 24 : 16
                width: knob; height: knob; radius: Style.r(12)
                anchors.verticalCenter: parent.verticalCenter
                x: sw.on ? sw.width - 5 - knob : 5
                color: sw.on ? bar.c.onPrimary : bar.c.outline
                Behavior on x { NumberAnimation { duration: Motion.fast } }
            }
            MouseArea { anchors.fill: parent; cursorShape: Qt.PointingHandCursor; onClicked: sw.toggled() }
        }

        // Un botón ancho de 40 de alto al pie de un panel.
        component WideButton: Rectangle {
            id: wb
            transform: Translate { x: Style.press(wbArea.pressed); y: Style.press(wbArea.pressed) }   // pixel art: se hunde al apretar
            property string text: ""
            signal clicked()
            width: parent.width
            height: 40
            radius: Style.r(20)
            color: bar.notchRaised
            Accessible.role: Accessible.Button
            Accessible.name: text
            Label { anchors.centerIn: parent; text: wb.text; size: 14; weight: Font.Medium; color: bar.notchText }
            HoverLayer { target: wb }
            MouseArea { id: wbArea; anchors.fill: parent; cursorShape: Qt.PointingHandCursor; onClicked: wb.clicked() }
        }

        // Una fila de una lista (redes, dispositivos).
        component ListRow: Rectangle {
            id: lr
            property string icon: ""
            property string name: ""
            property string meta: ""
            property bool current: false
            property bool twoLines: false
            signal clicked()
            width: parent.width
            height: twoLines ? 52 : 48
            radius: Style.r(16)
            color: current ? bar.notchActive : "transparent"
            Accessible.role: Accessible.Button
            Accessible.name: name
            Row {
                x: 12
                width: parent.width - 24
                anchors.verticalCenter: parent.verticalCenter
                spacing: 12
                Icon { anchors.verticalCenter: parent.verticalCenter; name: lr.icon; size: 18; color: lr.current ? bar.c.primary : bar.notchText }
                Column {
                    visible: lr.twoLines
                    anchors.verticalCenter: parent.verticalCenter
                    Label { text: lr.name; size: 14; color: lr.current ? bar.c.primary : bar.notchText }
                    Label { text: lr.meta; size: 12; color: bar.notchTextVariant }
                }
                Label {
                    visible: !lr.twoLines
                    anchors.verticalCenter: parent.verticalCenter
                    width: parent.width - 30 - metaText.implicitWidth - 12
                    elide: Text.ElideRight
                    text: lr.name; size: 14; color: lr.current ? bar.c.primary : bar.notchText
                }
                Label { id: metaText; visible: !lr.twoLines; anchors.verticalCenter: parent.verticalCenter; text: lr.meta; size: 12; color: bar.notchTextVariant }
            }
            HoverLayer { target: lr }
            MouseArea { anchors.fill: parent; cursorShape: Qt.PointingHandCursor; onClicked: lr.clicked() }
        }

        // Calendario del mes.
        Component {
            id: calPanel
            Column {
                width: 380
                spacing: 14
                topPadding: 4
                bottomPadding: 18
                readonly property date first: new Date(bar.now.getFullYear(), bar.now.getMonth(), 1)
                readonly property int lead: (first.getDay() + 6) % 7   // lunes primero
                readonly property int days: new Date(bar.now.getFullYear(), bar.now.getMonth() + 1, 0).getDate()
                Item {
                    width: parent.width - 8; x: 4; height: 20
                    Label {
                        anchors.verticalCenter: parent.verticalCenter
                        text: { const s = Tr.locale.toString(bar.now, "MMMM yyyy"); return s.charAt(0).toUpperCase() + s.slice(1); }
                        size: 16; weight: Font.Medium; color: bar.notchText
                    }
                    Label {
                        anchors { right: parent.right; verticalCenter: parent.verticalCenter }
                        text: { const s = Tr.locale.toString(bar.now, "dddd d"); return s.charAt(0).toUpperCase() + s.slice(1); }
                        size: 12; color: bar.notchTextVariant
                    }
                }
                Grid {
                    id: grid
                    x: 4
                    columns: 7
                    columnSpacing: 2
                    rowSpacing: 2
                    readonly property real cell: (372 - 6 * 2) / 7
                    Repeater {
                        model: 7
                        delegate: Label {
                            required property int index
                            width: grid.cell; height: 24
                            horizontalAlignment: Text.AlignHCenter; verticalAlignment: Text.AlignVCenter
                            // L M M J V S D: las iniciales de los días, del catálogo (empieza el lunes).
                            text: Tr.t("topbar-weekdays").split(" ")[index] || ""
                            size: 11; weight: Font.DemiBold; color: bar.notchTextVariant
                        }
                    }
                    Repeater {
                        model: parent.parent.lead + parent.parent.days
                        delegate: Rectangle {
                            required property int index
                            readonly property int day: index - grid.parent.lead + 1
                            readonly property bool today: day === bar.now.getDate()
                            width: grid.cell; height: 36; radius: Style.r(18)
                            color: today ? bar.c.primary : "transparent"
                            Label {
                                anchors.centerIn: parent
                                visible: parent.day > 0
                                text: parent.day; size: 13
                                color: parent.today ? bar.c.onPrimary : bar.notchText
                            }
                        }
                    }
                }
                // El pronóstico: hoy y los dos días que siguen.
                Rectangle { visible: bar.weather !== null; x: 4; width: 372; height: 1; color: bar.notchTrack }
                Row {
                    visible: bar.weather !== null
                    x: 4
                    spacing: 8
                    Repeater {
                        model: bar.weather ? (bar.weather.daily || []).slice(0, 3) : []
                        delegate: Rectangle {
                            required property var modelData
                            required property int index
                            width: (372 - 16) / 3
                            height: dayColumn.implicitHeight + 20
                            radius: Style.r(16)
                            color: bar.notchRaised
                            Column {
                                id: dayColumn
                                anchors.centerIn: parent
                                spacing: 4
                                Label {
                                    anchors.horizontalCenter: parent.horizontalCenter
                                    text: index === 0 ? Tr.t("topbar-today")
                                        : Tr.locale.toString(new Date(modelData.date + "T12:00:00"), "ddd").replace(/\./g, "")
                                    size: 12; color: bar.notchTextVariant
                                }
                                Icon { anchors.horizontalCenter: parent.horizontalCenter; name: bar.weatherIcon(modelData.icon); size: 20; color: bar.notchText }
                                Label {
                                    anchors.horizontalCenter: parent.horizontalCenter
                                    text: Tr.t("topbar-weather-range", { high: Math.round(modelData.high), low: Math.round(modelData.low) })
                                    size: 13; weight: Font.Medium; color: bar.notchText
                                }
                            }
                        }
                    }
                }
            }
        }

        // Los agentes (artboard «Mascotas de IA»): el panel trae su relleno; el fondo es el del notch.
        Component {
            id: agentsPanel
            AgentsPanel {
                agents: bar.agents
                colors: Object.assign({}, bar.c, { panel: "transparent" })
                extras: bar.foodiesConfig.extras === true
                running: Motion.enabled
                onActivated: a => {
                    bar.panel = "";
                    bar.foo.act(["agent", "focus", "--agent", a.agent, "--session", a.session]);
                }
            }
        }

        // El centro de notificaciones (artboard «NotifyOSD»), con los colores del notch.
        Component {
            id: notifPanel
            NotificationCenterContent {
                notify: bar.notify
                palette_: bar.c
                textColor: bar.notchText
                textVariantColor: bar.notchTextVariant
                raisedColor: bar.notchRaised
                trackColor: bar.notchTrack
            }
        }

        // Música.
        Component {
            id: mediaPanel
            Column {
                width: 380
                spacing: 14
                topPadding: 4
                bottomPadding: 18
                readonly property var p: bar.player
                Row {
                    x: 4
                    spacing: 14
                    Rectangle {
                        width: 88; height: 88; radius: Style.r(20)
                        color: bar.c.tertiaryContainer
                        clip: true
                        Icon { anchors.centerIn: parent; visible: art.status !== Image.Ready; name: "music"; size: 36; strokeWidth: 1.8; color: bar.c.onTertiaryContainer }
                        Image {
                            id: art
                            anchors.fill: parent
                            visible: status === Image.Ready
                            source: parent.parent.parent.p && parent.parent.parent.p.art_url ? parent.parent.parent.p.art_url : ""
                            fillMode: Image.PreserveAspectCrop
                            asynchronous: true
                        }
                    }
                    Column {
                        anchors.verticalCenter: parent.verticalCenter
                        width: 380 - 8 - 88 - 14
                        spacing: 2
                        readonly property var p: bar.player
                        Label { text: parent.p ? parent.p.name : ""; size: 12; color: bar.notchTextVariant }
                        Label { width: parent.width; elide: Text.ElideRight; text: parent.p ? (parent.p.title || "") : ""; size: 18; weight: Font.Medium; color: bar.notchText }
                        Label {
                            width: parent.width; elide: Text.ElideRight; size: 14; color: bar.notchTextVariant
                            text: parent.p ? [parent.p.artist, parent.p.album].filter(x => !!x).join(" · ") : ""
                        }
                    }
                }
                Column {
                    x: 4
                    width: 372
                    spacing: 6
                    readonly property real length: bar.player && bar.player.length_us ? bar.player.length_us / 1000000 : 0
                    readonly property real position: bar.player && bar.media ? bar.media.positionOf(bar.player) : 0
                    function clock(s) { s = Math.max(0, Math.floor(s)); return Math.floor(s / 60) + ":" + String(s % 60).padStart(2, "0"); }
                    // Pixel art: 30 bloques de 8 px (artboard TopbarPixel).
                    PixelBlocks {
                        width: parent.width; height: 8; count: 30
                        ratio: parent.length > 0 ? Math.min(1, parent.position / parent.length) : 0
                        on: bar.c.primary; off: bar.c.outlineVariant
                    }
                    Rectangle {
                        visible: !Style.pixel
                        width: parent.width; height: 6; radius: Style.r(3); color: bar.notchTrack; clip: true
                        Rectangle {
                            height: 6; radius: Style.r(3); color: bar.c.primary
                            width: parent.parent.length > 0 ? parent.width * Math.min(1, parent.parent.position / parent.parent.length) : 0
                        }
                    }
                    Item {
                        width: parent.width; height: 14
                        Label { text: parent.parent.clock(parent.parent.position); size: 11; color: bar.notchTextVariant }
                        Label { anchors.right: parent.right; text: parent.parent.clock(parent.parent.length); size: 11; color: bar.notchTextVariant }
                    }
                }
                Row {
                    anchors.horizontalCenter: parent.horizontalCenter
                    spacing: 16
                    RoundButton {
                        anchors.verticalCenter: parent.verticalCenter
                        implicitWidth: 44; implicitHeight: 44
                        color: bar.notchRaised; fg: bar.notchText
                        icon: "skip-previous"; iconSize: 18
                        label: Tr.t("topbar-media-previous")
                        onClicked: bar.media.skipPrevious()
                    }
                    Rectangle {
                        id: playBtn
                        width: 64; height: 52; radius: Style.r(20)
                        color: bar.c.primary
                        Accessible.role: Accessible.Button
                        Accessible.name: bar.playing ? Tr.t("topbar-media-pause") : Tr.t("topbar-media-play")
                        Icon { anchors.centerIn: parent; name: bar.playing ? "pause-fill" : "play"; filled: true; size: 20; color: bar.c.onPrimary }
                        HoverLayer { target: playBtn }
                        MouseArea { anchors.fill: parent; cursorShape: Qt.PointingHandCursor; onClicked: bar.media.playPause() }
                    }
                    RoundButton {
                        anchors.verticalCenter: parent.verticalCenter
                        implicitWidth: 44; implicitHeight: 44
                        color: bar.notchRaised; fg: bar.notchText
                        icon: "skip-next"; iconSize: 18
                        label: Tr.t("topbar-media-next")
                        onClicked: bar.media.skipNext()
                    }
                }
            }
        }

        // Wi-Fi.
        Component {
            id: wifiPanel
            Column {
                width: 360
                spacing: 10
                topPadding: 4
                bottomPadding: 18
                Component.onCompleted: if (bar.net.wifi_enabled) { bar.foo.requestWifiList(false); bar.foo.requestWifiList(true); }
                PanelHeader { title: Tr.t("topbar-wifi"); on: bar.net.wifi_enabled; onToggled: bar.foo.toggleWifi() }
                Column {
                    visible: bar.net.wifi_enabled
                    width: parent.width
                    spacing: 2
                    Repeater {
                        model: bar.foo.wifiList.slice(0, 6)
                        delegate: ListRow {
                            required property var modelData
                            icon: "wifi"
                            name: modelData.ssid
                            current: modelData.in_use
                            meta: modelData.in_use ? Tr.t("topbar-wifi-connected")
                                : (modelData.security !== "" ? Tr.t("topbar-wifi-secured") : Tr.t("topbar-wifi-open"))
                            onClicked: {
                                if (modelData.in_use) bar.foo.disconnectWifi();
                                else if (modelData.security === "" || modelData.known) bar.foo.connectWifi(modelData.ssid, "");
                                else bar.foo.openSettings("network");
                            }
                        }
                    }
                }
                Label {
                    visible: !bar.net.wifi_enabled
                    x: 4; text: Tr.t("topbar-wifi-is-off"); size: 13; color: bar.notchTextVariant
                }
                WideButton { text: Tr.t("topbar-network-settings"); onClicked: { bar.panel = ""; bar.foo.openSettings("network"); } }
            }
        }

        // Bluetooth.
        Component {
            id: btPanel
            Column {
                width: 360
                spacing: 10
                topPadding: 4
                bottomPadding: 18
                PanelHeader { title: Tr.t("topbar-bluetooth"); on: bar.bt.powered; onToggled: bar.foo.toggleBluetooth() }
                Column {
                    visible: bar.bt.powered
                    width: parent.width
                    spacing: 2
                    Repeater {
                        model: (bar.bt.paired || []).slice(0, 6)
                        delegate: ListRow {
                            required property var modelData
                            twoLines: true
                            icon: "bluetooth"
                            name: modelData.name
                            current: modelData.connected
                            meta: modelData.connected
                                ? (modelData.battery !== null && modelData.battery !== undefined
                                    ? Tr.t("topbar-bluetooth-connected-battery", { battery: modelData.battery })
                                    : Tr.t("topbar-bluetooth-connected"))
                                : Tr.t("topbar-bluetooth-paired")
                            onClicked: modelData.connected ? bar.foo.disconnectBluetooth(modelData.address) : bar.foo.connectBluetooth(modelData.address)
                        }
                    }
                }
                Label {
                    visible: !bar.bt.powered
                    x: 4; text: Tr.t("topbar-bluetooth-is-off"); size: 13; color: bar.notchTextVariant
                }
                WideButton { text: Tr.t("topbar-bluetooth-settings"); onClicked: { bar.panel = ""; bar.foo.openSettings("bluetooth"); } }
            }
        }

        // Volumen: la salida y el micrófono.
        component LevelRow: Column {
            id: level
            property string title: ""
            property int value: 0
            property string down: ""
            property string up: ""
            signal minus()
            signal plus()
            width: parent.width
            spacing: 8
            Item {
                x: 4; width: parent.width - 8; height: 18
                Label { anchors.verticalCenter: parent.verticalCenter; text: level.title; size: 14; color: bar.notchText }
                Label { anchors { right: parent.right; verticalCenter: parent.verticalCenter } text: level.value + "%"; size: 13; color: bar.notchTextVariant }
            }
            Row {
                width: parent.width
                spacing: 4
                RoundButton { color: "transparent"; fg: bar.notchText; icon: "minus"; iconSize: 16; label: level.down; onClicked: level.minus() }
                Rectangle {
                    anchors.verticalCenter: parent.verticalCenter
                    width: parent.width - 2 * 32 - 8; height: 16; radius: Style.r(8)
                    color: Style.pixel ? "transparent" : bar.c.secondaryContainer
                    clip: true
                    // Pixel art: 20 bloques (artboard TopbarPixel).
                    PixelBlocks { anchors.fill: parent; ratio: Math.min(100, level.value) / 100; on: bar.c.primary; off: bar.c.surfaceContainerHighest }
                    Rectangle { visible: !Style.pixel; height: 16; radius: Style.r(8); color: bar.c.primary; width: parent.width * Math.min(100, level.value) / 100 }
                }
                RoundButton { color: "transparent"; fg: bar.notchText; icon: "plus"; iconSize: 16; label: level.up; onClicked: level.plus() }
            }
        }

        Component {
            id: volPanel
            Column {
                width: 360
                spacing: 14
                topPadding: 4
                bottomPadding: 18
                LevelRow {
                    title: Tr.t("topbar-volume-output"); value: bar.audio.volume
                    down: Tr.t("topbar-volume-down"); up: Tr.t("topbar-volume-up")
                    onMinus: bar.foo.changeVolume(-5)
                    onPlus: bar.foo.changeVolume(5)
                }
                LevelRow {
                    readonly property var mic: bar.audio.mic || null
                    visible: mic !== null && mic.available === true
                    title: Tr.t("topbar-volume-mic"); value: mic ? mic.volume : 0
                    down: Tr.t("topbar-mic-down"); up: Tr.t("topbar-mic-up")
                    onMinus: bar.foo.act(["mic", "down", "5"])
                    onPlus: bar.foo.act(["mic", "up", "5"])
                }
                WideButton { text: Tr.t("topbar-sound-mixer"); onClicked: { bar.panel = ""; bar.foo.openSettings("sound"); } }
            }
        }

        // Sistema.
        Component {
            id: sysPanel
            Column {
                width: 360
                spacing: 12
                topPadding: 4
                bottomPadding: 18
                readonly property var s: bar.stats
                readonly property var rows: {
                    const r = [];
                    if (!s) return r;
                    r.push({ label: Tr.t("topbar-sys-cpu"), value: s.cpu.percent + "%", p: s.cpu.percent });
                    if (s.memory && s.memory.percent !== undefined)
                        r.push({ label: Tr.t("topbar-sys-memory"), value: s.memory.percent + "%", p: s.memory.percent });
                    if (s.temperature !== null)
                        r.push({ label: Tr.t("topbar-sys-temperature"), value: Math.round(s.temperature) + " °C", p: Math.min(100, s.temperature) });
                    const d = s.snapshot.disk;
                    if (d && d.percent !== undefined)
                        r.push({ label: Tr.t("topbar-sys-disk", { path: d.path || "/" }), value: d.percent + "%", p: d.percent });
                    return r;
                }
                Label { x: 4; text: Tr.t("topbar-sys-title"); size: 16; weight: Font.Medium; color: bar.notchText }
                Repeater {
                    model: parent.rows
                    delegate: Column {
                        required property var modelData
                        x: 4
                        width: 352
                        spacing: 6
                        Item {
                            width: parent.width; height: 16
                            Label { text: modelData.label; size: 13; color: bar.notchText }
                            Label { anchors.right: parent.right; text: modelData.value; size: 13; color: bar.notchTextVariant }
                        }
                        // Pixel art: 25 bloques de 8 px (artboard TopbarPixel).
                        PixelBlocks {
                            width: parent.width; height: 8; count: 25
                            ratio: Math.max(0, Math.min(100, modelData.p)) / 100
                            on: modelData.p > 85 ? bar.c.error : bar.c.primary; off: bar.c.outlineVariant
                        }
                        Rectangle {
                            visible: !Style.pixel
                            width: parent.width; height: 6; radius: Style.r(3); color: bar.notchTrack; clip: true
                            Rectangle { height: 6; radius: Style.r(3); width: parent.width * Math.max(0, Math.min(100, modelData.p)) / 100; color: modelData.p > 85 ? bar.c.error : bar.c.primary }
                        }
                    }
                }
                Label {
                    x: 4
                    readonly property var load: parent.s && parent.s.cpu.load ? parent.s.cpu.load : null
                    readonly property var up: parent.s ? parent.s.snapshot.uptime_seconds : undefined
                    visible: text !== ""
                    text: {
                        const parts = [];
                        if (up !== undefined && up !== null) parts.push(Tr.t("topbar-sys-uptime", { uptime: bar.uptimeText(up) }));
                        if (load) parts.push(Tr.t("topbar-sys-load", { load: load.map(x => Tr.locale.toString(x, "f", 2)).join(" ") }));
                        return parts.join(" · ");
                    }
                    size: 12; color: bar.notchTextVariant
                }
            }
        }
    }

    // «3 h 12 min», «45 min» o «2 d 5 h».
    function uptimeText(seconds) {
        const d = Math.floor(seconds / 86400), h = Math.floor(seconds % 86400 / 3600), m = Math.floor(seconds % 3600 / 60);
        if (d > 0) return Tr.t("power-uptime-days", { days: d, hours: h });
        if (h > 0) return Tr.t("power-uptime-hours", { hours: h, minutes: m });
        return Tr.t("power-uptime-minutes", { minutes: m });
    }
}
