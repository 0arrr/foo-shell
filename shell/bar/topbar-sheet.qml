// Hoja de pruebas de la barra del diseño (TopBarContent.qml) en cada estado del artboard «Topbar», con
// un `foo` de mentira que no hace nada y los datos de ejemplo del artboard (solo acá, para comparar).
// `tools/topbar-sheet.sh <carpeta> [idioma]` guarda topbar-<estado>.png (qml6 offscreen, sin sesión).
import QtQuick
import "../"

Rectangle {
    id: sheet
    // El estilo (`--STYLE=`, de `FOO_STYLE`) y, en vidrio o pixel art, un fondo de mentira detrás.
    SheetStyle {}
    readonly property var theme: Theme {}
    width: 1440
    height: 640
    color: "#1a1620"   // i18n: no (el escritorio del artboard)

    function arg(name) {
        const args = Qt.application.arguments;
        for (let i = 0; i < args.length; i++)
            if (args[i].indexOf("--" + name + "=") === 0) return args[i].slice(name.length + 3);
        return "";
    }
    readonly property string out: arg("TOPBAR_OUT")
    readonly property string panel: arg("TOPBAR_PANEL")
    readonly property bool island: arg("TOPBAR_ISLAND") === "yes"
    readonly property string barStyle: arg("TOPBAR_STYLE") || "modular"
    // Los ajustes de la página Barra: `--TOPBAR_STYLES={"clock":"time"}`, `--TOPBAR_MODULES={...}`,
    // `--TOPBAR_NOTCH=no`, `--TOPBAR_HEIGHT=48`.
    readonly property var barStyles: arg("TOPBAR_STYLES") ? JSON.parse(arg("TOPBAR_STYLES")) : ({})
    readonly property var barModules: arg("TOPBAR_MODULES") ? JSON.parse(arg("TOPBAR_MODULES")) : undefined
    readonly property bool barNotch: arg("TOPBAR_NOTCH") !== "no"
    // `--TOPBAR_POSITION=bottom`: la barra pegada abajo.
    readonly property string barPosition: arg("TOPBAR_POSITION") || "top"
    readonly property int barHeight: arg("TOPBAR_HEIGHT") ? parseInt(arg("TOPBAR_HEIGHT")) : 40
    // `--TOPBAR_AGENTS=yes`: tres agentes y una cría, como el artboard «Mascotas de IA».
    readonly property bool withAgents: arg("TOPBAR_AGENTS") === "yes"
    // `--TOPBAR_NOTIF=yes`: cuatro notificaciones guardadas, como el artboard «NotifyOSD».
    readonly property bool withNotes: arg("TOPBAR_NOTIF") === "yes"
    // `--TOPBAR_ART=file:///…/tapa.png`: la portada del reproductor (por defecto, sin portada).
    readonly property string artUrl: arg("TOPBAR_ART")
    // `--TOPBAR_PAUSED=yes`: el reproductor en pausa (por defecto, sonando).
    readonly property bool paused: arg("TOPBAR_PAUSED") === "yes"
    // `--TOPBAR_WS_ANIM=explode --TOPBAR_WS_AT=120`: la animación de workspaces (`animations.workspace`)
    // a mitad de camino: a los 600 ms pasa del workspace 2 al 6 y captura `TOPBAR_WS_AT` ms después.
    readonly property string wsAnim: arg("TOPBAR_WS_ANIM")
    readonly property int wsAt: arg("TOPBAR_WS_AT") ? parseInt(arg("TOPBAR_WS_AT")) : 0
    property int activeWs: 2

    Component.onCompleted: {
        const lang = arg("TOPBAR_LANG");
        if (lang) Tr.setting = lang;
        Motion.config = sheet.wsAnim ? { workspace: sheet.wsAnim } : {};
    }

    // i18n: no (todo lo de abajo son datos de ejemplo del artboard)
    QtObject {
        id: fakeFoo
        property var config: ({ bar: { style: sheet.barStyle, island: sheet.island, notch: sheet.barNotch, height: sheet.barHeight, position: sheet.barPosition,
            styles: sheet.barStyles, modules: sheet.barModules } })
        property var snapshot: ({
            workspaces: [1, 2, 3, 4, 5, 6, 7, 8].map(n => ({ id: n, idx: n, active: n === sheet.activeWs, windows: [1, 2, 3, 5].indexOf(n) >= 0 ? 1 : 0 })),
            keyboard: { short: "ES" }
        })
        property var system: ({
            network: { available: true, wifi_enabled: true, wifi_present: true, connectivity: "full", active: { kind: "wifi", name: "Mi red" } },   // i18n: no
            audio: { available: true, volume: 45, muted: false, mic: { available: true, volume: 70, muted: false } },
            bluetooth: { available: true, powered: true, connected: [], paired: [
                { name: "Auriculares", address: "a", connected: true, battery: null },   // i18n: no
                { name: "Teclado", address: "b", connected: false },   // i18n: no
                { name: "Mouse", address: "c", connected: false } ] },   // i18n: no
            weather: { available: true, temperature: 22, apparent: 21, icon: "partly", description: "Parcialmente nublado",   // i18n: no
                daily: [{ date: "2026-11-30", icon: "cloudy", high: 24, low: 15 }, { date: "2026-12-01", icon: "cloudy", high: 26, low: 16 },
                    { date: "2026-12-02", icon: "cloudy", high: 21, low: 14 }] }
        })
        property var wifiList: [
            { ssid: "Mi red", in_use: true, security: "WPA2", known: true },   // i18n: no
            { ssid: "Vecino 5G", in_use: false, security: "WPA2", known: false },   // i18n: no
            { ssid: "Invitados", in_use: false, security: "", known: false },   // i18n: no
            { ssid: "Oficina", in_use: false, security: "WPA2", known: false } ]   // i18n: no
        function act(args) { console.log("ACT (no se hace) " + args.join(" ")); }   // i18n: no
        // Igual que FooClient.changeVolume: solo anota el pedido (los botones del panel y la rueda lo usan).
        function changeVolume(points) { act(["volume", points >= 0 ? "up" : "down", String(Math.abs(points))]); }
        function requestWifiList() {}
        function toggleLauncher() {}
        function openPowerMenu() {}
        function focusWorkspace() {}
        function openSettings() {}
    }
    QtObject {
        id: fakeNotify
        signal centerRequested(string action)
        readonly property real now: Date.now()
        readonly property var items: !sheet.withNotes ? [] : [
            { id: 4, app: "Calendario", summary: "Reunión en 15 minutos", body: "Planificación semanal · Sala virtual", time_ms: now },   // i18n: no
            { id: 3, app: "m3-screenshot", summary: "Captura guardada", body: "Captura_2026-11-30_04-58.png · copiada al portapapeles", time_ms: now - 180000 },   // i18n: no
            { id: 2, app: "Descargas", summary: "android-studio.tar.gz", body: "Descargando · 312 MB de 1,1 GB", progress: 28, time_ms: now - 720000 },   // i18n: no
            { id: 1, app: "Discord", summary: "Nuevo mensaje de Lucía", body: "¿Hacemos la review del PR hoy a la tarde?", time_ms: now - 3600000 } ]   // i18n: no
            .map(n => Object.assign({ icon: "", image: "", urgency: "normal", actions: [], progress: null, action_icons: false, desktop_entry: "", popup: false }, n))
        readonly property bool dnd: false
        readonly property bool available: true
        function iconPath() { return ""; }
        function dismiss() {}
        function invoke() {}
        function hold() {}
        function clear() {}
        function toggleDnd() {}
    }
    QtObject {
        id: fakeAgent
        readonly property real now: Date.now()
        property var agents: [
            { id: "claude", agent: "claude", name: "Claude Code", project: "m3-shell", species: "robot", state: "typing", since: now - 140000 },   // i18n: no
            { id: "codex", agent: "codex", name: "Codex", project: "api", species: "drop", state: "thinking", since: now - 40000 },   // i18n: no
            { id: "gemini", agent: "gemini", name: "Gemini CLI", project: "notas", species: "cat", state: "waiting",   // i18n: no
              activity: { kind: "permission", target: "Bash" }, since: now - 9000 },   // i18n: no
            { id: "sub", agent: "claude", name: "", project: "m3-shell", species: "owl", parent: "claude", state: "reading",   // i18n: no
              activity: { kind: "reading", target: "tests/" }, since: now - 3000 } ]   // i18n: no
    }
    QtObject {
        id: fakeMedia
        readonly property bool available: true
        readonly property var current: ({ name: "Reproductor", title: "Tema de ejemplo", artist: "Artista", album: "Álbum", state: sheet.paused ? "paused" : "playing", length_us: 220000000, art_url: sheet.artUrl })   // i18n: no
        function positionOf() { return 134; }
    }
    QtObject {
        id: fakeStats
        readonly property bool available: true
        readonly property var cpu: ({ percent: 12, load: [0.42, 0.51, 0.48] })
        readonly property var memory: ({ percent: 34 })
        readonly property var temperature: 48
        readonly property var snapshot: ({ disk: { path: "/", percent: 41 }, uptime_seconds: 11520 })
    }

    TopBarContent {
        id: content
        anchors.fill: parent
        foo: fakeFoo
        theme: sheet.theme
        edge: sheet.barPosition
        media: fakeMedia
        stats: fakeStats
        agent: sheet.withAgents ? fakeAgent : null
        notify: fakeNotify
        Component.onCompleted: {
            now = new Date(2026, 10, 30, 0, 48);
            if (sheet.panel === "hover") hover = true;
            else panel = sheet.panel;
        }
    }

    Timer {
        interval: 600
        running: sheet.wsAnim !== ""
        onTriggered: sheet.activeWs = 6
    }
    Timer {
        interval: sheet.wsAnim !== "" ? 600 + sheet.wsAt : 900
        running: sheet.out !== ""
        onTriggered: sheet.grabToImage(result => {
            result.saveToFile(sheet.out);
            console.log("TOPBAR_DONE " + sheet.out);
            Qt.quit();
        })
    }
}
