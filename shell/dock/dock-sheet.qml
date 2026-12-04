// Hoja de pruebas del dock (DockContent.qml) en cada estado del artboard «Dock, capturas y bloqueo»,
// con los datos de ejemplo del artboard (solo acá, para comparar): ocho aplicaciones con su letra y su
// color, Firefox y VS Code abiertas, la Terminal con dos ventanas, VS Code enfocada. El lienzo es el del
// artboard (1440 × 800) y el dock queda donde está en el artboard, para recortar los dos igual.
// `tools/dock-lock-sheet.sh <carpeta> [idioma]` guarda dock-<estado>.png (qml6 offscreen, sin sesión).
import QtQuick
import "../"

Rectangle {
    id: sheet
    // El estilo (`--STYLE=`, de `FOO_STYLE`) y, en vidrio o pixel art, un fondo de mentira detrás.
    SheetStyle {}
    readonly property var theme: Theme {}
    width: 1440
    height: 800
    color: "#1a1620"   // i18n: no (el escritorio del artboard)

    function arg(name) {
        const args = Qt.application.arguments;
        for (let i = 0; i < args.length; i++)
            if (args[i].indexOf("--" + name + "=") === 0) return args[i].slice(name.length + 3);
        return "";
    }
    readonly property string out: arg("SHEET_OUT")
    // `normal`, `hover` (el mouse sobre VS Code) u `hidden` (escondido con dock.autohide).
    readonly property string state_: arg("SHEET_STATE") || "normal"
    readonly property int size: parseInt(arg("SHEET_SIZE") || "48")

    Component.onCompleted: { const lang = arg("SHEET_LANG"); if (lang) Tr.setting = lang; }

    // i18n: no (datos de ejemplo del artboard)
    readonly property var sample: [
        { id: "firefox", name: "Firefox", letter: "F", tint: "#5C3328", fg: "#FFDBD0", pinned: true, windows: [1], focused: false },
        { id: "files", name: "Archivos", letter: "A", tint: "#1F3A4D", fg: "#D3E3FD", pinned: true, windows: [], focused: false },
        { id: "terminal", name: "Terminal", letter: "T", tint: "#24402C", fg: "#B7F397", pinned: true, windows: [2, 3], focused: false },
        { id: "code", name: "Visual Studio Code", letter: "V", tint: "#0F4C5C", fg: "#B8EAFF", pinned: true, windows: [4], focused: true },
        { id: "studio", name: "Android Studio", letter: "A", tint: "#4C4C1F", fg: "#E6E6A8", pinned: true, windows: [], focused: false },
        { id: "settings", name: "Configuración", letter: "C", tint: "#4F378B", fg: "#EADDFF", pinned: true, windows: [], focused: false },
        { id: "spotify", name: "Spotify", letter: "S", tint: "#2E2A44", fg: "#E8DEF8", pinned: false, windows: [], focused: false },
        { id: "discord", name: "Discord", letter: "D", tint: "#3B2F4F", fg: "#EADDFF", pinned: false, windows: [], focused: false }
    ]

    DockContent {
        id: dockContent
        anchors.horizontalCenter: parent.horizontalCenter
        anchors.bottom: parent.bottom
        // Escondido: baja todo su alto más el margen (como Dock.qml).
        anchors.bottomMargin: sheet.state_ === "hidden" ? -(implicitHeight + 40) : 20
        palette_: sheet.theme.colors
        items: sheet.sample
        size: sheet.size
        forcedHover: sheet.state_ === "hover" ? 3 : -1
        onActivated: item => console.log("ACT (no se hace) " + item.id)   // i18n: no
        // `menu`: el menú del clic derecho abierto en Terminal (fijada, con ventanas).
    }
    Timer {
        interval: 200
        running: sheet.state_ === "menu"
        onTriggered: dockContent.openMenuFor(2)
    }

    Timer {
        interval: 700
        running: sheet.out !== ""
        onTriggered: sheet.grabToImage(result => {
            result.saveToFile(sheet.out);
            console.log("SHEET_DONE " + sheet.out);
            Qt.quit();
        })
    }
}
