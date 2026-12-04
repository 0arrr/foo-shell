// La barra de capturas del artboard «Dock, capturas y bloqueo»: arriba y al centro del monitor enfocado.
// Se abre y se cierra con `foo screenshot` (food se lo reenvía a la UI; Super+Shift+S). El dibujo es
// ScreenshotContent.qml; acá están la ventana y lo que pasa al apretar el disparador:
//
// 1. La barra se cierra (si no, saldría en la captura).
// 2. Con «3 s» o «5 s», el aviso del diseño («En 3 s se captura la pantalla · …») se ve durante la
//    espera y se va un instante antes de capturar. Con «Ya», se captura enseguida.
// 3. Captura `foo screenshot region|window|screen [--copy-only]` (el núcleo: niri o grim/slurp).
// 4. Con «Ya», al terminar se muestra el aviso del diseño 2,2 s. Si falla, el error.
//
// Diferencia con el diseño (docs/adr/0018-dock-screenshots-lock.md): el aviso de «Ya» sale después de
// capturar y no antes, porque si no quedaría dentro de la captura.
import QtQuick
import Quickshell
import Quickshell.Io
import Quickshell.Wayland
import "../"

Scope {
    id: win

    required property var foo
    required property var palette_

    // Lo elegido se recuerda mientras corre la shell.
    property string mode: "region"
    property int delay: 0
    property string output: "both"
    property string toast: ""
    property string folder: "~"
    readonly property bool open: foo.screenshotOpen

    onOpenChanged: if (open) folderProc.running = true

    // Una ventana por monitor; se ve en el enfocado (o en el primero si todavía no se sabe cuál es).
    Variants {
        model: Quickshell.screens
        PanelWindow {
            id: panel
            required property var modelData
            screen: modelData
            readonly property bool here: win.foo.focusedOutputName === "" || win.foo.focusedOutputName === modelData.name
            readonly property bool barShown: win.open && here
            visible: barShown || (win.toast !== "" && here)
            anchors { top: true; left: true; right: true }
            implicitHeight: content.implicitHeight
            color: "transparent"
            exclusionMode: ExclusionMode.Ignore
            WlrLayershell.namespace: "foo-screenshot"
            WlrLayershell.layer: WlrLayer.Overlay
            WlrLayershell.keyboardFocus: barShown ? WlrKeyboardFocus.Exclusive : WlrKeyboardFocus.None
            // Abierta, recibe el mouse solo la barra; con el aviso solo, nada.
            mask: Region { item: panel.barShown ? content.bar : null }
            // En vidrio (`theme.style`), niri desenfoca lo que queda detrás de la barra.
            BackgroundEffect.blurRegion: Region {
                item: Style.glass && panel.barShown ? content.blurPanel : null
                radius: Style.r(28)
            }
            onBarShownChanged: if (barShown) content.forceActiveFocus()

            ScreenshotContent {
                id: content
                anchors.fill: parent
                focus: true
                palette_: win.palette_
                barVisible: panel.barShown
                toast: win.toast
                mode: win.mode
                delay: win.delay
                output: win.output
                onModeChanged: win.mode = mode
                onDelayChanged: win.delay = delay
                onOutputChanged: win.output = output
                onClose: win.foo.screenshotOpen = false
                onShoot: win.shoot()
            }
        }
    }

    function message() {
        const args = { target: mode, delay: delay, folder: folder };
        if (delay > 0)
            return output === "copy" ? Tr.t("screenshot-toast-delay-copy", args) : Tr.t("screenshot-toast-delay-save", args);
        return output === "copy" ? Tr.t("screenshot-toast-pick-copy", args) : Tr.t("screenshot-toast-pick-save", args);
    }

    function shoot() {
        foo.screenshotOpen = false;
        toastTimer.stop();
        if (delay > 0) {
            toast = message();
            toastTimer.interval = Math.max(200, delay * 1000 - 300);
            toastTimer.start();
            captureTimer.interval = delay * 1000;
        } else {
            toast = "";
            // Lo que tarda la barra en irse de la pantalla.
            captureTimer.interval = 250;
        }
        captureTimer.start();
    }

    Timer { id: toastTimer; interval: 2200; onTriggered: win.toast = "" }
    Timer {
        id: captureTimer
        onTriggered: {
            shot.command = [win.foo.fooBin, "screenshot", win.mode, "--json"]
                .concat(win.output === "copy" ? ["--copy-only"] : []);
            shot.withDelay = win.delay > 0;
            shot.running = true;
        }
    }

    Process {
        id: shot
        property bool withDelay: false
        property int code: 0
        stdout: StdioCollector { id: shotOut }
        stderr: StdioCollector { id: shotErr }
        onExited: exitCode => { code = exitCode; shotDone.restart(); }
    }

    // Se espera un instante a que termine de llegar la salida antes de leerla.
    Timer {
        id: shotDone
        interval: 150
        onTriggered: {
            if (shot.code === 0) {
                // Cancelar (Esc en la región) sale bien y no avisa nada.
                let done = null;
                try { done = JSON.parse(shotOut.text); } catch (e) {}
                if (shot.withDelay || (done && done.cancelled)) return;
                win.toast = win.message();
            } else {
                win.toast = win.foo.jsonError(shotErr.text).message;
                if (win.toast === "") return;
            }
            toastTimer.interval = 2200;
            toastTimer.restart();
        }
    }

    // Dónde se guardan, para el aviso (`foo screenshot folder`).
    Process {
        id: folderProc
        command: [win.foo.fooBin, "screenshot", "folder", "--json"]
        stdout: StdioCollector {
            onStreamFinished: {
                try { win.folder = JSON.parse(text).display || win.folder; } catch (e) {}
            }
        }
    }
}
