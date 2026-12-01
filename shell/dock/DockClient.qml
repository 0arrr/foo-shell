// Los íconos del dock: se le piden a food (`{"request":"dock"}`, lo mismo que `foo dock --json`) cada
// vez que cambian las ventanas o la configuración. Uno solo para todos los monitores (shell.qml).
import QtQuick
import Quickshell
import Quickshell.Io

Item {
    id: root

    required property var foo
    // [{ id, name, icon, pinned, launchable, windows, focused }]
    property var items: []
    readonly property bool enabled: !foo.config.dock || foo.config.dock.enabled !== false

    function refresh() {
        if (!enabled) return;
        sock.connected = false;
        sock.connected = true;
    }

    // Juntar ráfagas de eventos (abrir una ventana manda varios).
    Timer { id: soon; interval: 60; onTriggered: root.refresh() }
    Connections {
        target: root.foo
        function onSnapshotChanged() { soon.restart(); }
        function onConfigChanged() { soon.restart(); }
        function onConnectedChanged() { soon.restart(); }
    }
    Component.onCompleted: soon.restart()

    Socket {
        id: sock
        path: root.foo.socketPath
        parser: SplitParser {
            onRead: line => {
                try {
                    const reply = JSON.parse(line);
                    if (Array.isArray(reply.ok)) root.items = reply.ok;
                } catch (e) {
                    console.warn("foo: respuesta inválida de food:", e);
                }
                sock.connected = false;
            }
        }
        onConnectedChanged: if (connected) {
            write('{"request":"dock"}\n');
            flush();
        }
    }

    // De nombre de ícono (o ruta) a una URL de imagen; "" si el tema no lo tiene.
    function iconSource(name) {
        if (!name) return "";
        if (name.indexOf("/") === 0) return "file://" + name;
        return Quickshell.iconPath(name, true) || "";
    }

    // Un clic: si está abierta, se enfoca su ventana (si ya estaba enfocada y tiene varias, la
    // siguiente); si no, se abre.
    function activate(item) {
        const windows = item.windows || [];
        if (windows.length === 0) {
            if (item.launchable) foo.act(["launch", item.id]);
            return;
        }
        let next = windows[0];
        if (item.focused && windows.length > 1) {
            const focusedId = foo.focusedWindow ? foo.focusedWindow.id : -1;
            const at = windows.indexOf(focusedId);
            next = windows[(at + 1) % windows.length];
        }
        foo.act(["focus", "window", String(next)]);
    }
}
