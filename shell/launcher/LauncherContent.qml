// El contenido del lanzador, copiado de los artboards «Launcher» (aplicaciones, emojis, paquetes) y
// «LauncherInstall» (instalar con polkit dentro del lanzador y el portapapeles de cliphist): una
// tarjeta de 640 px, radio 28, relleno 16 y 8 entre las partes (campo de búsqueda, pestañas,
// resultados, pie). Sin una instalación en curso mide 560 de alto, como «Launcher»; con una, se
// agranda para mostrarla, como «LauncherInstall».
//
// Solo dibuja: los resultados, la búsqueda y las acciones vienen de `foo` (FooClient o, en la hoja de
// pruebas, uno de mentira) y la instalación de `job` (PackageJob.qml). No usa Quickshell, así
// launcher-sheet.qml lo dibuja sin sesión. Ver docs/launcher.md y docs/adr/0016-launcher-from-design.md.
import QtQuick
import QtQuick.Effects
import "../settings/m3" as M3
import "LauncherIcons.js" as Icons
import "../"

Item {
    id: root
    // El panel de afuera: la ventana le pide a niri el desenfoque de lo de atrás (vidrio).
    readonly property Item blurPanel: card

    // config, launcherTab, launcherItems, launcherNote, launcherTotal, searchLauncher(q), act(args),
    // runItem(item), closeLauncher().
    required property var foo
    required property var colors
    // La instalación en curso (PackageJob.qml): active, name, verb, state, progress, lines, log,
    // authPending, authFailed, authUser, start(item, verb), cancel(), dismiss(), submit(pw).
    property var job: null
    // ¿Está cliphist? Sin él no hay pestaña Portapapeles.
    property bool clipboardAvailable: false
    // El ícono de una aplicación (solo con `launcher.extras`): lo da Launcher.qml con Quickshell.
    property var iconFor: null

    readonly property var cfg: foo.config && foo.config.launcher ? foo.config.launcher : ({})
    readonly property bool extras: cfg.extras === true
    // Las pestañas del diseño, Portapapeles si hay cliphist, y las de `launcher.extras` al final.
    readonly property var tabs: {
        let list = ["apps", "emoji", "packages"];
        if (cfg.clipboard !== false && clipboardAvailable) list.push("clipboard");
        if (extras) list = list.concat(["windows", "files"]);
        return list;
    }
    // Con cuatro pestañas o más rige «LauncherInstall»: pestañas de 60, íconos de 22, filas de 68.
    readonly property bool dense: tabs.length >= 4
    readonly property string tab: tabs.indexOf(foo.launcherTab) >= 0 ? foo.launcherTab
        : (tabs.indexOf(cfg.tab) >= 0 ? cfg.tab : "apps")
    readonly property var items: foo.launcherItems || []
    property int current: 0
    property alias query: input.text

    // Los colores con los nombres del artboard (`palette()`).
    // Lo elegido (la fila, la celda, la pestaña): `secondaryContainer`; en pixel art, `primary` lleno
    // con su texto encima (artboard LauncherPixel).
    readonly property color selBg: Style.pixel ? c.primary : c.secondaryContainer
    function selFg(sel, normal) { return Style.pixel && sel ? c.onPrimary : normal; }
    readonly property var c: ({
        container: colors.surfaceContainerHigh, tile: colors.surfaceContainerHighest,
        outlineVariant: colors.outlineVariant, outline: colors.outline,
        onSurface: colors.onSurface, onSurfaceVariant: colors.onSurfaceVariant,
        primary: colors.primary, onPrimary: colors.onPrimary,
        secondaryContainer: colors.secondaryContainer, onSecondaryContainer: colors.onSecondaryContainer,
        primaryContainer: colors.primaryContainer, onPrimaryContainer: colors.onPrimaryContainer,
        tertiaryContainer: colors.tertiaryContainer, jobBg: colors.surfaceContainer,
        logBg: colors.surfaceContainerLowest, error: colors.error, success: colors.success,
        focus: Style.focusColor(colors)   // según `theme.style` (Style.qml)
    })
    // Los cinco tonos de las iniciales, en el orden del artboard.
    readonly property var tints: [
        [colors.primaryContainer, colors.onPrimaryContainer],
        [colors.tertiaryContainer, colors.onTertiaryContainer],
        [colors.secondaryContainer, colors.onSecondaryContainer],
        [colors.cyanContainer, colors.onCyanContainer],
        [colors.oliveContainer, colors.onOliveContainer]
    ]
    readonly property string mono: Qt.fontFamilies().indexOf("Roboto Mono") >= 0 ? "Roboto Mono" : "monospace"   // i18n: no (fuente)

    // La instalación: `idle`, `waiting` (esperando a polkit), `auth` (pide la contraseña), `working`,
    // `done` o `failed`.
    readonly property string phase: !job || !job.active ? "idle"
        : (job.state === "running" ? (job.authPending ? "auth" : ((job.lines || []).length > 1 ? "working" : "waiting"))
        : job.state)
    readonly property bool busy: phase === "waiting" || phase === "auth" || phase === "working"
    readonly property bool showJob: tab === "packages" && phase !== "idle"
    // Lo que se instaló o quitó en esta sesión del lanzador (la búsqueda de paquetes se guarda un rato
    // en food y todavía no lo sabe).
    property var changed: ({})

    // Medidas del artboard.
    readonly property int tabHeight: dense ? 60 : 64
    readonly property int headerHeight: 56 + 8 + tabHeight + 1 + 8
    readonly property int footerHeight: 32
    readonly property int fixedBody: 560 - 32 - headerHeight - 8 - footerHeight
    // Lo que miden los resultados: la lista, la cuadrícula o el aviso (con 24 arriba y abajo).
    readonly property int listNatural: 4 + (grid.visible ? grid.contentHeight - 4
        : (items.length > 0 ? listView.contentHeight : (noteText.visible ? noteText.implicitHeight + 48 : 0)))
    // «Launcher» (tres pestañas) mide siempre 560; «LauncherInstall» (cuatro) se ajusta a lo que hay,
    // hasta esos mismos 560. Con una instalación, la lista se ajusta y la tarjeta crece.
    readonly property int bodyHeight: showJob || dense ? Math.min(listNatural, fixedBody) : fixedBody
    readonly property int cardHeight: 32 + headerHeight + bodyHeight + (showJob ? 12 + jobBox.height : 0) + 8 + footerHeight

    implicitWidth: 640
    implicitHeight: cardHeight
    LayoutMirroring.enabled: Tr.rtl
    LayoutMirroring.childrenInherit: true

    function tabLabel(id) { return Tr.t("launcher-tab-" + id); }
    function bright(color, factor) {
        return Qt.rgba(Math.min(1, color.r * factor), Math.min(1, color.g * factor), Math.min(1, color.b * factor), color.a);
    }
    function installed(item) {
        const p = item.package || {};
        return changed[p.name] !== undefined ? changed[p.name] : p.installed === true;
    }
    function repoLabel(p) {
        // Los remotos de Flatpak se ven con mayúscula, como en el artboard («Flathub»).
        if (p.source === "flatpak" && p.repo) return p.repo.charAt(0).toUpperCase() + p.repo.slice(1);
        return p.repo || "";
    }

    // Abre en blanco: el campo vacío, lo primero elegido y la búsqueda de la pestaña.
    function reset() {
        input.text = "";
        current = 0;
        foo.searchLauncher("");
        focusInput();
    }
    function focusInput() {
        if (phase === "auth" && showJob) jobView.focusPassword();
        else input.forceActiveFocus();
    }
    ParallelAnimation {
        id: tabFade
        NumberAnimation { target: body; property: "opacity"; from: 0; to: 1; duration: Motion.tabsMs; easing.type: Motion.easeIn; easing.bezierCurve: Motion.curve }
        NumberAnimation { target: bodyShift; property: "y"; from: Motion.slide / 2; to: 0; duration: Motion.tabsMs; easing.type: Motion.easeIn; easing.bezierCurve: Motion.curve }
    }
    function selectTab(id) {
        if (tabs.indexOf(id) < 0) return;
        foo.launcherTab = id;
        current = 0;
        debounce.restart();
        focusInput();
    }
    function activate(index) {
        const item = items[index];
        if (!item) return;
        if (item.kind === "package") {
            if (!installed(item)) {
                if (!busy && job) job.start(item, "install");
            } else if (extras) {
                foo.runItem(item);   // la información del paquete, en un terminal
            }
            return;
        }
        foo.runItem(item);
    }
    function remove(item) {
        if (busy || !job) return;
        // Recién instalado en esta sesión: food todavía no lo sabe y no trajo cómo quitarlo.
        const p = item.package || {};
        const secondary = item.secondary || ["package", "remove"].concat(p.source === "flatpak" ? ["--flatpak"] : [], [p.name]);
        job.start(Object.assign({}, item, { secondary: secondary }), "remove");
    }
    // El menú del clic derecho en una aplicación: fijarla o sacarla del dock (`foo dock pin|unpin`).
    property var menuApp: null
    property real menuX: 0
    property real menuY: 0
    function appId(item) { return item && item.action && item.action[0] === "launch" ? (item.action[1] || "") : ""; }
    function isPinned(id) {
        const list = (foo.config && foo.config.dock && foo.config.dock.pinned) || [];
        const bare = s => String(s).replace(/\.desktop$/, "");
        return list.some(p => bare(p) === bare(id));
    }
    function openAppMenu(item, x, y) {
        menuX = x;
        menuY = y;
        menuApp = item;
    }
    function deleteClip(index) {
        const item = items[index];
        if (!item || !item.secondary) return;
        foo.act(item.secondary);
        refresh.restart();
    }

    onItemsChanged: {
        current = Math.min(current, Math.max(0, items.length - 1));
        menuApp = null;
        if (tabArmed) tabArrived();
    }
    onTabChanged: {
        current = 0;
        debounce.restart();
        // Los resultados de la pestaña nueva entran con un fundido (`animations.tabs`), recién cuando
        // llegan: hasta ahí el cuerpo queda vacío, así no se ve la lista de la pestaña anterior.
        if (Motion.tabsMs > 0) {
            tabFade.stop();
            body.opacity = 0;
            tabWaiting = true;
            tabArmed = false;
            tabGiveUp.restart();
        }
    }
    // Cambió la pestaña y el cuerpo espera los resultados nuevos (`tabArmed`: ya se pidieron).
    property bool tabWaiting: false
    property bool tabArmed: false
    function tabArrived() {
        if (!tabWaiting) return;
        tabWaiting = false;
        tabArmed = false;
        tabGiveUp.stop();
        tabFade.restart();
    }
    // Si food no contesta, el cuerpo vuelve igual.
    Timer {
        id: tabGiveUp
        interval: 1200
        onTriggered: root.tabArrived()
    }
    // Al terminar una instalación se anota, así la fila muestra «Instalado» sin esperar a food.
    onPhaseChanged: {
        if (phase === "done" && job) {
            const next = Object.assign({}, changed);
            next[job.name] = job.verb === "install";
            changed = next;
        }
        if (phase === "auth") jobView.focusPassword();
        else if (phase !== "idle" && !input.activeFocus) input.forceActiveFocus();
    }

    // Los paquetes consultan la red (el AUR): se espera un poco más para no pedir de más. Los de los
    // repositorios salen enseguida (búsqueda rápida), así que no hace falta esperar tanto.
    Timer {
        id: debounce
        interval: root.tab === "packages" ? 180 : 40
        onTriggered: {
            if (root.tabWaiting) root.tabArmed = true;
            root.foo.searchLauncher(input.text);
        }
    }
    // Después de borrar una entrada del portapapeles, la lista otra vez.
    Timer {
        id: refresh
        interval: 250
        onTriggered: root.foo.searchLauncher(input.text)
    }

    RectangularShadow {
        visible: !Style.pixel   // en pixel art, la sombra dura (StyleShadow)
        anchors.fill: card
        radius: card.radius
        offset.y: 12
        blur: 32
        color: Qt.rgba(0, 0, 0, 0.38)
    }

    Rectangle {
        id: card
        // El borde y la sombra del estilo (`theme.style`, Style.qml).
        StyleEdge { c: root.colors }
        StyleShadow { c: root.colors; fill: root.c.container }
        width: 640
        height: root.cardHeight
        radius: Style.r(28)
        color: Style.pixel ? "transparent" : (root.c.container)
        Accessible.role: Accessible.Dialog
        Accessible.name: Tr.t("launcher-tab-apps")
        Behavior on height {
            enabled: Motion.enabled
            NumberAnimation { duration: 380; easing.type: Easing.BezierSpline; easing.bezierCurve: Motion.emphasized }
        }
        // Que un clic en la tarjeta no llegue al fondo (que cierra).
        MouseArea { anchors.fill: parent }

        // Campo de búsqueda: 56 de alto, radio 28, `tile`, lupa de 24, el texto de 16 y el cartelito
        // de los prefijos.
        Rectangle {
            id: field
            x: 16
            y: 16
            width: 608
            height: 56
            radius: Style.r(28)
            color: root.c.tile

            M3.PathIcon {
                id: lens
                x: 20
                anchors.verticalCenter: parent.verticalCenter
                size: 24
                path: Icons.search
                color: root.c.onSurfaceVariant
            }
            Rectangle {
                id: chip
                anchors { right: parent.right; rightMargin: 20; verticalCenter: parent.verticalCenter }
                width: chipText.implicitWidth + 16
                height: chipText.implicitHeight + 8
                radius: Style.r(8)
                color: root.c.container
                Text {
                    id: chipText
                    anchors.centerIn: parent
                    text: Tr.t("launcher-prefix-" + root.tab)
                    color: root.c.onSurfaceVariant
                    font { family: Fonts.family; pixelSize: 12 }
                }
            }
            TextInput {
                id: input
                anchors { left: lens.right; leftMargin: 12; right: chip.left; rightMargin: 12; verticalCenter: parent.verticalCenter }
                color: root.c.onSurface
                selectionColor: root.c.primary
                selectedTextColor: root.c.onPrimary
                font { family: Fonts.family; pixelSize: 16 }
                focus: true
                clip: true
                Accessible.role: Accessible.EditableText
                Accessible.name: Tr.t("launcher-search-" + root.tab)

                Text {
                    visible: input.text === ""
                    text: Tr.t("launcher-search-" + root.tab)
                    color: root.c.onSurface
                    opacity: 0.75
                    font: input.font
                }

                // Un prefijo al principio lleva a su pestaña y se saca del campo: `:` emojis, `!`
                // paquetes, `;` portapapeles (y, con `launcher.extras`, `w ` `f ` `e ` `p `). Si no,
                // un poco de espera entre teclas para no pedir una búsqueda por letra.
                onTextChanged: {
                    const design = /^([:!;])(.*)$/.exec(text);
                    const target = design ? { ":": "emoji", "!": "packages", ";": "clipboard" }[design[1]] : "";
                    if (design && root.tabs.indexOf(target) >= 0) {
                        if (target !== root.tab) root.selectTab(target);
                        text = design[2];
                        return;
                    }
                    const old = root.extras ? /^([wfep]) (.*)$/.exec(text) : null;
                    if (old) {
                        root.selectTab({ w: "windows", f: "files", e: "emoji", p: "packages" }[old[1]]);
                        text = old[2];
                        return;
                    }
                    root.current = 0;
                    debounce.restart();
                }
                onAccepted: root.activate(root.current)
                Keys.onEscapePressed: root.foo.closeLauncher()
                // En la cuadrícula de emojis ↑ ↓ saltan una fila y ← → un emoji; en las listas ← y →
                // mueven el cursor del texto.
                Keys.onDownPressed: root.current = Math.min(root.current + (grid.visible ? 10 : 1), root.items.length - 1)
                Keys.onUpPressed: root.current = Math.max(root.current - (grid.visible ? 10 : 1), 0)
                Keys.onLeftPressed: event => {
                    if (grid.visible) root.current = Math.max(root.current - (Tr.rtl ? -1 : 1), 0);
                    else event.accepted = false;
                }
                Keys.onRightPressed: event => {
                    if (grid.visible) root.current = Math.min(root.current + (Tr.rtl ? -1 : 1), root.items.length - 1);
                    else event.accepted = false;
                }
                Keys.onTabPressed: root.selectTab(root.tabs[(root.tabs.indexOf(root.tab) + 1) % root.tabs.length])
                Keys.onBacktabPressed: root.selectTab(root.tabs[(root.tabs.indexOf(root.tab) + root.tabs.length - 1) % root.tabs.length])
                // Supr borra la entrada elegida del portapapeles (si no hay texto para borrar a la derecha).
                Keys.onDeletePressed: event => {
                    if (root.tab === "clipboard" && cursorPosition === text.length) root.deleteClip(root.current);
                    else event.accepted = false;
                }
                Keys.onPressed: event => {
                    if (!(event.modifiers & Qt.ControlModifier)) return;
                    if (event.key >= Qt.Key_1 && event.key <= Qt.Key_9) {
                        const target = root.tabs[event.key - Qt.Key_1];
                        if (target) root.selectTab(target);
                        event.accepted = true;
                    } else if (event.key === Qt.Key_N) {
                        root.current = Math.min(root.current + 1, root.items.length - 1);
                        event.accepted = true;
                    } else if (event.key === Qt.Key_P) {
                        root.current = Math.max(root.current - 1, 0);
                        event.accepted = true;
                    }
                }
            }
        }

        // Pestañas: una grilla de columnas iguales con ícono, nombre y el indicador de 56×3, y una
        // línea de `outlineVariant` abajo.
        Item {
            id: tabBar
            x: 16
            y: field.y + field.height + 8
            width: 608
            height: root.tabHeight + 1

            Rectangle {
                anchors.bottom: parent.bottom
                width: parent.width
                height: 1
                color: root.c.outlineVariant
            }
            Repeater {
                model: root.tabs
                delegate: Item {
                    id: tabItem
                    required property string modelData
                    required property int index
                    readonly property bool selected: modelData === root.tab
                    readonly property color fg: Style.pixel ? root.selFg(selected, root.c.onSurfaceVariant) : (selected ? root.c.primary : root.c.onSurfaceVariant)
                    x: index * (tabBar.width / root.tabs.length)
                    width: tabBar.width / root.tabs.length
                    height: root.tabHeight
                    Accessible.role: Accessible.PageTab
                    Accessible.name: tabText.text
                    Accessible.selected: selected

                    // Pixel art: la pestaña elegida es un bloque `primary` lleno.
                    Rectangle {
                        visible: Style.pixel && tabItem.selected
                        anchors { fill: parent; leftMargin: 4; rightMargin: 4; topMargin: 2; bottomMargin: 6 }
                        color: root.c.primary
                    }
                    Column {
                        anchors { horizontalCenter: parent.horizontalCenter; bottom: parent.bottom }
                        spacing: 4
                        M3.PathIcon {
                            anchors.horizontalCenter: parent.horizontalCenter
                            size: root.dense ? 22 : 24
                            path: tabItem.modelData === "apps" && root.dense ? Icons.tabs.appsDense : Icons.tabs[tabItem.modelData]
                            color: tabItem.fg
                        }
                        Text {
                            id: tabText
                            anchors.horizontalCenter: parent.horizontalCenter
                            text: root.tabLabel(tabItem.modelData)
                            color: tabItem.fg
                            font { family: Fonts.family; pixelSize: root.dense ? 13 : 14; weight: Fonts.weight(Font.Medium); styleName: Fonts.style(Font.Medium)}
                        }
                        Rectangle {
                            anchors.horizontalCenter: parent.horizontalCenter
                            width: 56
                            height: 3
                            topLeftRadius: Style.r(3)
                            topRightRadius: Style.r(3)
                            color: tabItem.selected && !Style.pixel ? root.c.primary : "transparent"
                            Behavior on color { ColorAnimation { duration: Motion.tabsMs; easing.type: Motion.easeIn; easing.bezierCurve: Motion.curve } }
                        }
                    }
                    MouseArea {
                        anchors.fill: parent
                        cursorShape: Qt.PointingHandCursor
                        onClicked: root.selectTab(tabItem.modelData)
                    }
                }
            }
        }

        // Los resultados.
        Item {
            id: body
            x: 16
            y: tabBar.y + tabBar.height + 8
            width: 608
            height: root.bodyHeight
            clip: true
            // Al cambiar de pestaña, los resultados entran con un fundido corto (`animations.tabs`).
            transform: Translate { id: bodyShift }

            // Aplicaciones, paquetes y portapapeles: una lista con 2 entre filas.
            ListView {
                id: listView
                y: 4
                width: parent.width
                height: parent.height - 4
                visible: !grid.visible
                spacing: 2
                boundsBehavior: Flickable.StopAtBounds
                model: grid.visible ? [] : root.items
                currentIndex: root.current
                onCurrentIndexChanged: positionViewAtIndex(currentIndex, ListView.Contain)
                delegate: Loader {
                    required property var modelData
                    required property int index
                    width: listView.width
                    sourceComponent: modelData.kind === "package" ? packageRow
                        : (modelData.kind === "clip" ? clipRow : appRow)
                }
            }

            // Emojis: 10 columnas, celdas de 56 de alto con 4 entre ellas, radio 16 (24 al pasar el mouse).
            GridView {
                id: grid
                y: 4
                width: parent.width + 4
                height: parent.height - 4
                visible: root.items.length > 0 && root.items[0].kind === "emoji"
                cellWidth: (608 + 4) / 10
                cellHeight: 60
                boundsBehavior: Flickable.StopAtBounds
                model: visible ? root.items : []
                currentIndex: root.current
                onCurrentIndexChanged: positionViewAtIndex(currentIndex, GridView.Contain)
                delegate: Item {
                    id: cell
                    required property var modelData
                    required property int index
                    width: grid.cellWidth
                    height: grid.cellHeight
                    Rectangle {
                        width: parent.width - 4
                        height: 56
                        radius: Style.r(cellArea.containsMouse ? 24 : 16)
                        color: cell.index === root.current
                            ? (cellArea.containsMouse ? root.bright(root.selBg, 1.15) : root.selBg)
                            : "transparent"
                        Behavior on radius {
                            enabled: Motion.enabled
                            NumberAnimation { duration: 200; easing.type: Easing.BezierSpline; easing.bezierCurve: Motion.emphasized }
                        }
                        Accessible.role: Accessible.Button
                        Accessible.name: cell.modelData.subtitle || ""
                        // 28 px en el artboard: el navegador dibuja Noto Color Emoji ~18 % más grande que
                        // Qt con el mismo tamaño, así que acá van 33 para que se vean iguales.
                        Text {
                            anchors.centerIn: parent
                            text: cell.modelData.title
                            font.pixelSize: 33
                        }
                        MouseArea {
                            id: cellArea
                            anchors.fill: parent
                            hoverEnabled: true
                            cursorShape: Qt.PointingHandCursor
                            onClicked: { root.current = cell.index; root.activate(cell.index); }
                        }
                    }
                }
            }

            // Sin resultados: el aviso de food o, en Aplicaciones, «No hay aplicaciones que coincidan».
            Text {
                id: noteText
                visible: root.items.length === 0 && text !== ""
                y: 4 + 24
                width: parent.width
                horizontalAlignment: Text.AlignHCenter
                wrapMode: Text.WordWrap
                text: root.foo.launcherNote !== "" ? root.foo.launcherNote
                    : (root.tab === "apps" ? Tr.t("launcher-no-apps-match") : "")
                color: root.c.onSurfaceVariant
                font { family: Fonts.family; pixelSize: 14 }
            }
        }

        // La instalación: aparece debajo de la lista y crece (380 ms, la curva enfatizada).
        Item {
            id: jobBox
            x: 16
            y: body.y + body.height + 12
            width: 608
            height: root.showJob ? jobView.implicitHeight : 0
            visible: root.showJob
            clip: true
            LauncherJob {
                id: jobView
                width: parent.width
                colors: root.c
                mono: root.mono
                job: root.job
                phase: root.phase
                opacity: root.showJob ? 1 : 0
                Behavior on opacity {
                    enabled: Motion.enabled
                    NumberAnimation { duration: 380; easing.type: Easing.BezierSpline; easing.bezierCurve: Motion.emphasized }
                }
                onClosed: root.focusInput()
            }
        }

        // El pie: a la izquierda qué hace Enter en esta pestaña; a la derecha, los atajos.
        Item {
            id: footer
            x: 16
            y: card.height - 16 - root.footerHeight
            width: 608
            height: root.footerHeight
            Text {
                x: 8
                y: 4 + (28 - height) / 2
                width: parent.width - 16 - keysText.implicitWidth - 16
                elide: Text.ElideRight
                text: root.footerLeft()
                color: root.c.onSurfaceVariant
                font { family: Fonts.family; pixelSize: 12 }
                height: 16
                verticalAlignment: Text.AlignVCenter
            }
            Text {
                id: keysText
                anchors.right: parent.right
                anchors.rightMargin: 8
                y: 4 + (28 - height) / 2
                text: Tr.t("launcher-footer-keys", { keys: root.tabs.map((_, i) => String(i + 1)).join("/") })
                color: root.c.onSurfaceVariant
                font { family: Fonts.family; pixelSize: 12 }
                height: 16
                verticalAlignment: Text.AlignVCenter
            }
        }
    }

    function footerLeft() {
        switch (tab) {
        case "apps":
            return Tr.t("launcher-footer-apps", { count: foo.launcherTotal || items.length });
        case "emoji": {
            const e = items[current];
            if (!e || e.kind !== "emoji") return Tr.t("launcher-footer-emoji-none");
            return Tr.t(cfg.emoji === "type" ? "launcher-footer-emoji-type" : "launcher-footer-emoji-copy",
                { emoji: e.title, name: e.subtitle || "" });
        }
        case "packages":
            return Tr.t(busy ? "launcher-footer-packages-busy" : "launcher-footer-packages");
        case "clipboard":
            return Tr.t("launcher-footer-clipboard");
        case "windows":
            return Tr.t("launcher-footer-windows");
        default:
            return Tr.t("launcher-footer-files");
        }
    }

    // Una aplicación (y, con `launcher.extras`, una ventana, un archivo o un comando): 64 de alto,
    // radio 16, la inicial en un cuadrado de 40 (radio 12) con uno de los cinco tonos, el nombre (16) y
    // la descripción (14); la elegida en `secondaryContainer` con «Enter» a la derecha.
    Component {
        id: appRow
        Rectangle {
            id: row
            readonly property var item: parent ? parent.modelData : ({})
            readonly property int index: parent ? parent.index : -1
            readonly property bool selected: index === root.current
            readonly property string name: item.title || ""
            readonly property var tint: root.tints[(name.charCodeAt(0) + name.length) % root.tints.length] || root.tints[0]
            readonly property string iconSource: root.extras && root.iconFor ? root.iconFor(item) : ""
            width: parent ? parent.width : 0
            height: 64
            radius: Style.r(16)
            color: selected ? (rowArea.containsMouse ? root.bright(root.selBg, 1.12) : root.selBg) : "transparent"
            Accessible.role: Accessible.ListItem
            Accessible.name: name

            Rectangle {
                id: avatar
                x: 12
                anchors.verticalCenter: parent.verticalCenter
                width: 40
                height: 40
                radius: Style.r(12)
                color: row.iconSource !== "" ? "transparent" : row.tint[0]
                Text {
                    visible: row.iconSource === ""
                    anchors.centerIn: parent
                    text: row.name.charAt(0)
                    color: row.tint[1]
                    font { family: Fonts.family; pixelSize: 18; weight: Fonts.weight(Font.DemiBold); styleName: Fonts.style(Font.DemiBold)}
                }
                Image {
                    visible: row.iconSource !== ""
                    anchors.fill: parent
                    sourceSize: Qt.size(40, 40)
                    source: row.iconSource
                    asynchronous: true
                    fillMode: Image.PreserveAspectFit
                }
            }
            Column {
                anchors {
                    left: avatar.right; leftMargin: 16
                    right: enterHint.visible ? enterHint.left : parent.right
                    rightMargin: enterHint.visible ? 16 : 12
                    verticalCenter: parent.verticalCenter
                }
                Text {
                    width: parent.width
                    text: row.name
                    elide: Text.ElideRight
                    color: root.selFg(row.selected, root.c.onSurface)
                    font { family: Fonts.family; pixelSize: 16 }
                    height: 24
                    verticalAlignment: Text.AlignVCenter
                }
                Text {
                    width: parent.width
                    text: row.item.subtitle || ""
                    elide: Text.ElideRight
                    color: root.selFg(row.selected, root.c.onSurfaceVariant)
                    font { family: Fonts.family; pixelSize: 14 }
                    height: 20
                    verticalAlignment: Text.AlignVCenter
                }
            }
            Text {
                id: enterHint
                visible: row.selected
                anchors { right: parent.right; rightMargin: 12; verticalCenter: parent.verticalCenter }
                text: Tr.t("launcher-enter")
                color: root.selFg(row.selected, root.c.onSurfaceVariant)
                font { family: Fonts.family; pixelSize: 12 }
            }
            MouseArea {
                id: rowArea
                anchors.fill: parent
                hoverEnabled: true
                acceptedButtons: Qt.LeftButton | Qt.RightButton
                cursorShape: Qt.PointingHandCursor
                onClicked: mouse => {
                    if (mouse.button === Qt.RightButton) {
                        if (root.appId(row.item) === "") return;
                        root.current = row.index;
                        const p = row.mapToItem(root, mouse.x, mouse.y);
                        root.openAppMenu(row.item, p.x, p.y);
                        return;
                    }
                    root.current = row.index;
                    root.activate(row.index);
                }
            }
        }
    }

    // Un paquete: 72 de alto (68 en «LauncherInstall»), el nombre con el repositorio en un borde de
    // `outlineVariant`, la descripción y a la derecha «Instalado» + «Quitar», «Instalar» o «En curso…».
    Component {
        id: packageRow
        Rectangle {
            id: prow
            readonly property var item: parent ? parent.modelData : ({})
            readonly property int index: parent ? parent.index : -1
            readonly property var pkg: item.package || ({ name: item.title, repo: "", description: item.subtitle || "" })
            readonly property bool isInstalled: root.installed(item)
            readonly property bool isBusy: root.busy && root.job && root.job.name === pkg.name
            width: parent ? parent.width : 0
            height: Math.max(root.dense ? 68 : 72, texts.implicitHeight + 16)
            radius: Style.r(16)
            color: index === root.current ? root.c.tile : "transparent"
            Accessible.role: Accessible.ListItem
            Accessible.name: pkg.name

            MouseArea {
                anchors.fill: parent
                onClicked: root.current = prow.index
            }
            Column {
                id: texts
                anchors {
                    left: parent.left; leftMargin: 12
                    right: actions.left; rightMargin: 16
                    verticalCenter: parent.verticalCenter
                }
                spacing: 2
                Item {
                    width: parent.width
                    height: Math.max(nameText.height, repoChip.height)
                    Text {
                        id: nameText
                        anchors.verticalCenter: parent.verticalCenter
                        width: Math.min(implicitWidth, parent.width - repoChip.width - 8)
                        text: prow.pkg.name
                        elide: Text.ElideRight
                        color: root.c.onSurface
                        font { family: Fonts.family; pixelSize: 16 }
                        height: root.dense ? implicitHeight : 24
                        verticalAlignment: Text.AlignVCenter
                    }
                    Rectangle {
                        id: repoChip
                        visible: repoText.text !== ""
                        anchors { left: nameText.right; leftMargin: 8; verticalCenter: parent.verticalCenter }
                        width: repoText.implicitWidth + 16
                        height: repoText.implicitHeight + 6
                        radius: Style.r(8)
                        color: "transparent"
                        border.width: 1
                        border.color: root.c.outlineVariant
                        Text {
                            id: repoText
                            anchors.centerIn: parent
                            text: root.repoLabel(prow.pkg)
                            color: root.c.onSurfaceVariant
                            font { family: Fonts.family; pixelSize: 12 }
                            height: root.dense ? implicitHeight : 16
                            verticalAlignment: Text.AlignVCenter
                        }
                    }
                }
                Text {
                    width: parent.width
                    text: prow.pkg.description || ""
                    elide: Text.ElideRight
                    color: root.c.onSurfaceVariant
                    font { family: Fonts.family; pixelSize: 14 }
                    height: root.dense ? implicitHeight : 20
                    verticalAlignment: Text.AlignVCenter
                }
            }
            Row {
                id: actions
                anchors { right: parent.right; rightMargin: 12; verticalCenter: parent.verticalCenter }
                spacing: 4
                // Instalado: el cartel tonal y «Quitar».
                Rectangle {
                    visible: prow.isInstalled && !prow.isBusy
                    anchors.verticalCenter: parent.verticalCenter
                    width: installedText.implicitWidth + 24
                    height: 32
                    radius: Style.r(8)
                    color: root.c.secondaryContainer
                    Text {
                        id: installedText
                        anchors.centerIn: parent
                        text: Tr.t("launcher-package-installed")
                        color: root.c.onSecondaryContainer
                        font { family: Fonts.family; pixelSize: 14; weight: Fonts.weight(Font.Medium); styleName: Fonts.style(Font.Medium)}
                    }
                }
                LauncherButton {
                    visible: prow.isInstalled && !prow.isBusy
                    anchors.verticalCenter: parent.verticalCenter
                    text: Tr.t("launcher-package-remove")
                    padding: 12
                    fg: root.c.primary
                    focusColor: root.c.focus
                    enabled: !root.busy
                    onClicked: root.remove(prow.item)
                }
                // Lo que se está instalando: «En curso…».
                Item {
                    visible: prow.isBusy
                    anchors.verticalCenter: parent.verticalCenter
                    width: busyText.implicitWidth + 24
                    height: 32
                    Text {
                        id: busyText
                        anchors.centerIn: parent
                        text: Tr.t("launcher-package-busy")
                        color: root.c.primary
                        font { family: Fonts.family; pixelSize: 14; weight: Fonts.weight(Font.Medium); styleName: Fonts.style(Font.Medium)}
                    }
                }
                // Sin instalar: «Instalar» lleno (apagado mientras hay otra instalación).
                LauncherButton {
                    visible: !prow.isInstalled && !prow.isBusy
                    anchors.verticalCenter: parent.verticalCenter
                    text: Tr.t("launcher-package-install")
                    padding: 20
                    bg: root.busy ? root.c.tile : root.c.primary
                    fg: root.busy ? root.c.outline : root.c.onPrimary
                    focusColor: root.c.focus
                    opacity: root.busy ? 0.6 : 1
                    enabled: !root.busy
                    onClicked: { root.current = prow.index; root.activate(prow.index); }
                }
            }
        }
    }

    // Una entrada del portapapeles: 56 de alto, radio 16, el cuadradito de 40 con el ícono de lo que es,
    // el texto (14, en monoespaciada si es un comando o un color) y qué es (12).
    Component {
        id: clipRow
        Rectangle {
            id: crow
            readonly property var item: parent ? parent.modelData : ({})
            readonly property int index: parent ? parent.index : -1
            readonly property string kind: item.clip || "text"
            width: parent ? parent.width : 0
            height: Math.max(56, ctexts.implicitHeight + 16)
            radius: Style.r(16)
            color: index === root.current
                ? (clipArea.containsMouse ? root.bright(root.selBg, 1.12) : root.selBg)
                : "transparent"
            Accessible.role: Accessible.ListItem
            Accessible.name: item.title || ""

            Rectangle {
                id: thumb
                x: 12
                anchors.verticalCenter: parent.verticalCenter
                width: 40
                height: 40
                radius: Style.r(12)
                color: crow.kind === "image" ? root.c.tertiaryContainer
                    : (crow.kind === "color" ? root.c.primaryContainer : root.c.tile)
                M3.PathIcon {
                    anchors.centerIn: parent
                    size: 18
                    path: Icons.clip[crow.kind] || Icons.clip.text
                    color: root.c.onSurface
                }
            }
            Column {
                id: ctexts
                anchors {
                    left: thumb.right; leftMargin: 14
                    right: parent.right; rightMargin: 12
                    verticalCenter: parent.verticalCenter
                }
                spacing: 2
                Text {
                    width: parent.width
                    text: crow.item.title || ""
                    elide: Text.ElideRight
                    maximumLineCount: 1
                    color: root.selFg(crow.index === root.current, root.c.onSurface)
                    font {
                        family: crow.kind === "code" || crow.kind === "color" ? root.mono : Fonts.family
                        pixelSize: 14
                    }
                }
                Text {
                    width: parent.width
                    text: crow.item.subtitle || ""
                    color: root.selFg(crow.index === root.current, root.c.onSurfaceVariant)
                    font { family: Fonts.family; pixelSize: 12 }
                }
            }
            MouseArea {
                id: clipArea
                anchors.fill: parent
                hoverEnabled: true
                cursorShape: Qt.PointingHandCursor
                onClicked: root.current = crow.index
                onDoubleClicked: root.activate(crow.index)
            }
        }
    }

    // El menú del clic derecho (ContextMenu), donde se hizo el clic. Un clic afuera lo cierra.
    MouseArea {
        anchors.fill: parent
        z: 19
        visible: root.menuApp !== null
        acceptedButtons: Qt.AllButtons
        onClicked: root.menuApp = null
    }
    ContextMenu {
        id: appMenu
        z: 20
        visible: root.menuApp !== null
        palette_: root.colors
        readonly property string id_: root.appId(root.menuApp)
        readonly property bool pinned: id_ !== "" && root.isPinned(id_)
        options: [{ label: pinned ? Tr.t("dock-menu-unpin") : Tr.t("dock-menu-pin") }]
        x: Math.round(Math.max(8, Math.min(root.width - width - 8, root.menuX)))
        y: Math.round(Math.max(8, Math.min(root.height - height - 8, root.menuY)))
        onPicked: {
            const id = appMenu.id_, pin = !appMenu.pinned;
            root.menuApp = null;
            if (id !== "") root.foo.act(["dock", pin ? "pin" : "unpin", id]);
        }
    }
}
