// Hoja de pruebas de la barra de capturas (ScreenshotContent.qml) en cada estado del artboard «Dock,
// capturas y bloqueo», en el lienzo del artboard (1440 × 800) y en el mismo lugar, para recortar los
// dos igual. Nunca captura nada: el disparador solo anota.
// `tools/dock-lock-sheet.sh <carpeta> [idioma]` guarda shot-<estado>.png (qml6 offscreen, sin sesión).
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
    readonly property string mode: arg("SHEET_MODE") || "region"
    readonly property int delay: parseInt(arg("SHEET_DELAY") || "0")
    readonly property string output: arg("SHEET_OUTPUT") || "both"
    // `toast`: el aviso de la captura hecha (con la barra, como en el artboard).
    readonly property bool toast: arg("SHEET_TOAST") === "yes"
    readonly property string hover: arg("SHEET_HOVER")
    readonly property bool focusRing: arg("SHEET_FOCUS") === "yes"

    Component.onCompleted: { const lang = arg("SHEET_LANG"); if (lang) Tr.setting = lang; }

    ScreenshotContent {
        id: content
        anchors.left: parent.left
        anchors.right: parent.right
        anchors.top: parent.top
        height: implicitHeight
        palette_: sheet.theme.colors
        mode: sheet.mode
        delay: sheet.delay
        output: sheet.output
        forcedHover: sheet.hover
        // i18n: no (la carpeta de ejemplo del artboard)
        toast: !sheet.toast ? "" : (sheet.delay > 0
            ? Tr.t(sheet.output === "copy" ? "screenshot-toast-delay-copy" : "screenshot-toast-delay-save",
                   { target: sheet.mode, delay: sheet.delay, folder: "~/Imágenes/Capturas" })
            : Tr.t(sheet.output === "copy" ? "screenshot-toast-pick-copy" : "screenshot-toast-pick-save",
                   { target: sheet.mode, folder: "~/Imágenes/Capturas" }))
        onShoot: console.log("ACT (no se hace) shoot")   // i18n: no
        onClose: console.log("CLOSE")   // i18n: no
    }

    Timer {
        interval: 700
        running: sheet.out !== ""
        onTriggered: {
            if (sheet.focusRing) content.nextItemInFocusChain(true).forceActiveFocus(Qt.TabFocusReason);
            grab.start();
        }
    }
    Timer {
        id: grab
        interval: 200
        onTriggered: sheet.grabToImage(result => {
            result.saveToFile(sheet.out);
            console.log("SHEET_DONE " + sheet.out);
            Qt.quit();
        })
    }
}
