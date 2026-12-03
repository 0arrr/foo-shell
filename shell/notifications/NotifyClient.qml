// Cliente de food para las notificaciones (el servidor de notificaciones vive en food).
//
// Es aparte de FooClient a propósito: tiene su propia conexión y no depende del resto. Pide
// `{"request":"notifications"}` al conectar y cada vez que food avisa con `notifications_changed`
// (el aviso no trae el contenido, igual que `system_changed`). Todo lo que hace el usuario
// (descartar, apretar un botón, «no molestar») pasa por el CLI `foo notify ...`.
// Por la misma conexión de eventos llegan los pedidos de la UI que manda `foo` (por `food`): abrir el
// centro de notificaciones (`foo notify center`) y mostrar el OSD (`foo osd show`).
// Protocolo: docs/food-protocol.md. Decisiones: docs/notifications.md y docs/adr/0017.
import QtQuick
import Quickshell
import Quickshell.Io

Item {
    id: root

    property bool connected: false
    // El estado de food: `available` (false si otro programa es el servidor), `reason`, `dnd` e
    // `items` (las más nuevas primero). `state` ya es una propiedad de Item.
    property var snapshot: ({ available: true, reason: "", dnd: false, items: [] })

    readonly property var items: snapshot.items || []
    // Las que se están mostrando como tarjeta.
    readonly property var popups: items.filter(i => i.popup)
    readonly property bool dnd: snapshot.dnd === true
    // Sin food no hay nada que mostrar, y si otro programa ocupa el nombre de D-Bus tampoco.
    readonly property bool available: connected && snapshot.available !== false
    readonly property int count: items.length

    // `foo notify center open|close|toggle`: la barra abre o cierra su centro de notificaciones.
    signal centerRequested(string action)
    // `foo osd show <kind> [value]`: el OSD muestra ese cartel (OsdState). `value` es -1 si no vino;
    // `on` es "on", "off" o "" (Bloq Mayús).
    signal osdRequested(string kind, int value, string on)

    // El ícono de una notificación: una ruta (`/…` o `file://…`) se abre como archivo y un nombre se
    // busca en el tema de íconos. "" si el tema no lo tiene (la tarjeta muestra la inicial).
    function iconPath(name) {
        if (!name) return "";
        if (name.indexOf("file://") === 0) return name;
        if (name.indexOf("/") === 0) return "file://" + name;
        return Quickshell.iconPath(name, true) || "";
    }

    readonly property string fooBin: Quickshell.env("FOO_BIN") || "foo"
    readonly property string socketPath:
        (Quickshell.env("XDG_RUNTIME_DIR") || "/tmp") + "/foo/food.sock"

    // Acciones del usuario. Se hacen una tras otra: descartar varias seguidas no pierde ninguna.
    property var queue: []

    function run(args) {
        queue = queue.concat([args]);
        next();
    }
    function next() {
        if (worker.running || queue.length === 0) return;
        worker.command = [fooBin, "notify"].concat(queue[0]);
        queue = queue.slice(1);
        worker.running = true;
    }

    function dismiss(id) { run(["dismiss", String(id)]); }
    function clear() { run(["clear"]); }
    function invoke(id, key) { run(["action", String(id), key]); }
    function toggleDnd() { run(["dnd", "toggle"]); }
    // El mouse encima de una tarjeta: no vence. Pasarlo de largo y volver seguido manda muchos
    // pedidos; el último de cada tarjeta es el que vale.
    function hold(id, on) {
        const key = (on ? "hold " : "release ") + id;
        queue = queue.filter(a => !(a[0] === "hold" || a[0] === "release") || a[1] !== String(id)).concat([[on ? "hold" : "release", String(id)]]);
        next();
    }

    function refresh() {
        if (!query.connected) return;
        query.write('{"request":"notifications"}\n');
        query.flush();
    }

    Process {
        id: worker
        onExited: root.next()
    }

    // Conexión de pedidos: un pedido, una respuesta de una línea.
    Socket {
        id: query
        path: root.socketPath
        parser: SplitParser {
            onRead: line => {
                try {
                    const reply = JSON.parse(line);
                    if (reply.ok && reply.ok.items !== undefined) root.snapshot = reply.ok;
                } catch (e) {
                    console.warn("foo: respuesta inválida de food:", e);
                }
            }
        }
        onConnectedChanged: if (connected) root.refresh()
    }

    // Conexión de eventos: después de `subscribe` solo llegan eventos.
    Socket {
        id: events
        path: root.socketPath
        parser: SplitParser {
            onRead: line => {
                if (line.indexOf('"notifications_changed"') !== -1) root.refresh();
                else if (line.indexOf('"event":"notification_center"') !== -1
                         || line.indexOf('"event":"osd"') !== -1) {
                    try {
                        const e = JSON.parse(line);
                        if (e.event === "notification_center") root.centerRequested(e.action || "toggle");
                        else root.osdRequested(e.kind || "", e.value === null || e.value === undefined ? -1 : e.value,
                                               e.on === true ? "on" : e.on === false ? "off" : "");
                    } catch (err) {
                        console.warn("foo: evento inválido de food:", err);
                    }
                }
            }
        }
        onConnectedChanged: {
            root.connected = connected;
            if (connected) {
                write('{"request":"subscribe"}\n');
                flush();
            } else {
                // Sin food no se sabe qué hay: no se muestra nada viejo.
                root.snapshot = { available: true, reason: "", dnd: false, items: [] };
            }
        }
    }

    // Si food no está o se cae, se reintenta cada 2 segundos.
    Timer {
        interval: 2000
        running: true
        repeat: true
        triggeredOnStart: true
        onTriggered: {
            if (!events.connected) events.connected = true;
            if (!query.connected) query.connected = true;
        }
    }
}
