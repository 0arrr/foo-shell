// Hoja de pruebas del menú de energía: la tarjeta (PowerMenuCard.qml) en cada fase del diseño, con un
// `foo` de mentira que no hace nada. `tools/power-sheet.sh <carpeta> [idioma]` guarda power-<fase>.png
// (qml6 offscreen, sin sesión). Nunca ejecuta una acción: `act` solo anota.
import QtQuick
import "../"

Rectangle {
    id: sheet
    // El estilo (`--STYLE=`, de `FOO_STYLE`) y, en vidrio o pixel art, un fondo de mentira detrás.
    SheetStyle {}
    readonly property var theme: Theme {}
    width: 880
    height: 600
    color: "#0b0f0a"   // i18n: no (el fondo del artboard, en verde)

    function arg(name) {
        const args = Qt.application.arguments;
        for (let i = 0; i < args.length; i++)
            if (args[i].indexOf("--" + name + "=") === 0) return args[i].slice(name.length + 3);
        return "";
    }
    readonly property string out: arg("POWER_OUT")
    readonly property string phase: arg("POWER_PHASE") || "menu"
    readonly property int action: parseInt(arg("POWER_ACTION") || "-1")
    readonly property bool canHibernate: arg("POWER_HIBERNATE") !== "no"

    Component.onCompleted: { const lang = arg("POWER_LANG"); if (lang) Tr.setting = lang; }

    QtObject {
        id: fakeFoo
        property var config: ({ power: { countdown: 10 } })
        function act(args) { console.log("ACT (no se hace) " + args.join(" ")); }   // i18n: no
        function closePowerMenu() { console.log("CLOSE"); }   // i18n: no
    }

    PowerMenuCard {
        anchors.fill: parent
        foo: fakeFoo
        palette_: sheet.theme.colors
        info: ({ user: "arao", host: "foo", uptime_seconds: 11520, can_hibernate: sheet.canHibernate })   // i18n: no
        startPhase: sheet.phase
        startAction: sheet.action
    }

    Timer {
        interval: 600
        running: sheet.out !== ""
        onTriggered: sheet.grabToImage(result => {
            result.saveToFile(sheet.out);
            console.log("POWER_DONE " + sheet.out);
            Qt.quit();
        })
    }
}
