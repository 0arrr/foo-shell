// Cliente de food: mantiene `snapshot` al día y expone `focusWorkspace`.
//
// La UI nunca habla con el compositor: todo pasa por food (docs/protocolo-food.md) y
// por el CLI `foo`. Para no repetir en QML la lógica de `Snapshot::apply`, los eventos
// se usan solo como aviso: ante cualquier evento se vuelve a pedir el snapshot.
// food ya descarta los eventos que no cambian nada, así que no hay tormenta de pedidos.
import QtQuick
import Quickshell
import Quickshell.Io

Item {
    id: root

    // Estado público.
    property bool connected: false
    property var snapshot: ({ compositor: "", outputs: [], workspaces: [], windows: [] })
    // Audio, red y Bluetooth (foo-system). `available: false` si falta la herramienta.
    property var system: ({
        audio: { available: false, volume: 0, muted: false, device: null },
        network: { available: false, connectivity: "unknown", wifi_present: false,
                   wifi_enabled: false, active: null, wired: [], airplane: false, connection_editor: false },
        bluetooth: { available: false, powered: false, discoverable: false, discovering: false, connected: [], paired: [], discovered: [] },
        battery: { available: false, percent: 0, state: "unknown", minutes: null, ac_online: false },
        brightness: { available: false, percent: 0, device: null },
        // El clima (Open-Meteo, `weather.*`): food lo pide cada tanto si hay una ciudad.
        weather: { available: false, daily: [] }
    })
    // Lanzador: abierto o no, y los resultados de la última búsqueda. Cada resultado trae `kind`
    // (app, window, file, folder, command), `title`, `subtitle`, `icon` y `action`: los
    // argumentos de `foo` que lo activan.
    // El panel de ajustes rápidos está abierto: el OSD se calla mientras tanto.
    property bool quickSettingsOpen: false
    property bool launcherOpen: false
    // El lanzador se abrió con `foo launcher open --beside`: la aplicación que se elija se abre al lado
    // de la ventana con foco, las dos con la mitad del ancho.
    property bool launcherBeside: false
    // El visor de fondos de pantalla (wallpaper/WallpaperPicker.qml).
    property bool wallpaperPickerOpen: false
    // La bienvenida del primer inicio (`foo welcome`, ver welcome/Welcome.qml).
    // La ventana de energía: apagar, reiniciar, suspender, cerrar sesión (power/PowerMenu.qml).
    property bool powerMenuOpen: false
    // La barra de capturas (`foo screenshot`, screenshot/ScreenshotTool.qml).
    property bool screenshotOpen: false
    // `foo lock` (o logind antes de suspender): la pantalla de bloqueo lo escucha (lock/Lock.qml).
    signal lockRequested()
    property bool welcomeOpen: false
    // Sube cada vez que cambia el contenido de un fondo sin cambiar su nombre: se vuelve a cargar.
    property int wallpaperReload: 0
    // La ventana de ajustes y la pestaña en que se abre (ver settings/SettingsWindow.qml).
    property bool settingsOpen: false
    property string settingsTab: ""
    // Cuántas veces se pidió una pestaña: la ventana navega por su cuenta (clics, búsqueda), así que
    // pedir la misma pestaña otra vez tiene que llevarla igual.
    property int settingsTabRequest: 0
    // Pestaña del lanzador (`apps`, `emoji`, `packages`, `clipboard`…; vacía hasta abrirlo: la
    // primera vez es `launcher.tab`). Se recuerda mientras corre la shell. `foo launcher open
    // <pestaña>` la cambia (launcher/Launcher.qml).
    property string launcherTab: ""
    property var launcherItems: []
    property string launcherNote: ""
    // Cuántas aplicaciones coinciden en total (el pie del lanzador: «N aplicaciones»).
    property int launcherTotal: 0
    // La búsqueda completa de esta consulta ya respondió (la rápida de paquetes ya no se usa).
    property bool launcherFullReplied: false
    // Monitor enfocado: el lanzador se abre ahí.
    readonly property string focusedOutputName: {
        for (const o of snapshot.outputs)
            if (o.focused) return o.name;
        return "";
    }

    // Menú de Wi-Fi: redes a la vista y estado de la última acción.
    property var wifiList: []
    property bool wifiScanning: false
    property string wifiBusy: ""      // red a la que se está conectando
    property string wifiError: ""
    // Menú de Bluetooth: estado de la última acción.
    property string btBusy: ""        // dirección del dispositivo en curso
    property string btError: ""
    property bool btScanning: false   // buscando dispositivos cercanos
    property string btPairing: ""     // dirección que se está emparejando
    property string btPinFor: ""      // dirección que pidió un PIN

    // Configuración de foo (docs/config.md). Valores por defecto hasta que food responda.
    // La configuración ya llegó de food (hasta entonces `config` tiene los valores por defecto).
    property bool configLoaded: false
    property var config: ({
        bar: {
            style: "modular", position: "top", height: 40, width: 34, island: false,
            layout: {
                start: ["launcher", "workspaces", "title"],
                center: ["clock"],
                end: ["foodies", "tray", "notifications", "media", "cpu", "memory", "network", "wifi",
                      "bluetooth", "volume", "battery", "settings", "status"]
            }
        },
        launcher: { terminal: "", results: 8 },
        foodies: { enabled: true, dock: true, corner: "bottom-right", size: 96, bar: true, connect_agents: true },
        notifications: { position: "top-right", timeout: 7, max_visible: 4, history: 100, monitors: "focused", sound: true, sound_volume: 100, default_sound: "", group: true },
        osd: { enabled: true, position: "bottom", timeout: 1500 },
        power: { countdown: 10 },
        tray: { enabled: true },
        wallpaper: { enabled: true, image: "", dir: "", fit: "fill" }
    })
    // El tema de colores ya resuelto (docs/themes.md). El de por defecto (`foo-green`) hasta que food responda.
    // Ya llegó el tema de food (el primero no se funde: Theme.qml).
    property bool themeLoaded: false
    property var theme: ({
        name: "foo-green",
        colors: { base: "#141218", surface: "#2b2930", accent: "#9cd67d", text: "#e6e0e9", dim: "#cac4d0", danger: "#f2b8b5" }
    })
    readonly property var focusedWindow: {
        for (const w of snapshot.windows)
            if (w.focused) return w;
        return null;
    }

    // Binario del CLI; se puede cambiar con FOO_BIN.
    readonly property string fooBin: Quickshell.env("FOO_BIN") || "foo"
    readonly property string socketPath:
        (Quickshell.env("XDG_RUNTIME_DIR") || "/tmp") + "/foo/food.sock"

    // Toda acción de la UI pasa por el CLI `foo` (así lo que hace la UI también lo puede hacer
    // un agente). Si ya hay una en curso, queda pendiente solo la última.
    function act(args) {
        if (actionProcess.running) {
            actionProcess.pending = args;
            return;
        }
        actionProcess.command = [fooBin].concat(args);
        actionProcess.running = true;
    }

    // Enfoca un workspace: `foo focus workspace <ref>`.
    function focusWorkspace(ws) {
        // Los workspaces sin idx (nombrados en Hyprland) se enfocan por nombre.
        act(["focus", "workspace", ws.idx > 0 ? String(ws.idx) : "name:" + ws.name]);
    }

    function toggleMute() { act(["volume", "toggle-mute"]); }
    function toggleWifi() { act(["network", "wifi", system.network.wifi_enabled ? "off" : "on"]); }
    function toggleBluetooth() { act(["bluetooth", system.bluetooth.powered ? "off" : "on"]); }
    function changeVolume(points) { act(["volume", points >= 0 ? "up" : "down", String(Math.abs(points))]); }

    // Redes Wi-Fi a la vista (se piden a food). Con `rescan` se pide un escaneo nuevo, que tarda
    // unos segundos: va por una conexión propia para no frenar las demás.
    function requestWifiList(rescan) {
        wifiScanning = rescan;
        wifiSock.pendingRequest = JSON.stringify({ request: "wifi_list", rescan: rescan });
        wifiSock.connected = false;
        wifiSock.connected = true;
    }

    // Conecta a una red: `foo network wifi connect <red> [--password-stdin]`. La contraseña
    // se manda por la entrada estándar del CLI, no como argumento de `foo`.
    function connectWifi(ssid, password) {
        if (wifiProc.running) return;
        wifiBusy = ssid;
        wifiError = "";
        wifiProc.secret = password || "";
        wifiProc.command = [fooBin, "network", "wifi", "connect", ssid]
            .concat(password ? ["--password-stdin"] : []);
        wifiProc.running = true;
    }

    function disconnectWifi() {
        if (wifiProc.running) return;
        wifiBusy = " ";
        wifiError = "";
        wifiProc.secret = "";
        wifiProc.command = [fooBin, "network", "wifi", "disconnect"];
        wifiProc.running = true;
    }

    function openLauncher() { launcherOpen = true; }
    function closeLauncher() { launcherOpen = false; launcherBeside = false; }
    function toggleLauncher() {
        launcherOpen = !launcherOpen;
        if (!launcherOpen) launcherBeside = false;
    }
    function openWallpaperPicker() { wallpaperPickerOpen = true; }
    function closeWallpaperPicker() { wallpaperPickerOpen = false; }
    function openPowerMenu() { powerMenuOpen = true; }
    function closePowerMenu() { powerMenuOpen = false; }
    function openWelcome() { welcomeOpen = true; }
    function closeWelcome() { welcomeOpen = false; }
    function openSettings(tab) { if (tab) { settingsTab = tab; settingsTabRequest++; } settingsOpen = true; }
    function closeSettings() { settingsOpen = false; }

    // Busca en el lanzador (se pide a food; vacío = lo más usado de la pestaña). Sin prefijo se busca
    // lo de la pestaña activa; un prefijo (`:`, `!`, `;`) pasa por encima. Cada búsqueda va por su propia
    // conexión, así que una respuesta vieja no pisa a una nueva.
    function searchLauncher(query) {
        // Los emojis se muestran en una cuadrícula: caben bastantes más que en la lista.
        const tab = launcherTab || "apps";
        const limit = tab === "emoji" ? 150 : undefined;
        launcherFullReplied = false;
        // Paquetes: el AUR y Flatpak tardan más de un segundo (red). Se pide aparte la búsqueda
        // rápida, solo de los repositorios, y se muestra enseguida; la completa la reemplaza cuando llega.
        if (tab === "packages" && query !== "") {
            appsFastSock.pendingRequest = JSON.stringify({
                request: "launcher_search", query: query, tab: tab, limit: limit, fast: true
            });
            appsFastSock.connected = false;
            appsFastSock.connected = true;
        } else {
            appsFastSock.connected = false;
        }
        appsSock.pendingRequest = JSON.stringify({
            request: "launcher_search", query: query, tab: tab, limit: limit
        });
        appsSock.connected = false;
        appsSock.connected = true;
    }

    // Activa un resultado ejecutando su acción con `foo` (lanzar, enfocar, abrir o correr) y cierra
    // el lanzador. La UI no necesita saber qué hace cada tipo.
    function runItem(item) {
        // Abierto con `Ctrl+Mod+Space`: la aplicación va al lado de la ventana con foco.
        if (launcherBeside && item.action && item.action[0] === "launch" && item.action.length === 2)
            act(["launch", item.action[1], "--beside"]);
        else
            act(item.action);
        closeLauncher();
    }

    // Busca dispositivos cercanos durante 12 segundos (`foo bluetooth scan`). Mientras tanto se
    // pide el estado seguido, así los que aparecen se ven enseguida.
    function scanBluetooth(seconds) {
        if (btScanProc.running || btPairProc.running) return;
        btScanning = true;
        btError = "";
        btScanProc.command = [fooBin, "bluetooth", "scan", "--seconds", String(seconds || 12), "--json"];
        btScanProc.running = true;
        btScanPoll.restart();
    }

    // Corta la búsqueda (el botón «Detener» de los ajustes).
    function stopBluetoothScan() { btScanProc.running = false; }

    // Empareja un dispositivo visto en la búsqueda (`foo bluetooth pair`). Si pide un PIN, queda
    // en `btPinFor` hasta que la UI lo reintente con `pin`.
    function pairBluetooth(address, pin) {
        if (btPairProc.running) return;
        btPairing = address;
        btPinFor = "";
        btError = "";
        btPairProc.command = [fooBin, "bluetooth", "pair", address, "--json"]
            .concat(pin ? ["--pin", pin] : []);
        btPairProc.running = true;
    }

    function forgetBluetooth(address) { runBluetooth(address, "forget"); }

    // Con `--json` el CLI avisa los errores como {"error":{"kind":…,"message":…}} por stderr.
    function jsonError(text) {
        const line = (text || "").split("\n").find(l => l.trim() !== "") || "";
        try {
            const e = JSON.parse(line).error;
            if (e) return { kind: e.kind || "", message: e.message || "" };
        } catch (err) {}
        return { kind: "", message: errorText(text) };
    }

    function connectBluetooth(address) { runBluetooth(address, "connect"); }
    function disconnectBluetooth(address) { runBluetooth(address, "disconnect"); }
    function runBluetooth(address, verb) {
        if (btProc.running) return;
        btBusy = address;
        btError = "";
        btProc.command = [fooBin, "bluetooth", verb, address];
        btProc.running = true;
    }

    // Primera línea del error de un comando: sin el prefijo `foo: ` y sin la sugerencia final.
    function errorText(text) {
        const line = (text || "").split("\n").find(l => l.trim() !== "") || "";
        return line.replace(/^foo: /, "");
    }

    Process {
        id: wifiProc
        property string secret: ""
        property int code: 0
        stdinEnabled: true
        stderr: StdioCollector { id: wifiErr }
        onStarted: if (secret !== "") { write(secret + "\n"); secret = ""; }
        onExited: exitCode => { code = exitCode; wifiDone.restart(); }
    }

    // Se espera un instante a que termine de llegar el stderr antes de leerlo.
    Timer {
        id: wifiDone
        interval: 150
        onTriggered: {
            root.wifiError = wifiProc.code === 0 ? "" : root.errorText(wifiErr.text);
            root.wifiBusy = "";
            root.refreshSystem(true);
            root.requestWifiList(false);
        }
    }

    Process {
        id: btProc
        property int code: 0
        stderr: StdioCollector { id: btErr }
        onExited: exitCode => { code = exitCode; btDone.restart(); }
    }

    Process {
        id: btScanProc
        property int code: 0
        stderr: StdioCollector { id: btScanErr }
        onExited: exitCode => { code = exitCode; btScanDone.restart(); }
    }

    Timer {
        id: btScanDone
        interval: 150
        onTriggered: {
            root.btScanning = false;
            btScanPoll.stop();
            if (btScanProc.code !== 0) root.btError = root.jsonError(btScanErr.text).message;
            root.refreshSystem(true);
        }
    }

    Timer {
        id: btScanPoll
        interval: 2000
        repeat: true
        onTriggered: root.refreshSystem(true)
    }

    Process {
        id: btPairProc
        property int code: 0
        stderr: StdioCollector { id: btPairErr }
        onExited: exitCode => { code = exitCode; btPairDone.restart(); }
    }

    Timer {
        id: btPairDone
        interval: 150
        onTriggered: {
            if (btPairProc.code !== 0) {
                const e = root.jsonError(btPairErr.text);
                if (e.kind === "pin_required") root.btPinFor = root.btPairing;
                else root.btError = e.message;
            }
            root.btPairing = "";
            root.refreshSystem(true);
        }
    }

    Timer {
        id: btDone
        interval: 150
        onTriggered: {
            root.btError = btProc.code === 0 ? "" : root.errorText(btErr.text);
            root.btBusy = "";
            root.refreshSystem(true);
        }
    }

    Socket {
        id: appsSock
        property string pendingRequest: ""
        path: root.socketPath
        parser: SplitParser {
            onRead: line => {
                try {
                    const reply = JSON.parse(line);
                    if (reply.ok && Array.isArray(reply.ok.results)) {
                        root.launcherFullReplied = true;
                        root.launcherItems = reply.ok.results;
                        root.launcherNote = reply.ok.note || "";
                        root.launcherTotal = reply.ok.total || reply.ok.results.length;
                    }
                } catch (e) {
                    console.warn("foo: respuesta inválida de food:", e);
                }
                appsSock.connected = false;
            }
        }
        onConnectedChanged: if (connected && pendingRequest !== "") {
            write(pendingRequest + "\n");
            flush();
        }
    }

    // La búsqueda rápida de paquetes (solo repositorios). Si la completa ya llegó, se descarta.
    Socket {
        id: appsFastSock
        property string pendingRequest: ""
        path: root.socketPath
        parser: SplitParser {
            onRead: line => {
                try {
                    const reply = JSON.parse(line);
                    if (!root.launcherFullReplied && reply.ok && Array.isArray(reply.ok.results)) {
                        root.launcherItems = reply.ok.results;
                        root.launcherNote = reply.ok.note || "";
                        root.launcherTotal = reply.ok.total || reply.ok.results.length;
                    }
                } catch (e) {
                    console.warn("foo: respuesta inválida de food:", e);
                }
                appsFastSock.connected = false;
            }
        }
        onConnectedChanged: if (connected && pendingRequest !== "") {
            write(pendingRequest + "\n");
            flush();
        }
    }

    // Conexión aparte para la lista de redes (un pedido, una respuesta).
    Socket {
        id: wifiSock
        property string pendingRequest: ""
        path: root.socketPath
        parser: SplitParser {
            onRead: line => {
                try {
                    const reply = JSON.parse(line);
                    if (Array.isArray(reply.ok)) root.wifiList = reply.ok;
                    else if (reply.error) root.wifiError = reply.error;
                } catch (e) {
                    console.warn("foo: respuesta inválida de food:", e);
                }
                root.wifiScanning = false;
                wifiSock.connected = false;
            }
        }
        onConnectedChanged: if (connected && pendingRequest !== "") {
            write(pendingRequest + "\n");
            flush();
        }
    }

    Process {
        id: actionProcess
        property var pending: null
        onRunningChanged: {
            if (running) return;
            if (pending) {
                const next = pending;
                pending = null;
                root.act(next);
            } else {
                // Terminó la última acción: se pide el estado ya, sin esperar al sondeo de food.
                root.refreshSystem(true);
            }
        }
    }

    // Conexión de pedidos: un pedido en vuelo, respuesta de una línea.
    Socket {
        id: query
        path: root.socketPath
        parser: SplitParser {
            onRead: line => {
                try {
                    const reply = JSON.parse(line);
                    // Las respuestas llegan en orden; se distinguen por su contenido.
                    if (reply.ok && reply.ok.workspaces) root.snapshot = reply.ok;
                    else if (reply.ok && reply.ok.bar) { root.config = reply.ok; root.configLoaded = true; }
                    else if (reply.ok && reply.ok.colors) { root.theme = reply.ok; root.themeLoaded = true; }
                    else if (reply.ok && reply.ok.audio) root.system = reply.ok;
                } catch (e) {
                    console.warn("foo: respuesta inválida de food:", e);
                }
            }
        }
        onConnectedChanged: if (connected) { refresh(); refreshConfig(); refreshSystem(); }
    }

    // Conexión de eventos: después de `subscribe` solo llegan eventos.
    Socket {
        id: events
        path: root.socketPath
        parser: SplitParser {
            onRead: line => {
                if (line.indexOf('"event":"launcher"') !== -1) {
                    try {
                        const event = JSON.parse(line);
                        const action = event.action;
                        // `foo launcher open emoji`: con pestaña, se abre ahí (y un toggle con otra
                        // pestaña que la abierta cambia de pestaña en vez de cerrar).
                        if (event.tab && action !== "close") {
                            const other = root.launcherOpen && root.launcherTab !== event.tab;
                            root.launcherTab = event.tab;
                            if (other) return;
                        }
                        // `foo launcher open --beside` (`Ctrl+Mod+Space`); cualquier otra apertura, no.
                        if (action !== "close") root.launcherBeside = event.beside === true;
                        if (action === "toggle") root.toggleLauncher();
                        else if (action === "open") root.openLauncher();
                        else if (action === "close") root.closeLauncher();
                    } catch (e) {
                        console.warn("foo: evento inválido de food:", e);
                    }
                }
                else if (line.indexOf('"event":"wallpaper_reload"') !== -1) {
                    root.wallpaperReload += 1;
                }
                else if (line.indexOf('"event":"wallpaper_picker"') !== -1) {
                    try {
                        const action = JSON.parse(line).action;
                        if (action === "toggle") root.wallpaperPickerOpen = !root.wallpaperPickerOpen;
                        else root.wallpaperPickerOpen = action === "open";
                    } catch (err) {
                        console.warn("foo: evento inválido de food:", err);
                    }
                }
                else if (line.indexOf('"event":"screenshot_tool"') !== -1) {
                    try {
                        const action = JSON.parse(line).action;
                        if (action === "toggle") root.screenshotOpen = !root.screenshotOpen;
                        else root.screenshotOpen = action === "open";
                    } catch (err) {
                        console.warn("foo: evento inválido de food:", err);
                    }
                }
                else if (line.indexOf('"event":"lock"') !== -1) root.lockRequested();
                else if (line.indexOf('"event":"power_menu"') !== -1) {
                    try {
                        const action = JSON.parse(line).action;
                        if (action === "toggle") root.powerMenuOpen = !root.powerMenuOpen;
                        else root.powerMenuOpen = action === "open";
                    } catch (err) {
                        console.warn("foo: evento inválido de food:", err);
                    }
                }
                else if (line.indexOf('"event":"welcome"') !== -1) {
                    try {
                        const action = JSON.parse(line).action;
                        if (action === "toggle") root.welcomeOpen = !root.welcomeOpen;
                        else root.welcomeOpen = action === "open";
                    } catch (err) {
                        console.warn("foo: evento inválido de food:", err);
                    }
                }
                else if (line.indexOf('"event":"settings"') !== -1) {
                    try {
                        const e = JSON.parse(line);
                        if (e.tab) { root.settingsTab = e.tab; root.settingsTabRequest++; }
                        if (e.action === "toggle") root.settingsOpen = !root.settingsOpen;
                        else root.settingsOpen = e.action !== "close";
                    } catch (err) {
                        console.warn("foo: evento inválido de food:", err);
                    }
                }
                else if (line.indexOf('"config_changed"') !== -1) root.refreshConfig();
                else if (line.indexOf('"system_changed"') !== -1) root.refreshSystem();
                else if (line.indexOf('"event"') !== -1) debounce.restart();
            }
        }
        onConnectedChanged: {
            root.connected = connected;
            if (connected) {
                write('{"request":"subscribe"}\n');
                flush();
            }
        }
    }

    function refresh() {
        if (!query.connected) return;
        query.write('{"request":"snapshot"}\n');
        query.flush();
    }

    function refreshSystem(fresh) {
        if (!query.connected) return;
        query.write(fresh ? '{"request":"system","fresh":true}\n' : '{"request":"system"}\n');
        query.flush();
    }

    function refreshConfig() {
        if (!query.connected) return;
        query.write('{"request":"config"}\n');
        query.write('{"request":"theme"}\n');
        query.flush();
    }

    // Junta ráfagas de eventos en un solo pedido.
    Timer {
        id: debounce
        interval: 30
        onTriggered: root.refresh()
    }

    // Si food no está o se cae, se reintenta cada 2 segundos.
    Timer {
        interval: 2000
        running: true
        repeat: true
        triggeredOnStart: true
        onTriggered: {
            if (!events.connected) events.connected = true;
            if (!query.connected) query.connected = true;
        }
    }
}
