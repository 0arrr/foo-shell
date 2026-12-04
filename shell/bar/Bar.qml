// Barra con dos estilos y cuatro posiciones (config `bar.style` y `bar.position`,
// ver docs/config.md).
//
//  - "fill":  franja a lo largo de todo el borde; en los extremos se abre un arco contra
//             los bordes vecinos de la pantalla, así la zona de ventanas queda con las
//             esquinas redondeadas.
//  - "notch": pestaña centrada sobre el borde (como la barra de Taurus): esquinas internas
//             redondeadas y, en la base, los costados se abren en arco hacia afuera, con las
//             puntas siguiendo el borde de la pantalla.
//
// La forma se dibuja como un solo trazado. Se define una vez para una barra abajo (el marco
// "local") y se transforma al borde elegido. Horizontal (arriba/abajo): workspaces y ventana
// enfocada a la izquierda, hora al centro, estado de food a la derecha. Vertical
// (costados): lo mismo, de arriba hacia abajo.
import QtQuick
import QtQuick.Layouts
import QtQuick.Shapes
import Quickshell
import Quickshell.Wayland
import "../foodies"
import "menus"
import "../tray"
import "../"

PanelWindow {
    id: bar

    required property var foo
    required property var theme
    // El estado de los agentes de código, para los foodies (un AgentClient compartido; sin él, no hay
    // agentes y Robotín duerme solo).
    property var agent: null
    // Las notificaciones (un NotifyClient compartido; sin él no hay campana).
    property var notify: null
    // Los reproductores de música (un MediaClient compartido; sin él no hay pastilla de música).
    property var media: null
    // El uso de CPU y memoria (un StatsClient compartido; sin él no hay pastillas de recursos).
    property var stats: null
    // Los eventos del calendario (un CalendarClient compartido; sin él el calendario no muestra eventos).
    property var calendar: null

    // Paleta compartida (Theme.qml).
    readonly property color base: theme.base
    readonly property color accent: theme.accent
    readonly property color text: theme.text
    readonly property color surface: theme.surface
    readonly property color dim: theme.dim
    readonly property color danger: theme.danger

    // --- Configuración ---
    readonly property string edge: foo.config.bar.position || "bottom"
    readonly property bool isNotch: foo.config.bar.style === "notch"
    readonly property int thickness: foo.config.bar.height
    readonly property int fillet: 14
    readonly property bool horizontal: edge === "top" || edge === "bottom"
    // Los foodies (foodies.* en la configuración): los mini-foodies y el panel de agentes. Miden
    // 32 px de alto: en una barra más finita no entran, así que no se muestran. Los que se paran sobre
    // el dock viven aparte (FoodiesOverlay).
    readonly property var foodies: foo.config.foodies || ({ enabled: true, bar: true })
    readonly property bool showFoodies: foodies.enabled !== false && foodies.bar !== false && thickness >= 34
    readonly property var agents: agent ? agent.agents : []
    // El panel de agentes (se abre desde los mini-foodies).
    property bool agentsOpen: false

    // --- Geometría en el marco local (barra abajo): `along` es el largo del borde y
    // `across` lo que se mete hacia adentro de la pantalla ---
    readonly property real along: horizontal ? screen.width : screen.height
    // Ancho de la franja del notch: el configurado, o más si el contenido no entra con lo del centro
    // de verdad en el centro (mejor una barra algo más ancha que un módulo fuera de lugar).
    readonly property real stripLen: isNotch
        ? Math.min(along - 2 * fillet, Math.max(Math.round(along * foo.config.bar.width / 100), horizontal ? strip.neededLen : 0))
        : along
    readonly property real localW: isNotch ? stripLen + 2 * fillet : along
    readonly property real localH: isNotch ? thickness : thickness + fillet
    // Rectángulo de la franja (donde va el contenido) en el marco local.
    readonly property real stripX0: isNotch ? fillet : 0
    readonly property real stripY0: isNotch ? 0 : fillet

    // Del marco local al de la ventana. Arriba y a la derecha son reflejos (invierten el
    // sentido de los arcos); abajo y a la izquierda son giros.
    readonly property bool mirrored: edge === "top" || edge === "right"
    function mapPoint(x, y) {
        switch (edge) {
        case "top":   return [x, localH - y];
        case "left":  return [localH - y, x];
        case "right": return [y, x];
        default:      return [x, y];
        }
    }

    // Contorno de la barra como trazado SVG.
    readonly property string outline: {
        const f = fillet, W = localW, H = localH;
        const r = Math.min(f, thickness / 2);
        // Segmentos en el marco local: ["M"|"L", x, y] y ["A", x, y, sentido, radio].
        const segs = isNotch ? [
            ["M", 0, H], ["A", f, H - f, 0, f], ["L", f, r], ["A", f + r, 0, 1, r],
            ["L", W - f - r, 0], ["A", W - f, r, 1, r], ["L", W - f, H - f], ["A", W, H, 0, f]
        ] : [
            ["M", 0, H], ["L", 0, 0], ["A", f, f, 0, f], ["L", W - f, f],
            ["A", W, 0, 0, f], ["L", W, H]
        ];
        let d = "";
        for (const s of segs) {
            const p = mapPoint(s[1], s[2]);
            if (s[0] === "A") {
                const sweep = mirrored ? 1 - s[3] : s[3];
                d += `A ${s[4]} ${s[4]} 0 0 ${sweep} ${p[0]} ${p[1]} `;
            } else {
                d += `${s[0]} ${p[0]} ${p[1]} `;
            }
        }
        return d + "Z";
    }

    // Franja en coordenadas de la ventana.
    readonly property var stripRect: {
        const x0 = stripX0, y0 = stripY0, w = stripLen, h = thickness;
        switch (edge) {
        case "top":   return { x: x0, y: localH - y0 - h, w: w, h: h };
        case "left":  return { x: localH - y0 - h, y: x0, w: h, h: w };
        case "right": return { x: y0, y: x0, w: h, h: w };
        default:      return { x: x0, y: y0, w: w, h: h };
        }
    }

    // Anclas: "fill" ocupa todo el borde y los bordes vecinos; "notch" solo el borde elegido
    // (queda centrado sobre él).
    anchors {
        top: edge === "top" || (!horizontal && !isNotch)
        bottom: edge === "bottom" || (!horizontal && !isNotch)
        left: edge === "left" || (horizontal && !isNotch)
        right: edge === "right" || (horizontal && !isNotch)
    }
    implicitWidth: horizontal ? localW : localH
    implicitHeight: horizontal ? localH : localW
    // El teclado. Los menús (MenuPopup) cuelgan de esta ventana, y niri les da el teclado solo si
    // la ventana lo acepta en el momento en que se abren: lo acepta con el puntero encima (antes del
    // clic que abre un menú) y mientras haya un menú abierto, así le llega Esc (MenuPopup). Fuera
    // de eso no le saca el teclado a la ventana enfocada (ADR 0044).
    WlrLayershell.keyboardFocus: barHover.hovered || OpenMenu.current !== null
        ? WlrKeyboardFocus.OnDemand : WlrKeyboardFocus.None
    HoverHandler { id: barHover }
    // Solo la franja reserva espacio y recibe clics; el resto de la ventana es transparente.
    exclusiveZone: thickness
    color: "transparent"
    // Mientras sube al arrancar, nada recibe clics (ver BarRise.done).
    mask: rise.done ? clickable : nothing
    property Region clickable: Region { item: strip }
    property Region nothing: Region {}

    // Paleta que reciben los componentes de la barra.
    readonly property var colors: ({
        base: base, accent: accent, surface: surface, text: text, dim: dim, danger: danger
    })
    // En una barra angosta las pastillas del sistema van sin texto y se oculta el nombre del compositor.
    readonly property bool narrow: stripLen < 900
    // Lo que dice la pastilla de estado: el compositor, o solo «food» si no hay uno soportado.
    readonly property string statusText: !foo.connected ? Tr.t("bar-status-offline")
        : (foo.snapshot.compositor && foo.snapshot.compositor !== "none" ? foo.snapshot.compositor : "food")
    // El calendario (se abre desde el reloj; si el del centro no entra, desde el de la izquierda).
    property bool calendarOpen: false

    // Solo los workspaces de este monitor. Si el compositor no dice el monitor, se muestran.
    readonly property var workspaces: foo.snapshot.workspaces.filter(
        w => !w.output || w.output === screen.name)

    // Hora y fecha.
    property date now: new Date()
    Timer {
        interval: 1000
        running: true
        repeat: true
        onTriggered: bar.now = new Date()
    }

    // Al arrancar la sesión sube desde su borde (`animations.bar`).
    BarRise {
        id: rise
        foo: bar.foo
        target: bar.contentItem
        edge: bar.edge
        distance: bar.localH + 8
    }

    // Fondo: la forma completa de la barra.
    Shape {
        // Derecha a izquierda: los anclajes y las filas de adentro se espejan solos (el
        // atributo no anda en la ventana, solo en Items).
        LayoutMirroring.enabled: Tr.rtl
        LayoutMirroring.childrenInherit: true
        anchors.fill: parent
        preferredRendererType: Shape.CurveRenderer
        ShapePath {
            fillColor: bar.base
            strokeColor: "transparent"
            PathSvg { path: bar.outline }
        }
    }

    // Botón que abre el lanzador de aplicaciones.
    component LauncherButton: Rectangle {
        implicitWidth: 26
        implicitHeight: 26
        radius: Style.r(13)
        color: bar.foo.launcherOpen ? bar.accent : "transparent"

        Icon {
            anchors.centerIn: parent
            name: "search"
            color: bar.foo.launcherOpen ? bar.base : bar.text
            size: 15
        }

        MouseArea {
            anchors.fill: parent
            cursorShape: Qt.PointingHandCursor
            onClicked: bar.foo.toggleLauncher()
        }
    }

    // Una pastilla de workspace.
    component WorkspacePill: Rectangle {
        id: pill
        required property var ws
        readonly property bool current: ws.active
        readonly property bool vertical: !bar.horizontal
        readonly property string full: String(ws.name || (ws.idx > 0 ? ws.idx : ws.id))

        // Ancho: horizontal, el del texto con un tope; vertical, fijo (cabe en el grosor de la barra).
        readonly property real maxWidth: vertical ? Math.max(26, bar.thickness - 14) : 150
        implicitHeight: 26
        implicitWidth: vertical ? maxWidth : Math.min(maxWidth, Math.max(26, natural.implicitWidth + 16))
        radius: Style.r(13)
        color: current ? bar.accent : "transparent"

        // Medida del nombre completo, para saber si entra.
        Text {
            id: natural
            visible: false
            text: pill.full
            font { family: Fonts.family; pixelSize: 13; bold: true }
        }

        // En una barra vertical, un nombre que no entra se abrevia: las iniciales de sus
        // palabras (`navegador-web` → `nw`) o las dos primeras letras. El nombre completo
        // sigue en el cartelito.
        function abbreviate(name) {
            const words = name.split(/[^A-Za-z0-9\u00C0-\u024F]+/).filter(w => w !== "");
            if (words.length > 1) return words.slice(0, 3).map(w => w[0]).join("").toLowerCase();
            return name.slice(0, 2);
        }
        readonly property bool fits: natural.implicitWidth <= maxWidth - 6
        readonly property string shown: vertical && !fits ? abbreviate(full) : full

        Text {
            id: label
            anchors.centerIn: parent
            width: parent.width - (pill.vertical ? 4 : 16)
            horizontalAlignment: Text.AlignHCenter
            elide: Text.ElideRight
            text: pill.shown
            color: pill.current ? bar.base : (ws.windows > 0 ? bar.text : bar.dim)
            font { family: Fonts.family; pixelSize: 13; bold: pill.current }
        }

        // El cartelito aparece si el nombre se recortó o se abrevió.
        readonly property bool clipped: label.truncated || shown !== full
        property bool tipOn: false
        Timer {
            id: tipDelay
            interval: 350
            onTriggered: pill.tipOn = true
        }
        LazyLoader {
            active: pill.tipOn && pill.clipped
            Tip {
                target: pill
                edge: bar.edge
                palette_: bar.colors
                text: ws.windows > 0 ? Tr.t("bar-workspace-tooltip", { name: pill.full, count: ws.windows }) : pill.full
            }
        }

        MouseArea {
            anchors.fill: parent
            hoverEnabled: true
            cursorShape: Qt.PointingHandCursor
            onClicked: bar.foo.focusWorkspace(ws)
            onContainsMouseChanged: {
                if (containsMouse) tipDelay.restart();
                else { tipDelay.stop(); pill.tipOn = false; }
            }
        }
    }

    // --- Módulos: cada cosa que se puede poner en la barra (docs/settings.md) ---
    // Todos tienen `shown`: si hay algo para mostrar ahora (un módulo sin nada, por ejemplo la
    // batería en una PC, no ocupa lugar ni separación).

    component LauncherModule: Item {
        readonly property bool shown: true
        implicitWidth: button.implicitWidth
        implicitHeight: button.implicitHeight
        LauncherButton { id: button }
    }

    component WorkspacesModule: Item {
        readonly property bool shown: bar.workspaces.length > 0
        implicitWidth: bar.horizontal ? wsRow.implicitWidth : wsColumn.implicitWidth
        implicitHeight: bar.horizontal ? wsRow.implicitHeight : wsColumn.implicitHeight
        Row {
            id: wsRow
            visible: bar.horizontal
            spacing: 6
            Repeater {
                model: bar.horizontal ? bar.workspaces : []
                delegate: WorkspacePill {
                    required property var modelData
                    ws: modelData
                }
            }
        }
        Column {
            id: wsColumn
            visible: !bar.horizontal
            spacing: 6
            Repeater {
                model: bar.horizontal ? [] : bar.workspaces
                delegate: WorkspacePill {
                    required property var modelData
                    ws: modelData
                }
            }
        }
    }

    // El título de la ventana enfocada: solo en una barra horizontal lo bastante ancha.
    component TitleModule: Item {
        readonly property string value: bar.foo.focusedWindow
            ? (bar.foo.focusedWindow.title || bar.foo.focusedWindow.app_id || "") : ""
        // Lugar que le deja la sección (ModuleSlot.room): el título cede espacio para que el
        // centro pueda quedar centrado de verdad.
        readonly property real room: parent && parent.room !== undefined ? parent.room : 1e9
        readonly property bool shown: bar.horizontal && bar.stripLen >= 700 && value !== "" && room >= 80
        implicitWidth: Math.max(0, Math.min(titleText.implicitWidth, 420, room - 8)) + 8
        implicitHeight: titleText.implicitHeight
        Text {
            id: titleText
            x: 8
            width: parent.implicitWidth - 8
            elide: Text.ElideRight
            text: parent.value
            color: bar.dim
            font { family: Fonts.family; pixelSize: 12 }
        }
    }

    // La hora y la fecha; un clic abre el calendario.
    component ClockModule: Item {
        id: clockRoot
        readonly property bool shown: true
        implicitWidth: bar.horizontal ? clockLabel.implicitWidth + 24 : 28
        implicitHeight: bar.horizontal ? 24 : clockColumn.implicitHeight + 14

        Rectangle {
            id: clockBody
            anchors.fill: parent
            radius: Style.r(height / 2)
            color: bar.accent

            Text {
                id: clockLabel
                visible: bar.horizontal
                anchors.centerIn: parent
                text: Qt.formatDateTime(bar.now, "HH:mm")
                    + (bar.stripLen >= 900 ? "  |  " + Tr.locale.toString(bar.now, "d MMM") : "")
                color: bar.base
                font { family: Fonts.family; pixelSize: 12; bold: true }
            }
            Column {
                id: clockColumn
                visible: !bar.horizontal
                anchors.centerIn: parent
                Text {
                    anchors.horizontalCenter: parent.horizontalCenter
                    text: Qt.formatDateTime(bar.now, "HH")
                    color: bar.base
                    font { family: Fonts.family; pixelSize: 12; bold: true }
                }
                Text {
                    anchors.horizontalCenter: parent.horizontalCenter
                    text: Qt.formatDateTime(bar.now, "mm")
                    color: bar.base
                    font { family: Fonts.family; pixelSize: 12; bold: true }
                }
            }
            MouseArea {
                anchors.fill: parent
                cursorShape: Qt.PointingHandCursor
                onClicked: bar.calendarOpen = !bar.calendarOpen
            }
        }

        // El calendario se pega al reloj que se ve (puede haber dos: el del centro y el de respaldo).
        LazyLoader {
            active: clockRoot.visible
            CalendarMenu {
                anchorItem: clockBody
                edge: bar.edge
                palette_: bar.colors
                foo: bar.foo
                calendar: bar.calendar
                now: bar.now
                open: bar.calendarOpen && clockRoot.visible
                onDismissed: bar.calendarOpen = false
            }
        }
    }

    // Los mini-foodies (uno por agente) y el resumen; un clic abre el panel de agentes.
    component FoodiesModule: Item {
        id: foodiesRoot
        readonly property bool shown: bar.showFoodies
        implicitWidth: minis.implicitWidth
        implicitHeight: minis.implicitHeight
        FoodiesMini {
            id: minis
            agents: bar.agents
            colors: ({ text: bar.text, dim: bar.dim, hover: bar.surface })
            open: bar.agentsOpen
            running: Motion.enabled
            // En una barra vertical (o angosta) va un solo foodie y sin el resumen.
            maxShown: bar.horizontal ? 4 : 1
            showSummary: bar.horizontal && !bar.narrow
            onClicked: bar.agentsOpen = !bar.agentsOpen
        }
        LazyLoader {
            active: foodiesRoot.visible
            AgentsMenu {
                anchorItem: minis
                edge: bar.edge
                palette_: bar.colors
                agents: bar.agents
                open: bar.agentsOpen && foodiesRoot.visible
                onDismissed: bar.agentsOpen = false
                onActivated: a => {
                    bar.agentsOpen = false;
                    bar.foo.act(["agent", "focus", "--agent", a.agent, "--session", a.session]);
                }
            }
        }
    }

    component TrayModule: Item {
        readonly property bool shown: bar.foo.config.tray.enabled && tray.shown.length > 0
        implicitWidth: tray.implicitWidth
        implicitHeight: tray.implicitHeight
        TrayItems {
            id: tray
            palette_: bar.colors
            edge: bar.edge
            vertical: !bar.horizontal
        }
    }

    // Una pastilla del sistema (notificaciones, música, CPU, volumen...): `kind` es el id.
    component PillModule: Item {
        required property string kind
        readonly property bool shown: pills.kinds.length > 0
        implicitWidth: pills.implicitWidth
        implicitHeight: pills.implicitHeight
        SystemPills {
            id: pills
            wanted: [parent.kind]
            foo: bar.foo
            notify: bar.notify
            media: bar.media
            stats: bar.stats
            palette_: bar.colors
            edge: bar.edge
            compact: bar.narrow
            vertical: !bar.horizontal
        }
    }

    // Estado de food: el compositor, o solo el aviso si no hay conexión cuando la barra es angosta.
    component StatusModule: Item {
        readonly property bool shown: !bar.narrow || !bar.foo.connected
        implicitWidth: bar.horizontal ? status.implicitWidth + 24 : 24
        implicitHeight: bar.horizontal ? 24 : status.implicitWidth + 24
        Rectangle {
            anchors.fill: parent
            radius: Style.r(12)
            color: bar.foo.connected ? bar.accent : bar.danger
            Text {
                id: status
                anchors.centerIn: parent
                rotation: bar.horizontal ? 0 : 90
                text: bar.statusText
                color: bar.base
                font { family: Fonts.family; pixelSize: 12; bold: true }
            }
        }
    }

    Component { id: launcherModule; LauncherModule {} }
    Component { id: workspacesModule; WorkspacesModule {} }
    Component { id: titleModule; TitleModule {} }
    Component { id: clockModule; ClockModule {} }
    Component { id: foodiesModule; FoodiesModule {} }
    Component { id: trayModule; TrayModule {} }
    Component { id: statusModule; StatusModule {} }
    Component { id: pillModule; PillModule { kind: parent.moduleId } }

    function moduleComponent(id) {
        switch (id) {
        case "launcher": return launcherModule;
        case "workspaces": return workspacesModule;
        case "title": return titleModule;
        case "clock": return clockModule;
        case "foodies": return foodiesModule;
        case "tray": return trayModule;
        case "status": return statusModule;
        default: return pillModule;   // notifications, media, cpu, memory, network, wifi, bluetooth, volume, battery, settings
        }
    }

    // Un módulo: se crea según su id y no ocupa lugar si no hay nada que mostrar.
    component ModuleSlot: Loader {
        required property string moduleId
        property real room: 1e9   // lugar disponible para un módulo elástico (el título)
        sourceComponent: bar.moduleComponent(moduleId)
        visible: item !== null && item.shown === true
    }

    // Una parte de la barra: los módulos en fila (barra horizontal) o en columna (vertical).
    component Section: Item {
        id: section
        property var ids: []
        // ¿Cede lugar el título de esta sección? (inicio y fin sí; el centro no)
        property bool elastic: false
        // Lo que miden los demás módulos (con sus separaciones), sin contar el título.
        property real fixedWidth: 0
        readonly property real titleRoom: elastic ? strip.sideRoom - fixedWidth : 1e9
        function measure() {
            let w = 0;
            for (const c of sectionRow.children) {
                if (c.moduleId === undefined || c.moduleId === "title" || !c.visible) continue;
                w += c.width + sectionRow.spacing;
            }
            fixedWidth = w;
        }
        implicitWidth: bar.horizontal ? sectionRow.implicitWidth : sectionColumn.implicitWidth
        implicitHeight: bar.horizontal ? sectionRow.implicitHeight : sectionColumn.implicitHeight
        Row {
            id: sectionRow
            visible: bar.horizontal
            spacing: 6
            Repeater {
                model: bar.horizontal ? section.ids : []
                onItemAdded: section.measure()
                onItemRemoved: section.measure()
                delegate: ModuleSlot {
                    required property string modelData
                    moduleId: modelData
                    room: section.titleRoom
                    onWidthChanged: section.measure()
                    onVisibleChanged: section.measure()
                    anchors.verticalCenter: parent.verticalCenter
                }
            }
        }
        Column {
            id: sectionColumn
            visible: !bar.horizontal
            spacing: 6
            Repeater {
                model: bar.horizontal ? [] : section.ids
                delegate: ModuleSlot {
                    required property string modelData
                    moduleId: modelData
                    anchors.horizontalCenter: parent.horizontalCenter
                }
            }
        }
    }

    // Franja con el contenido, en coordenadas de la ventana.
    Item {
        // Derecha a izquierda: los anclajes y las filas de adentro se espejan solos (el
        // atributo no anda en la ventana, solo en Items).
        LayoutMirroring.enabled: Tr.rtl
        LayoutMirroring.childrenInherit: true
        id: strip
        x: bar.stripRect.x
        y: bar.stripRect.y
        width: bar.stripRect.w
        height: bar.stripRect.h

        readonly property var layout: bar.foo.config.bar.layout
        readonly property real margin: 10

        // ¿Entra la parte central sin pisar a las otras dos? Se mide con lo que ocupan el inicio y
        // el fin (sin contar el respaldo de abajo, así no se mide a sí mismo).
        readonly property real centerRoom: bar.horizontal
            ? (width / 2 - Math.max(startSection.width, endSection.width) - margin - 6) * 2
            : (height / 2 - Math.max(startSection.height, endSection.height) - margin - 6) * 2
        // Lugar a cada lado entre el borde y lo central (para el título, que cede espacio).
        readonly property real sideRoom: (bar.horizontal ? width : height) / 2 - centerSize / 2 - margin - 6
        readonly property real centerSize: bar.horizontal ? centerSection.implicitWidth : centerSection.implicitHeight
        readonly property bool centerFits: centerSize <= centerRoom
        // Largo mínimo de la franja para que el centro quede centrado sin pisar el inicio ni el fin
        // (el título cede espacio, así que no cuenta).
        readonly property real neededLen: layout.center.length === 0 ? 0
            : 2 * (Math.max(startSection.fixedWidth, endSection.fixedWidth) + margin + 6) + centerSize + 8

        // Inicio (a la izquierda, o arriba) y, a continuación, lo del centro si no entra en su lugar.
        Flow {
            id: startGroup
            flow: bar.horizontal ? Flow.LeftToRight : Flow.TopToBottom
            spacing: 6
            anchors {
                left: bar.horizontal ? parent.left : undefined
                top: bar.horizontal ? undefined : parent.top
                leftMargin: strip.margin
                topMargin: strip.margin
                verticalCenter: bar.horizontal ? parent.verticalCenter : undefined
                horizontalCenter: bar.horizontal ? undefined : parent.horizontalCenter
            }
            Section { id: startSection; ids: strip.layout.start; elastic: true }
            // Respaldo: si el centro no entra, sus módulos van pegados al inicio.
            Section { ids: strip.centerFits ? [] : strip.layout.center }
        }

        // Centro.
        Section {
            id: centerSection
            ids: strip.layout.center
            visible: strip.centerFits
            anchors.centerIn: parent
        }

        // Fin (a la derecha, o abajo).
        Section {
            id: endSection
            ids: strip.layout.end
            elastic: true
            anchors {
                right: bar.horizontal ? parent.right : undefined
                bottom: bar.horizontal ? undefined : parent.bottom
                rightMargin: strip.margin
                bottomMargin: strip.margin
                verticalCenter: bar.horizontal ? parent.verticalCenter : undefined
                horizontalCenter: bar.horizontal ? undefined : parent.horizontalCenter
            }
        }
    }
}
