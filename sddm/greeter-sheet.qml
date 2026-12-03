// Hoja de pruebas del inicio de sesión (sddm/foo/Main.qml) sin SDDM: imita `sddm`, `userModel`,
// `sessionModel` y `config` con los datos de ejemplo del artboard «m3-greeter» (solo acá, para
// comparar) y guarda una captura del estado pedido. Nunca inicia sesión ni apaga nada: `sddm` es de
// mentira. `tools/greeter-sheet.sh <carpeta>` la corre con qml6 offscreen.
//
//   --GREETER_OUT=<png>  --GREETER_STATE=chosen|typing|error|ok|busy|users|sessions|confirm
//   --GREETER_BG=<imagen, GIF o video> (opcional)  --GREETER_BG_KIND=image|animated|video  --GREETER_BG_FIT=fill|fit|stretch|center
//   --GREETER_ANIMATIONS=false (luces quietas)  --GREETER_FOODIE=true (opcional)
import QtQuick

Item {
    id: sheet
    width: 1440
    height: 860

    function arg(name) {
        const args = Qt.application.arguments;
        for (let i = 0; i < args.length; i++)
            if (args[i].indexOf("--" + name + "=") === 0) return args[i].slice(name.length + 3);
        return "";
    }
    readonly property string out: arg("GREETER_OUT")
    readonly property string shotState: arg("GREETER_STATE") || "chosen"

    // i18n: no (todo lo de abajo son datos de ejemplo del artboard)
    QtObject {
        id: sddm
        property string hostName: "archlinux"
        property bool canSuspend: true
        property bool canReboot: true
        property bool canPowerOff: true
        property string lastLogin: ""
        signal loginFailed()
        signal loginSucceeded()
        function login(user, password, session) { lastLogin = user + "/" + session; }
        function suspend() { console.log("GREETER_ACTION suspend"); }
        function reboot() { console.log("GREETER_ACTION reboot"); }
        function powerOff() { console.log("GREETER_ACTION poweroff"); }
    }
    ListModel {
        id: userModel
        property int lastIndex: 0
        ListElement { name: "lucia"; realName: "Lucía Fernández" }
        ListElement { name: "martin"; realName: "Martín Gómez" }
        ListElement { name: "invitado"; realName: "Invitado" }
    }
    ListModel {
        id: sessionModel
        property int lastIndex: 0
        ListElement { name: "Hyprland"; type: 2 }
        ListElement { name: "Sway"; type: 2 }
        ListElement { name: "niri"; type: 2 }
        ListElement { name: "Plasma (Wayland)"; type: 2 }
    }
    QtObject {
        id: config
        property string background: sheet.arg("GREETER_BG")
        property string background_kind: sheet.arg("GREETER_BG_KIND") || "image"
        property string background_fit: sheet.arg("GREETER_BG_FIT") || "fill"
        property string animations: sheet.arg("GREETER_ANIMATIONS") || "true"
        property string foodie: sheet.arg("GREETER_FOODIE") || "false"
    }

    Loader {
        id: loader
        anchors.fill: parent
        source: "foo/Main.qml"
        onLoaded: {
            item.width = Qt.binding(() => sheet.width);
            item.height = Qt.binding(() => sheet.height);
            item.clockRunning = false;
            item.clockDate = new Date(2026, 10, 30, 9, 41);
            setup.start();
        }
    }

    Timer {
        id: setup
        interval: 200
        onTriggered: {
            const g = loader.item;
            const s = sheet.shotState;
            if (s === "typing") g.passwordText = "demo";
            else if (s === "error") { g.passwordText = "abc"; g.submit(); sddm.loginFailed(); }
            else if (s === "busy") { g.passwordText = "demo"; g.submit(); }
            else if (s === "ok") { g.passwordText = "demo"; g.submit(); sddm.loginSucceeded(); }
            else if (s === "users") g.usersOpen = true;
            else if (s === "sessions") g.sessionsOpen = true;
            else if (s === "confirm") g.power("poweroff");
            // El sacudón del error dura 320 ms: la captura va después, como la del artboard.
            shot.start();
        }
    }
    Timer {
        id: shot
        interval: 700
        onTriggered: loader.grabToImage(r => {
            r.saveToFile(sheet.out);
            console.log("GREETER_DONE " + sheet.out + " " + sddm.lastLogin);
            Qt.quit();
        })
    }
}
