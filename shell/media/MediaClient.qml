// Cliente de food para los reproductores de música y video (MPRIS).
//
// Es aparte de FooClient a propósito: tiene su propia conexión y no depende del resto. Pide
// `{"request":"media"}` al conectar y cada vez que food avisa con `media_changed` (el aviso no trae el
// contenido). Las órdenes (pausar, siguiente, saltar...) salen por el CLI `foo media ...`, que anda
// aunque la UI no esté. Protocolo: docs/protocolo-food.md. Decisiones: docs/adr/0024-control-de-music.md.
import QtQuick
import Quickshell
import Quickshell.Io

Item {
    id: root

    property bool connected: false
    // El estado de food: available, players, active y read_at_ms (cuándo se leyó la posición).
    property var snapshot: ({ available: false, players: [], active: null, read_at_ms: 0 })

    readonly property var players: snapshot.players || []
    // Hay algo que mostrar: food responde y hay al menos un reproductor.
    readonly property bool available: connected && snapshot.available === true && players.length > 0

    // El reproductor elegido a mano (vacío: el activo, el que suena).
    property string selectedId: ""
    readonly property var current: {
        const list = players;
        if (list.length === 0) return null;
        const wanted = selectedId !== "" ? selectedId : snapshot.active;
        return list.find(p => p.id === wanted) || list.find(p => p.id === snapshot.active) || list[0];
    }

    // La posición avanza sola mientras suena: food no avisa de cada segundo, así que se la corre acá
    // a partir de la que leyó y de cuándo la leyó. Solo hace falta mientras alguien la mira.
    property bool tracking: false
    property double now: Date.now()
    Timer {
        interval: 500
        running: root.tracking
        repeat: true
        onTriggered: root.now = Date.now()
    }
    onTrackingChanged: if (tracking) now = Date.now()

    // La posición de `p` ahora, en segundos.
    function positionOf(p) {
        if (!p) return 0;
        let us = p.position_us;
        if (p.state === "playing") us += (now - snapshot.read_at_ms) * 1000 * p.rate;
        if (p.length_us) us = Math.min(us, p.length_us);
        return Math.max(0, us / 1000000);
    }

    readonly property string fooBin: Quickshell.env("FOO_BIN") || "foo"
    readonly property string socketPath:
        (Quickshell.env("XDG_RUNTIME_DIR") || "/tmp") + "/foo/food.sock"

    // Órdenes. Se hacen una tras otra: tocar «siguiente» varias veces seguidas no pierde ninguna.
    property var queue: []

    // Con `key`, un pedido nuevo reemplaza a los que esperan con la misma clave: arrastrar el
    // volumen manda muchos valores y solo importa el último.
    function run(args, key) {
        const k = key || "";
        queue = queue.filter(item => k === "" || item.key !== k).concat([{ args: args, key: k }]);
        next();
    }
    function next() {
        if (worker.running || queue.length === 0) return;
        worker.command = [fooBin, "media"].concat(queue[0].args);
        queue = queue.slice(1);
        worker.running = true;
    }

    function playPause() { if (current) run(["play-pause", "--player", current.id]); }
    function skipNext() { if (current) run(["next", "--player", current.id]); }
    function skipPrevious() { if (current) run(["previous", "--player", current.id]); }
    function toggleShuffle() { if (current) run(["shuffle", "toggle", "--player", current.id]); }
    function cycleRepeat() { if (current) run(["repeat", "cycle", "--player", current.id]); }
    function setVolume(percent) { if (current) run(["volume", String(Math.round(percent)), "--player", current.id], "volume"); }
    function raise() { if (current) run(["raise", "--player", current.id]); }
    function seekTo(seconds) { if (current) run(["position", String(Math.round(seconds * 10) / 10), "--player", current.id]); }

    function refresh() {
        if (!query.connected) return;
        query.write('{"request":"media"}\n');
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
                    if (reply.ok && reply.ok.players !== undefined) root.snapshot = reply.ok;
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
                if (line.indexOf('"media_changed"') !== -1) root.refresh();
            }
        }
        onConnectedChanged: {
            root.connected = connected;
            if (connected) {
                write('{"request":"subscribe"}\n');
                flush();
            } else {
                // Sin food no se sabe qué suena: no se muestra nada viejo.
                root.snapshot = { available: false, players: [], active: null, read_at_ms: 0 };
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
