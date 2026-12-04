// Hoja de pruebas del lanzador (LauncherContent.qml) en cada estado de los artboards «Launcher» y
// «LauncherInstall», con un `foo` y una instalación de mentira (no ejecutan nada) y los datos de
// ejemplo de los artboards: solo acá, para comparar. `tools/launcher-sheet.sh <carpeta> [idioma]` guarda
// launcher-<estado>.png (qml6 offscreen, sin sesión).
import QtQuick
import "../"

Rectangle {
    id: sheet
    // El estilo (`--STYLE=`, de `FOO_STYLE`) y, en vidrio o pixel art, un fondo de mentira detrás.
    SheetStyle {}
    readonly property var theme: Theme {}

    function arg(name) {
        const args = Qt.application.arguments;
        for (let i = 0; i < args.length; i++)
            if (args[i].indexOf("--" + name + "=") === 0) return args[i].slice(name.length + 3);
        return "";
    }
    readonly property string out: arg("LAUNCHER_OUT")
    readonly property string stateName: arg("LAUNCHER_STATE") || "apps"
    // Los estados de «LauncherInstall» (con la pestaña Portapapeles) van en su marco de 880×760.
    readonly property bool install: ["install", "waiting", "auth", "auth-error", "working", "done", "clipboard", "failed"]
        .indexOf(stateName) >= 0
    readonly property bool extras: stateName === "extras"

    width: 880
    height: install ? 760 : 640
    color: "#0B0A0E"   // i18n: no (el fondo del artboard, solo en la hoja)

    Component.onCompleted: {
        const lang = arg("LAUNCHER_LANG");
        if (lang) Tr.setting = lang;
        // Sin animaciones: la captura es un instante (como el artboard con `animation: none`).
        Motion.config = { enabled: false };
        const tab = { apps: "apps", search: "apps", emoji: "emoji", packages: "packages", clipboard: "clipboard",
            extras: "apps", menu: "apps" }[stateName] || "packages";
        fakeFoo.launcherTab = tab;
        const query = { search: "studio", packages: "android" }[stateName]
            || (install && stateName !== "clipboard" ? "android" : "");
        content.query = query;
        fakeFoo.searchLauncher(query);
        content.current = 0;
        // El menú del clic derecho en la primera aplicación.
        if (stateName === "menu") menuSoon.start();
    }
    Timer {
        id: menuSoon
        interval: 300
        onTriggered: if (content.items.length > 0) content.openAppMenu(content.items[0], 420, 250)
    }

    // i18n: no (todo lo de abajo son datos de ejemplo de los artboards)
    QtObject {
        id: fakeFoo
        property var config: ({ launcher: { tab: "apps", emoji: "copy", results: 60, extras: sheet.extras, clipboard: true,
            packages: { aur: true, flatpak: true, min_chars: 2 } } })
        property string launcherTab: "apps"
        property var launcherItems: []
        property string launcherNote: ""
        property int launcherTotal: 0
        readonly property var apps: [
            ["Firefox", "Navegador web"], ["Archivos", "Explorador de archivos"], ["Terminal", "Línea de comandos"],
            ["Android Studio", "IDE para desarrollo Android"], ["Visual Studio Code", "Editor de código"],
            ["Configuración", "Ajustes del sistema"], ["Monitor del sistema", "Procesos y uso de recursos"],
            ["Discos", "Administrar unidades y particiones"], ["Calculadora", "Cálculos rápidos"]
        ]
        readonly property var emojis: [
            ["😀", "cara sonriente"], ["😂", "llorando de risa"], ["🥲", "sonrisa con lágrima"], ["😍", "enamorado"], ["😎", "anteojos de sol"],
            ["🤔", "pensando"], ["😅", "sonrisa con sudor"], ["😭", "llorando"], ["😡", "enojado"], ["🥳", "fiesta"],
            ["👍", "pulgar arriba"], ["👎", "pulgar abajo"], ["👏", "aplausos"], ["🙏", "por favor gracias"], ["💪", "fuerza bíceps"],
            ["👋", "saludo hola"], ["🤝", "apretón de manos"], ["✌️", "paz victoria"], ["🫶", "manos corazón"], ["👀", "ojos mirando"],
            ["❤️", "corazón rojo"], ["💜", "corazón violeta"], ["💔", "corazón roto"], ["🔥", "fuego"], ["✨", "brillos"],
            ["⭐", "estrella"], ["🎉", "confeti fiesta"], ["💯", "cien"], ["✅", "listo hecho"], ["❌", "cruz error"],
            ["☕", "café"], ["🧉", "mate"], ["🍕", "pizza"], ["🥩", "asado carne"], ["🍺", "cerveza"],
            ["🐱", "gato"], ["🐶", "perro"], ["🌙", "luna noche"], ["☀️", "sol"], ["🌧️", "lluvia"],
            ["💻", "computadora"], ["🐧", "pingüino linux"], ["🚀", "cohete"], ["🐛", "bicho bug"], ["⚽", "fútbol pelota"],
            ["🇦🇷", "bandera argentina"], ["🎮", "videojuego"], ["📦", "paquete caja"], ["🔋", "batería"], ["⚡", "rayo"]
        ]
        // «Launcher» trae cinco paquetes; «LauncherInstall», cuatro y en otro orden.
        readonly property var packages: sheet.install ? [
            ["android-tools", "extra", "Herramientas de la plataforma Android (adb, fastboot)", true, "repo"],
            ["scrcpy", "extra", "Muestra y controla dispositivos Android desde la PC", sheet.stateName === "done", "repo"],
            ["android-udev", "extra", "Reglas udev para conectar dispositivos Android", false, "repo"],
            ["android-studio", "aur", "IDE oficial para desarrollo Android", false, "aur"]
        ] : [
            ["android-tools", "extra", "Herramientas de la plataforma Android (adb, fastboot)", true, "repo"],
            ["android-udev", "extra", "Reglas udev para conectar dispositivos Android", false, "repo"],
            ["scrcpy", "extra", "Muestra y controla dispositivos Android desde la PC", false, "repo"],
            ["android-studio", "aur", "IDE oficial para desarrollo Android", false, "aur"],
            ["com.google.AndroidStudio", "flathub", "Android Studio como Flatpak", false, "flatpak"]
        ]
        // Como los daría `foo launcher search --tab clipboard` (cliphist no guarda cuándo se copió).
        readonly property var clips: [
            ["git clone https://github.com/usuario/m3-shell.git", "Texto", "code"],
            ["Imagen PNG de 241 KiB", "Imagen · 1920×1080", "image"],
            ["Reunión del lunes a las 10:00", "Texto", "text"],
            ["#D0BCFF", "Texto", "color"],
            ["sudo systemctl enable --now bluetooth", "Texto", "code"]
        ]
        function searchLauncher(q) {
            const query = q.trim().toLowerCase();
            const match = s => !query || s.toLowerCase().indexOf(query) >= 0;
            let items = [];
            if (launcherTab === "apps") {
                items = apps.filter(a => match(a[0] + " " + a[1])).map(a => ({ kind: "app", title: a[0], subtitle: a[1], action: ["launch", a[0]] }));
            } else if (launcherTab === "emoji") {
                items = emojis.filter(e => match(e[1])).map(e => ({ kind: "emoji", title: e[0], subtitle: e[1], action: ["emoji", "copy", e[0]] }));
            } else if (launcherTab === "packages") {
                items = packages.filter(p => match(p[0] + " " + p[2])).map(p => ({
                    kind: "package", title: p[0], subtitle: p[2], action: ["package", "install", p[0]],
                    secondary: p[3] ? ["package", "remove", p[0]] : undefined,
                    package: { name: p[0], repo: p[1], description: p[2], installed: p[3], source: p[4] } }));
            } else if (launcherTab === "clipboard") {
                items = clips.filter(c => match(c[0])).map((c, i) => ({ kind: "clip", title: c[0], subtitle: c[1], clip: c[2],
                    action: ["clipboard", "copy", String(41 - i)], secondary: ["clipboard", "delete", String(41 - i)] }));
            }
            launcherItems = items;
            launcherTotal = items.length;
            launcherNote = "";
        }
        function act(args) { console.log("ACT (no se hace) " + args.join(" ")); }
        function runItem(item) { act(item.action); }
        function closeLauncher() { console.log("CLOSE"); }
    }

    // La instalación de scrcpy en el estado pedido, como en «LauncherInstall».
    QtObject {
        id: fakeJob
        readonly property string phase: sheet.stateName
        readonly property var allLines: [
            "$ pkexec pacman -S --needed --noconfirm scrcpy",
            "resolviendo dependencias...", "buscando conflictos entre paquetes...",
            "Paquetes (2) scrcpy-common-1.0-1  scrcpy-1.0-1",
            ":: Procediendo con la instalación...", "descargando scrcpy-1.0-1-x86_64.pkg.tar.zst...",
            "verificando la integridad de los paquetes...", "instalando scrcpy-common...",
            "instalando scrcpy...", ":: Ejecutando hooks posteriores a la transacción..."
        ]
        property bool active: ["waiting", "auth", "auth-error", "working", "done", "failed"].indexOf(phase) >= 0
        property string name: "scrcpy"
        property string verb: "install"
        property string state: phase === "done" ? "done" : (phase === "failed" ? "failed" : "running")
        property int progress: phase === "working" ? 44 : (phase === "done" ? 100 : (phase === "failed" ? 67 : 0))
        property var lines: phase === "working" ? allLines.slice(0, 5)
            : (phase === "done" ? allLines : (phase === "failed" ? allLines.slice(0, 7) : allLines.slice(0, 1)))
        property string log: "~/.local/state/foo/install-scrcpy.log"
        property bool authPending: phase === "auth" || phase === "auth-error"
        property bool authFailed: phase === "auth-error"
        property bool authEcho: false
        property string authUser: "usuario"
        function start(item, verb) { console.log("JOB (no se hace) " + verb + " " + item.title); }
        function cancel() { console.log("CANCEL"); }
        function dismiss() { console.log("DISMISS"); }
        function submit(pw) { console.log("SUBMIT (no se hace)"); }
    }

    LauncherContent {
        id: content
        x: (sheet.width - 640) / 2
        y: sheet.install ? 36 : 40
        foo: fakeFoo
        colors: sheet.theme.colors
        job: fakeJob
        clipboardAvailable: sheet.install
    }

    Timer {
        interval: 1200
        running: sheet.out !== ""
        onTriggered: sheet.grabToImage(result => {
            result.saveToFile(sheet.out);
            console.log("LAUNCHER_DONE " + sheet.out);
            Qt.quit();
        })
    }
}
