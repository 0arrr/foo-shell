// Hoja de pruebas de las notificaciones y el OSD (artboard «NotifyOSD», ADR 0017): las tarjetas
// (NotificationPopupsContent), el centro (NotificationCenterContent) con la campana
// (NotificationBell) en un notch armado acá, y el OSD (OsdContent), con un `notify` de mentira que no
// hace nada y los datos de ejemplo del artboard (solo acá, para comparar).
// `tools/notify-sheet.sh <carpeta> [idioma]` guarda notify-<estado>.png (qml6 offscreen, sin sesión).
import QtQuick
import "../"
import "../osd"

Rectangle {
    id: sheet
    // El estilo (`--STYLE=`, de `FOO_STYLE`) y, en vidrio o pixel art, un fondo de mentira detrás.
    SheetStyle {}
    readonly property var theme: Theme {}
    readonly property var c: theme.colors
    width: 1440
    height: 760
    color: "#1a1620"   // i18n: no (el escritorio del artboard)

    function arg(name) {
        const args = Qt.application.arguments;
        for (let i = 0; i < args.length; i++)
            if (args[i].indexOf("--" + name + "=") === 0) return args[i].slice(name.length + 3);
        return "";
    }
    readonly property string out: arg("NOTIFY_OUT")
    readonly property string state_: arg("NOTIFY_STATE") || "default"
    readonly property string root: arg("NOTIFY_ROOT")
    // La imagen de la tarjeta «con imagen» (un avatar o una captura); por defecto, un artboard.
    readonly property string image: arg("NOTIFY_IMAGE") || root + "/docs/media/design/Launcher.png"
    Component.onCompleted: { const lang = arg("NOTIFY_LANG"); if (lang) Tr.setting = lang; }

    // Las 23:00 del 30 de noviembre: la hora fija del artboard es 05:00.
    readonly property double now: new Date(2026, 10, 30, 5, 0).getTime()

    // i18n: no (todo lo de abajo son datos de ejemplo del artboard)
    readonly property var samples: [
        { app: "Discord", summary: "Nuevo mensaje de Lucía", body: "¿Hacemos la review del PR hoy a la tarde?",
          actions: [{ key: "reply", label: "Responder" }, { key: "read", label: "Marcar como leído" }] },
        { app: "Descargas", summary: "android-studio.tar.gz", body: "Descargando · 312 MB de 1,1 GB", progress: 28 },
        { app: "m3-screenshot", summary: "Captura guardada", body: "Captura_2026-11-30_04-58.png · copiada al portapapeles",
          actions: [{ key: "open", label: "Abrir" }, { key: "edit", label: "Editar" }] },
        { app: "Calendario", summary: "Reunión en 15 minutos", body: "Planificación semanal · Sala virtual" },
        { app: "Spotify", summary: "Reproduciendo", body: "Tema de ejemplo · Artista" }
    ]
    function note(i, id, agoMs, extra) {
        const s = samples[i % samples.length];
        return Object.assign({ id: id, icon: "", image: "", urgency: "normal", actions: [], progress: null,
            action_icons: false, desktop_entry: "", time_ms: now - agoMs, popup: false }, s, extra || {});
    }
    // El historial del artboard: [0, 1, 2, 3] dado vuelta, con «ahora», «hace 3 min», «hace 12 min», «hace 1 h».
    readonly property var history: [note(3, 4, 0), note(2, 3, 180000), note(1, 2, 720000), note(0, 1, 3600000)]
    // Como las manda food: la más nueva primero (en pantalla queda abajo).
    readonly property var popupsByState: ({
        "default": [note(1, 2, 0, { popup: true }), note(0, 1, 0, { popup: true })],
        "normal": [note(3, 4, 0, { popup: true })],
        "actions": [note(0, 1, 0, { popup: true }), note(2, 3, 0, { popup: true })],
        "progress": [note(1, 2, 0, { popup: true })],
        "image": [note(2, 3, 0, { popup: true, image: sheet.image }),
                  { id: 9, app: "Zen", icon: "zen-browser", image: "", summary: "Descarga completa",
                    body: "informe-trimestral.pdf terminó de bajar (2,4 MB).", urgency: "normal", actions: [],
                    progress: null, time_ms: now, popup: true }],
        "critical": [note(3, 4, 0, { popup: true, urgency: "critical", app: "Batería", summary: "Batería baja",
                    body: "Quedan 10 minutos. Conectá el cargador." })],
        "grouped": [note(0, 7, 0, { popup: true, summary: "Mensaje 3", body: "Texto del mensaje 3" }),
                    note(1, 6, 0, { popup: true }),
                    note(0, 5, 0, { popup: true, summary: "Mensaje 2", body: "Texto del mensaje 2" }),
                    note(0, 1, 0, { popup: true })],
        "top-center": [note(3, 4, 0, { popup: true })]
    })
    readonly property bool centerOpen: ["center", "center-empty", "dnd"].indexOf(state_) >= 0
    readonly property bool dnd: state_ === "dnd"

    QtObject {
        id: fakeNotify
        readonly property var items: sheet.state_ === "center-empty" ? [] : sheet.history
        readonly property var popups: sheet.dnd || sheet.centerOpen ? [] : (sheet.popupsByState[sheet.state_] || [])
        readonly property bool dnd: sheet.dnd
        readonly property bool available: true
        function iconPath(name) {
            if (!name) return "";
            if (name.indexOf("/") === 0) return "file://" + name;
            if (name === "zen-browser") return "file:///usr/share/icons/hicolor/128x128/apps/zen-browser.png";
            return "";
        }
        function dismiss(id) { console.log("DISMISS (no se hace) " + id); }
        function invoke(id, key) { console.log("INVOKE (no se hace) " + id + " " + key); }
        function hold() {}
        function clear() { console.log("CLEAR (no se hace)"); }
        function toggleDnd() { console.log("DND (no se hace)"); }
    }

    QtObject {
        id: fakeOsd
        readonly property string kind: sheet.state_ === "osd-bright" ? "brightness" : sheet.state_ === "osd-mic" ? "mic"
            : sheet.state_ === "osd-layout" ? "layout" : sheet.state_ === "osd-caps" ? "caps" : "volume"
        readonly property int value: kind === "brightness" ? 70 : kind === "mic" ? 60 : 45
        readonly property bool muted: false
        readonly property bool on: true
        readonly property string layout: "Español (ES)"
        readonly property bool shown: sheet.state_ === "default" || sheet.state_.indexOf("osd-") === 0
        readonly property var settings: ({ enabled: true, position: "bottom", timeout: 1500 })
    }

    // --- La barra del artboard (piezas de relleno, solo para comparar) ---
    Row {
        x: 8; y: 6; spacing: 6
        Rectangle { width: 32; height: 32; radius: 16; color: sheet.c.primaryContainer }
        Rectangle { width: 150; height: 32; radius: 16; color: sheet.c.surfaceContainerHigh }
    }
    Row {
        id: right
        anchors { right: parent.right; rightMargin: 8 }
        y: 6; spacing: 6
        NotificationBell {
            notify: fakeNotify
            palette_: sheet.c
            open: sheet.centerOpen
        }
        Rectangle { width: 180; height: 32; radius: 16; color: sheet.c.surfaceContainerHigh }
        Rectangle { width: 32; height: 32; radius: 16; color: sheet.c.errorContainer }
    }
    // El notch: `justify-content: space-between` entre la izquierda (188) y la derecha.
    Rectangle {
        id: notch
        readonly property real pad: sheet.centerOpen ? 16 : 22
        readonly property real gap: (sheet.width - 16 - 188 - right.width - width) / 2
        x: 8 + 188 + gap
        width: Math.max(header.implicitWidth, centerContent.visible ? centerContent.width : 0) + 2 * pad
        height: 40 + (centerContent.visible ? centerContent.implicitHeight : 0)
        color: sheet.c.surfaceContainerLowest
        bottomLeftRadius: 26
        bottomRightRadius: 26
        Canvas {
            x: -16; width: 16; height: 16
            onPaint: { const g = getContext("2d"); g.fillStyle = sheet.c.surfaceContainerLowest; g.beginPath();
                g.moveTo(0, 0); g.lineTo(16, 0); g.lineTo(16, 16); g.arc(0, 16, 16, 0, -Math.PI / 2, true); g.fill(); }
        }
        Canvas {
            x: notch.width; width: 16; height: 16
            onPaint: { const g = getContext("2d"); g.fillStyle = sheet.c.surfaceContainerLowest; g.beginPath();
                g.moveTo(16, 0); g.lineTo(0, 0); g.lineTo(0, 16); g.arc(16, 16, 16, Math.PI, 3 * Math.PI / 2, false); g.fill(); }
        }
        Row {
            id: header
            anchors.horizontalCenter: parent.horizontalCenter
            height: 40; spacing: 14
            Text { anchors.verticalCenter: parent.verticalCenter; text: "lun 30 nov"; color: sheet.c.onSurfaceVariant; font { family: Fonts.family; pixelSize: 13 } }
            Text { anchors.verticalCenter: parent.verticalCenter; text: "05:00"; color: sheet.c.onSurface; font { family: Fonts.family; pixelSize: 17; weight: Fonts.weight(Font.Bold); styleName: Fonts.style(Font.Bold)} }
        }
        NotificationCenterContent {
            id: centerContent
            visible: sheet.centerOpen
            x: notch.pad
            y: 40
            notify: fakeNotify
            palette_: sheet.c
            now: sheet.now
            raisedColor: sheet.c.surfaceContainer
        }
    }

    NotificationPopupsContent {
        anchors.fill: parent
        notify: fakeNotify
        palette_: sheet.c
        now: sheet.now
        settings: ({ position: sheet.state_ === "top-center" ? "top-center" : "top-right",
                     group: sheet.state_ === "grouped", max_visible: 4 })
    }

    // La ventana del OSD: 640 × 136 centrada, a 44 del borde de abajo (la cápsula queda a 84).
    OsdContent {
        width: 640; height: 136
        anchors { horizontalCenter: parent.horizontalCenter; bottom: parent.bottom; bottomMargin: 44 }
        osd: fakeOsd
        palette_: sheet.c
    }

    Timer {
        interval: 1200
        running: sheet.out !== ""
        onTriggered: sheet.grabToImage(result => {
            result.saveToFile(sheet.out);
            console.log("NOTIFY_DONE " + sheet.out);
            Qt.quit();
        })
    }
}
