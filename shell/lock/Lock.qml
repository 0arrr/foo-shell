// La pantalla de bloqueo de foo: el protocolo de bloqueo de sesión de Wayland (`ext-session-lock-v1`,
// WlSessionLock de Quickshell) con el dibujo del artboard en cada monitor (LockContent.qml) y la
// contraseña comprobada por PAM (`/etc/pam.d/foo-lock` si está instalado; si no, `login`).
//
// Se bloquea con `foo lock` (food reenvía `{"event":"lock"}`), con `foo power lock` / `loginctl
// lock-session` (food escucha a logind), antes de suspender (`lock.before_sleep`, food) y por
// inactividad (Idle.qml, `idle.lock`). Cuando el compositor confirma el bloqueo se le avisa a food
// (`lock_state`), que así sabe que ya puede dejar suspender.
//
// Si la shell se cae con la pantalla bloqueada, el compositor la deja bloqueada (así es el protocolo):
// se vuelve a levantar la shell y se desbloquea, o se cambia a una consola.
import QtQuick
import Quickshell
import Quickshell.Io
import Quickshell.Wayland
import Quickshell.Services.Pam
import "../"

Scope {
    id: root

    required property var foo
    required property var palette_

    readonly property bool locked: sessionLock.locked
    readonly property var cfg: foo.config.lock || ({})

    // Lo que comparten los monitores: la contraseña escrita, el error y si PAM está comprobando.
    property string password: ""
    property bool error: false
    property bool busy: false
    property date now: new Date()
    // Sube cada vez que hay que sacudir el campo.
    property int shakes: 0

    function lock() {
        if (sessionLock.locked) return;
        password = "";
        error = false;
        busy = false;
        now = new Date();
        sessionLock.locked = true;
    }

    function tryUnlock(text) {
        if (busy) return;
        if (text === "") {
            error = true;
            shakes++;
            return;
        }
        password = text;
        busy = true;
        if (!pam.start()) {
            busy = false;
            error = true;
            shakes++;
        }
    }

    Connections {
        target: root.foo
        function onLockRequested() { root.lock(); }
    }

    Timer {
        interval: 1000
        repeat: true
        running: sessionLock.locked
        onTriggered: root.now = new Date()
    }

    // Avisarle a food si el bloqueo está puesto (lo confirma el compositor: `secure`).
    Socket {
        id: stateSock
        property string pending: ""
        path: root.foo.socketPath
        onConnectedChanged: if (connected && pending !== "") {
            write(pending + "\n");
            flush();
            pending = "";
            connected = false;
        }
    }
    function report(isLocked) {
        stateSock.pending = JSON.stringify({ request: "lock_state", locked: isLocked });
        stateSock.connected = false;
        stateSock.connected = true;
    }

    // `/etc/pam.d/foo-lock` (lo instala el paquete); si no está, el servicio `login`.
    property string pamConfig: "login"
    FileView {
        path: "/etc/pam.d/foo-lock"
        printErrors: false
        onLoaded: root.pamConfig = "foo-lock"
    }

    PamContext {
        id: pam
        config: root.pamConfig
        onPamMessage: {
            if (responseRequired) respond(root.password);
        }
        onCompleted: result => {
            root.busy = false;
            root.password = "";
            if (result === PamResult.Success) {
                root.error = false;
                sessionLock.locked = false;
            } else {
                root.error = true;
                root.shakes++;
            }
        }
        onError: {
            root.busy = false;
            root.password = "";
            root.error = true;
            root.shakes++;
        }
    }

    WlSessionLock {
        id: sessionLock
        locked: false
        onSecureChanged: root.report(secure)
        onLockedChanged: if (!locked) root.report(false)

        WlSessionLockSurface {
            id: surface
            color: "transparent"

            readonly property string wallpaperPath: {
                const w = root.foo.config.wallpaper || {};
                if (!w.enabled) return "";
                const path = (w.monitors && w.monitors[surface.screen ? surface.screen.name : ""]) || w.image || "";
                // Un video de fondo no: se usa el color.
                return /\.(png|jpe?g|webp|bmp|gif|avif|jxl)$/i.test(path) ? "file://" + path : "";
            }

            LockContent {
                id: content
                anchors.fill: parent
                palette_: root.palette_
                now: root.now
                userName: Quickshell.env("USER") || ""
                wallpaper: surface.wallpaperPath
                blur: root.cfg.blur !== false
                themed: root.cfg.theme !== false
                error: root.error
                busy: root.busy
                onSubmit: text => { root.tryUnlock(text); content.password = ""; }
                onEdited: root.error = false
                Component.onCompleted: focusField()

                // Solo para las pruebas en un niri anidado (`FOO_TEST_SHOTS=<carpeta>`): niri no deja
                // capturar la pantalla bloqueada, así que la shell guarda lo que dibuja cada 3 s.
                Timer {
                    readonly property string dir: Quickshell.env("FOO_TEST_SHOTS") || ""
                    property int shots: 0
                    interval: 3000
                    repeat: true
                    running: dir !== "" && root.locked && shots < 40
                    onTriggered: {
                        const n = ++shots;
                        content.grabToImage(r => r.saveToFile(dir + "/lock-" + String(n).padStart(2, "0") + ".png"));
                    }
                }

                Connections {
                    target: root
                    function onShakesChanged() { content.shake(); }
                }
            }
        }
    }
}
