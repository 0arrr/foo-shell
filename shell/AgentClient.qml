// Cliente de food para el estado de los agentes de código (lo que muestran los foodies: en la barra,
// en el panel de agentes y parados sobre el dock).
//
// Es aparte de FooClient a propósito: tiene su propia conexión y no depende del resto. Pide
// `{"request":"agent"}` al conectar y cada vez que food avisa con `agent_changed` (el aviso no
// trae el contenido, igual que `system_changed`). Protocolo: docs/food-protocol.md.
import QtQuick
import Quickshell
import Quickshell.Io
import "foodies/FoodieModel.js" as FoodieModel

Item {
    id: root

    property bool connected: false
    // El `Status` de food: state, agent, task y sessions (docs/agents.md).
    property var status: ({ state: "idle", agent: null, task: null, sessions: [] })
    // El estado global (`state` ya es una propiedad de Item, por eso este nombre).
    readonly property string agentState: status.state || "idle"
    // Los agentes como los dibujan los foodies: uno por sesión, con su especie, estado y padre.
    readonly property var agents: FoodieModel.fromStatus(status)

    readonly property string socketPath:
        (Quickshell.env("XDG_RUNTIME_DIR") || "/tmp") + "/foo/food.sock"

    function refresh() {
        if (!query.connected) return;
        query.write('{"request":"agent"}\n');
        query.flush();
    }

    // Conexión de pedidos: un pedido, una respuesta de una línea.
    Socket {
        id: query
        path: root.socketPath
        parser: SplitParser {
            onRead: line => {
                try {
                    const reply = JSON.parse(line);
                    if (reply.ok && reply.ok.state !== undefined) root.status = reply.ok;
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
                if (line.indexOf('"agent_changed"') !== -1) root.refresh();
            }
        }
        onConnectedChanged: {
            root.connected = connected;
            if (connected) {
                write('{"request":"subscribe"}\n');
                flush();
            } else {
                // Sin food no se sabe qué hacen los agentes.
                root.status = { state: "idle", agent: null, task: null, sessions: [] };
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
