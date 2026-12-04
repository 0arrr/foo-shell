// Hoja de pruebas de la pantalla de bloqueo (LockContent.qml) en cada estado del artboard «Dock,
// capturas y bloqueo». El artboard la muestra en un recuadro de 720 × 405 con radio 20 (en 60, 195 del
// lienzo); acá se dibuja igual, en el mismo lugar, para recortar los dos igual. `SHEET_FULL=yes` la
// dibuja a pantalla completa (1920 × 1080), como queda de verdad. Nunca comprueba una contraseña.
// `tools/dock-lock-sheet.sh <carpeta> [idioma]` guarda lock-<estado>.png (qml6 offscreen, sin sesión).
import QtQuick
import QtQuick.Shapes
import "../"

Rectangle {
    id: sheet
    // El estilo (`--STYLE=`, de `FOO_STYLE`) y, en vidrio o pixel art, un fondo de mentira detrás.
    SheetStyle {}
    readonly property var theme: Theme {}
    readonly property bool full: arg("SHEET_FULL") === "yes"
    width: full ? 1920 : 1440
    height: full ? 1080 : 800
    color: "#1a1620"   // i18n: no (el escritorio del artboard)

    function arg(name) {
        const args = Qt.application.arguments;
        for (let i = 0; i < args.length; i++)
            if (args[i].indexOf("--" + name + "=") === 0) return args[i].slice(name.length + 3);
        return "";
    }
    readonly property string out: arg("SHEET_OUT")
    // `clock` (vacío), `typing` (con algo escrito) o `wrong` (contraseña incorrecta).
    readonly property string state_: arg("SHEET_STATE") || "clock"

    Component.onCompleted: { const lang = arg("SHEET_LANG"); if (lang) Tr.setting = lang; }

    Item {
        id: frame
        x: sheet.full ? 0 : 60
        y: sheet.full ? 0 : 195
        width: sheet.full ? sheet.width : 720
        height: sheet.full ? sheet.height : 405

        LockContent {
            id: content
            anchors.fill: parent
            palette_: sheet.theme.colors
            // i18n: no (los datos de ejemplo del artboard: 05:00 del lunes 30 de noviembre, «U»)
            now: new Date(2026, 10, 30, 5, 0, 0)
            userName: "usuario"
            error: sheet.state_ === "wrong"
            password: sheet.state_ === "typing" ? "secreto" : ""   // i18n: no
            onSubmit: console.log("ACT (no se hace) submit")   // i18n: no
        }
    }
    // Las esquinas redondeadas del recuadro (radio 20): se pinta el fondo afuera.
    Shape {
        visible: !sheet.full
        x: frame.x
        y: frame.y
        width: frame.width
        height: frame.height
        preferredRendererType: Shape.CurveRenderer
        ShapePath {
            fillColor: sheet.color
            strokeWidth: -1
            fillRule: ShapePath.OddEvenFill
            PathRectangle { x: -1; y: -1; width: frame.width + 2; height: frame.height + 2 }
            PathRectangle { x: 0; y: 0; width: frame.width; height: frame.height; radius: 20 }
        }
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
