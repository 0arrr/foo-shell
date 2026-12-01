// Qué pasa cuando no se usa la computadora (`idle.*`, en minutos; 0 es nunca), con el protocolo de
// inactividad de Wayland (`ext-idle-notify-v1`, IdleMonitor de Quickshell). Las cuatro filas de
// «Inactividad» del artboard «Dock, capturas y bloqueo» (y de Ajustes › Bloqueo):
//
// - `idle.dim`: atenuar la pantalla, como aviso (una capa negra al 50 % encima de todo, que no recibe
//   el mouse; al moverlo se va).
// - `idle.lock`: bloquear (Lock.qml).
// - `idle.off`: apagar los monitores (`foo display off`; al volver, `foo display on`).
// - `idle.suspend`: suspender (`foo power suspend`), salvo si suena algo y `idle.media_inhibit`
//   (los reproductores MPRIS en «playing»).
//
// Los programas que piden no apagar la pantalla (un video en el navegador, mpv) se respetan siempre
// (`respectInhibitors`): no se atenúa, ni se bloquea, ni se apaga, ni se suspende.
import QtQuick
import Quickshell
import Quickshell.Wayland
import "../"

Scope {
    id: root

    required property var foo
    required property var lock      // Lock.qml
    required property var media     // MediaClient

    readonly property var cfg: foo.config.idle || ({})
    function minutes(key, fallback) {
        const v = cfg[key];
        return typeof v === "number" ? v : fallback;
    }
    readonly property bool playing: (media.players || []).some(p => p.state === "playing")

    property bool dimmed: false

    IdleMonitor {
        enabled: root.minutes("dim", 4) > 0
        timeout: root.minutes("dim", 4) * 60
        respectInhibitors: true
        onIsIdleChanged: root.dimmed = isIdle
    }
    IdleMonitor {
        enabled: root.minutes("lock", 5) > 0
        timeout: root.minutes("lock", 5) * 60
        respectInhibitors: true
        onIsIdleChanged: if (isIdle) root.lock.lock()
    }
    IdleMonitor {
        enabled: root.minutes("off", 10) > 0
        timeout: root.minutes("off", 10) * 60
        respectInhibitors: true
        onIsIdleChanged: root.foo.act(["display", isIdle ? "off" : "on"])
    }
    IdleMonitor {
        id: suspendMonitor
        enabled: root.minutes("suspend", 30) > 0
        timeout: root.minutes("suspend", 30) * 60
        respectInhibitors: true
        onIsIdleChanged: if (isIdle) root.trySuspend()
    }
    function trySuspend() {
        if (root.cfg.media_inhibit !== false && root.playing) return;
        root.foo.act(["power", "suspend"]);
    }
    // Si sonaba algo cuando llegó la hora y después dejó de sonar, se suspende entonces.
    onPlayingChanged: if (!playing && suspendMonitor.isIdle) trySuspend()

    // La capa que atenúa, en cada monitor.
    Variants {
        model: Quickshell.screens
        PanelWindow {
            required property var modelData
            screen: modelData
            anchors { top: true; bottom: true; left: true; right: true }
            exclusionMode: ExclusionMode.Ignore
            color: "transparent"
            WlrLayershell.namespace: "foo-idle-dim"
            WlrLayershell.layer: WlrLayer.Overlay
            WlrLayershell.keyboardFocus: WlrKeyboardFocus.None
            mask: Region {}
            visible: shade.opacity > 0.001
            Rectangle {
                id: shade
                anchors.fill: parent
                color: "#000000"   // i18n: no (color)
                opacity: root.dimmed && !root.lock.locked ? 0.5 : 0
                Behavior on opacity { NumberAnimation { duration: Motion.enabled ? Motion.ms(600) : 0 } }
            }
        }
    }
}
