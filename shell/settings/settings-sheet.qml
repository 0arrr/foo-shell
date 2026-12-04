// Hoja de pruebas de la ventana de ajustes (SettingsContent.qml) en cada página del artboard
// «Configuración», con un `foo` de mentira que no hace nada y los datos de ejemplo del artboard (solo
// acá, para comparar). `tools/settings-sheet.sh <carpeta> [idioma]` guarda settings-<página>.png
// (qml6 offscreen, sin sesión).
import QtQuick
import "../"

Item {
    id: sheet
    // El estilo (`--STYLE=`, de `FOO_STYLE`) y, en vidrio o pixel art, un fondo de mentira detrás.
    SheetStyle { id: sheetStyle }
    readonly property var theme: Theme {}
    width: 1280
    height: Number(arg("SETTINGS_HEIGHT")) || 800

    function arg(name) {
        const args = Qt.application.arguments;
        for (let i = 0; i < args.length; i++)
            if (args[i].indexOf("--" + name + "=") === 0) return args[i].slice(name.length + 3);
        return "";
    }
    readonly property string out: arg("SETTINGS_OUT")
    readonly property string pageName: arg("SETTINGS_PAGE") || "bar"
    Component.onCompleted: { const lang = arg("SETTINGS_LANG"); if (lang) Tr.setting = lang; }

    // i18n: no (todo lo de abajo son datos de ejemplo del artboard)
    QtObject {
        id: fakeFoo
        property var config: ({
            bar: { style: "modular", island: false, notch: true, expand: true, height: 40, monitors: [] },
            theme: { name: "foo", style: sheetStyle.kind, auto: false, mode: "dark", scheme: "tonal-spot", font: "Roboto Flex", mono_font: "", apps: true,
                targets: { gtk: true, qt: true, kitty: true, foot: false, nvim: true, borders: true } },
            dock: { enabled: true, autohide: false, exclusive: false, running: true, size: 48,
                pinned: ["firefox.desktop", "org.gnome.Nautilus.desktop", "kitty.desktop", "code.desktop"] },
            launcher: { tab: "apps", results: 60, emoji: "copy", terminal: "", packages: { aur: true, flatpak: true, min_chars: 2 } },
            power: { countdown: 10, confirm: { hibernate: true, logout: true, reboot: true, poweroff: true } },
            notifications: { critical_in_dnd: true, sound: true, position: "top-right", timeout: 5 },
            lock: { theme: true, blur: true, before_sleep: true },
            idle: { dim: 4, lock: 5, off: 10, suspend: 30, media_inhibit: true },
            wallpaper: { dir: "/home/persona/Imágenes/Fondos", transition: "grow" }
        })
        property var snapshot: ({
            compositor: "niri",
            outputs: [{ name: "DP-1" }, { name: "HDMI-A-1" }],
            workspaces: [1, 2, 3, 4, 5, 6].map(n => ({ id: n, idx: n, output: "DP-1", active: n === 2, windows: [1, 2, 3, 5].indexOf(n) >= 0 ? 1 : 0 })),
            keyboard: { short: "ES" }
        })
        property var system: ({
            network: { available: true, wifi_present: true, wifi_enabled: true, airplane: false, connectivity: "full",
                active: { kind: "wifi", name: "Mi red" },
                wired: [{ device: "enp5s0", state: "connected", connected: true, speed: 1000, ipv4: "192.168.1.20" }] },
            audio: { available: true, volume: 45, muted: false, mic: { available: true, volume: 70, muted: false } },
            battery: { available: true, percent: 57 },
            weather: { available: true, temperature: 22, icon: "cloudy" },
            bluetooth: { available: true, powered: true, discoverable: false, connected: [], discovered: [], paired: [
                { name: "Auriculares", address: "a", connected: true, battery: 80 },
                { name: "Teclado", address: "b", connected: false },
                { name: "Mouse", address: "c", connected: false } ] }
        })
        property var wifiList: [
            { ssid: "Mi red", in_use: true, security: "WPA2", known: true, signal: 90 },
            { ssid: "Vecino 5G", in_use: false, security: "WPA2", known: false, signal: 60 },
            { ssid: "Invitados", in_use: false, security: "", known: false, signal: 40 },
            { ssid: "Oficina", in_use: false, security: "WPA3", known: false, signal: 15 } ]
        property string wifiBusy: ""
        property bool btScanning: false
        property string btBusy: ""
        property string btPairing: ""
        function act(args) { console.log("ACT (no se hace) " + args.join(" ")); }
        function requestWifiList() {}
        function connectWifi() {}
        function disconnectWifi() {}
        function scanBluetooth() {}
        function stopBluetoothScan() {}
        function connectBluetooth() {}
        function disconnectBluetooth() {}
        function pairBluetooth() {}
    }
    // La configuración en memoria (como ConfigWriter, sin escribir nada).
    QtObject {
        id: fakeWriter
        function read(key, fallback) {
            let node = fakeFoo.config;
            for (const part of key.split(".")) {
                if (node === undefined || node === null) return fallback;
                node = node[part];
            }
            return node === undefined ? fallback : node;
        }
        function set(key, value) { console.log("SET (no se hace) " + key + " " + JSON.stringify(value)); }
        function run(args) { console.log("RUN (no se hace) " + args.join(" ")); }
    }
    // Lo que contestaría `foo … --json`.
    QtObject {
        id: fakeRunner
        readonly property var answers: ({
            "launcher terminals": [{ id: "kitty", name: "Kitty", installed: true }, { id: "foot", name: "foot", installed: true }],
            "apps --limit 1000": [{ id: "firefox.desktop", name: "Firefox" }, { id: "org.gnome.Nautilus.desktop", name: "Archivos" },
                { id: "kitty.desktop", name: "Terminal" }, { id: "code.desktop", name: "Visual Studio Code" }],
            "power profile": { available: true, current: "balanced", profiles: ["power-saver", "balanced", "performance"] },
            "greeter": { installed: true, active: true },
            // Los componentes de la máquina de desarrollo, como los vería OpenRGB (página RGB).
            "rgb": { backend: { program: "openrgb", installed: true, error: null, i2c: false }, devices: [
                { id: "openrgb:ASRock Polychrome USB", name: "ASRock Polychrome USB", kind: "motherboard", source: "openrgb", controllable: true,
                    index: 0, modes: [{ name: "Off", colors: false }, { name: "Static", colors: true }, { name: "Breathing", colors: true },
                        { name: "Spectrum Cycle", colors: false }, { name: "Rainbow", colors: false }],
                    active_mode: "Static", zones: ["RGB LED 1 Header", "Addressable Header 1", "Addressable Header 2"], leds: 3, color: null, brightness: null },
                { id: "openrgb:Corsair iCUE LINK System Hub", name: "Corsair iCUE LINK System Hub", kind: "cooler", source: "openrgb", controllable: true,
                    index: 1, modes: [{ name: "Direct", colors: true }, { name: "Rainbow Wave", colors: false }],
                    active_mode: "Direct", zones: ["Fans"], leds: 34, color: null, brightness: null },
                { id: "usb:3434:d030", name: "Keychron Link", kind: "keyboard", source: "usb", controllable: false, blocked: "not-listed",
                    modes: [], active_mode: null, zones: [], leds: 0, color: null, brightness: null }] },
            "keys": [
                { group: "modules", label: "Launcher", combo: "Super + Espacio" }, { group: "modules", label: "Emojis", combo: "Super + ." },
                { group: "modules", label: "Portapapeles", combo: "Super + V" }, { group: "modules", label: "Menú de energía", combo: "Super + Shift + E" },
                { group: "modules", label: "Configuración", combo: "Super + I" }, { group: "modules", label: "Cambiar diseño de la barra", combo: "Super + B" },
                { group: "modules", label: "Centro de notificaciones", combo: "Super + N" }, { group: "modules", label: "Bloquear", combo: "Super + L" },
                { group: "screenshots", label: "Región", combo: "Impr Pant" }, { group: "screenshots", label: "Pantalla completa", combo: "Shift + Impr Pant" },
                { group: "screenshots", label: "Herramienta de captura", combo: "Super + Shift + S" },
                { group: "media", label: "Subir volumen", combo: "Tecla de volumen +" }, { group: "media", label: "Bajar volumen", combo: "Tecla de volumen −" },
                { group: "media", label: "Silenciar", combo: "Tecla de silencio" }, { group: "media", label: "Brillo", combo: "Teclas de brillo" }],
            "system info": { cpu: "AMD Ryzen 7 9850X3D", gpus: [{ name: "AMD Radeon AI PRO R9700", vram_bytes: 34359738368 }],
                memory_text: "64 GB DDR5 6400 MHz", board: "ASRock B850M PRO RS WIFI", distro: "Arch Linux", kernel: "6.18.1-arch1-1",
                compositor: "niri", uptime_seconds: 11520 },
            "network saved": [{ name: "Mi red", type: "wifi", autoconnect: true }, { name: "Casa de la familia", type: "wifi", autoconnect: false }],
            "audio": { outputs: [{ id: 1, description: "Auriculares USB", default: true },
                    { id: 2, description: "Parlantes", default: false },
                    { id: 3, description: "Monitor DP-1", default: false }],
                apps: [{ id: 10, name: "Navegador", volume: 80, muted: false }, { id: 11, name: "Reproductor de música", volume: 60, muted: false }] },
            "notify dnd": { dnd: false },
            "notify apps": [{ app: "Discord", count: 4 }, { app: "Descargas", count: 2 }, { app: "foo screenshot", count: 1 }],
            "wallpaper": { dir: "/home/persona/Imágenes/Fondos" },
            "wallpaper list --colors": { dir: "/home/persona/Imágenes/Fondos", images: ["#3B2F4F", "#1F3A4D", "#5C3328", "#24402C", "#4A3A1E", "#2E2A44", "#183E3B", "#45263A"]
                .map((tint, i) => ({ name: "fondo-0" + (i + 1) + ".jpg", path: "/x/" + i, tint: tint, current: i === 2 })) },
            "theme list": [
                ["foo", "#d0bcff", "#4f378b", "#4a4458"], ["foo-blue", "#a8c7fa", "#0842a0", "#3e4759"], ["foo-green", "#9cd67d", "#235107", "#3b4b33"],
                ["foo-pink", "#ffb1c8", "#7b2949", "#5a3f47"], ["foo-orange", "#ffb77c", "#6d3a00", "#5a4332"], ["foo-teal", "#80d5d0", "#00504d", "#334b49"],
                ["catppuccin-mocha", "#cba6f7", "#45475a", "#313244"], ["tokyo-night", "#7aa2f7", "#3d59a1", "#292e42"], ["nord", "#88c0d0", "#434c5e", "#3b4252"],
                ["gruvbox", "#fabd2f", "#665c54", "#3c3836"], ["rose-pine", "#c4a7e7", "#403d52", "#26233a"]]
                .map(t => ({ name: t[0], colors: { accent: t[1], primary_container: t[2], secondary_container: t[3] } })),
            "display": { outputs: [
                    { name: "DP-1", enabled: true, primary: true, x: 0, y: 0, width: 2560, height: 1440, refresh: 165, scale: 1, transform: "normal",
                        modes: [{ width: 2560, height: 1440, refresh: 165 }, { width: 2560, height: 1440, refresh: 60 }, { width: 1920, height: 1080, refresh: 60 }] },
                    { name: "HDMI-A-1", enabled: true, primary: false, x: 2560, y: 180, width: 1920, height: 1080, refresh: 60, scale: 1.25, transform: "normal",
                        modes: [{ width: 1920, height: 1080, refresh: 60 }] }],
                night: { available: true, tool: "wlsunset", enabled: true, temperature: 4500, auto: false } }
        })
        function json(args, cb) {
            const key = args.join(" ");
            const value = answers[key];
            Qt.callLater(() => cb(value === undefined ? null : value, value === undefined ? "sin respuesta: " + key : ""));
        }
        function run(args, cb) { console.log("RUN (no se hace) " + args.join(" ")); if (cb) Qt.callLater(() => cb(true, "")); }
    }
    QtObject {
        id: fakeMedia
        readonly property bool available: true
        readonly property var current: ({ title: "Tema de ejemplo" })
    }
    QtObject {
        id: fakeStats
        readonly property var cpu: ({ percent: 12 })
        readonly property var memory: ({ percent: 34 })
        readonly property var temperature: 48
    }

    SettingsContent {
        id: content
        anchors.fill: parent
        foo: fakeFoo
        colors: sheet.theme.colors
        writer: fakeWriter
        runner: fakeRunner
        media: fakeMedia
        stats: fakeStats
        home: "/home/persona"
        page: sheet.pageName
    }
    Timer {
        interval: 1200
        running: sheet.out !== ""
        onTriggered: sheet.grabToImage(result => {
            result.saveToFile(sheet.out);
            console.log("SETTINGS_DONE " + sheet.out);
            Qt.quit();
        })
    }
}
