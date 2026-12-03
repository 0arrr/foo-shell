// Cliente de food para los eventos del calendario (los propios y los de los .ics).
//
// El calendario pide el rango que está mostrando (`load`) y este cliente lo vuelve a pedir solo
// cuando food avisa `calendar_changed` (alguien agregó o quitó un evento con `foo calendar`). Agregar
// y quitar salen por el CLI (`foo calendar add|remove`), que anda aunque la UI no esté.
// docs/calendar.md, decisiones: docs/adr/0034-calendario-con-eventos.md.
import QtQuick
import Quickshell
import Quickshell.Io

Item {
    id: root

    property bool connected: false
    // El rango que se pidió y los eventos que llegaron (`AAAA-MM-DD`).
    property string from: ""
    property string to: ""
    property var events: []

    readonly property string fooBin: Quickshell.env("FOO_BIN") || "foo"
    readonly property string socketPath:
        (Quickshell.env("XDG_RUNTIME_DIR") || "/tmp") + "/foo/food.sock"

    // Los eventos de un día.
    function on(date) { return events.filter(e => e.date === date); }
    function count(date) { return on(date).length; }

    function load(fromDate, toDate) {
        from = fromDate;
        to = toDate;
        refresh();
    }
    function refresh() {
        if (!query.connected || from === "") return;
        query.write(JSON.stringify({ request: "calendar_events", from: from, to: to }) + "\n");
        query.flush();
    }

    // Agregar y quitar: `foo calendar add|remove`, de a uno.
    property var queue: []
    function run(args) {
        queue = queue.concat([args]);
        next();
    }
    function next() {
        if (worker.running || queue.length === 0) return;
        worker.command = [fooBin, "calendar"].concat(queue[0]);
        queue = queue.slice(1);
        worker.running = true;
    }
    // El texto del campo: «[HH:MM[-HH:MM]] título [@ lugar]».
    function parse(text) {
        const match = text.trim().match(/^(\d{1,2}:\d{2})(?:-(\d{1,2}:\d{2}))?\s+(.+)$/);
        const rest = match ? match[3] : text.trim();
        const at = rest.indexOf(" @ ");
        return {
            time: match ? match[1] : "",
            end: match && match[2] ? match[2] : "",
            title: at >= 0 ? rest.slice(0, at).trim() : rest,
            place: at >= 0 ? rest.slice(at + 3).trim() : ""
        };
    }
    function add(date, text) {
        const e = parse(text);
        const args = ["add", e.title, "--date", date];
        if (e.time !== "") args.push("--time", e.time);
        if (e.end !== "") args.push("--end", e.end);
        if (e.place !== "") args.push("--place", e.place);
        run(args);
    }
    // Cambia un evento propio con el mismo formato (lo que no se escribe se borra).
    function edit(id, text) {
        const e = parse(text);
        const args = ["edit", String(id), "--title", e.title, "--end", e.end, "--place", e.place];
        if (e.time !== "") args.push("--time", e.time);
        else args.push("--allday");
        run(args);
    }
    // El campo de un evento, para editarlo: lo inverso de `parse`.
    function textOf(event) {
        const when = event.time ? event.time + (event.end ? "-" + event.end : "") + " " : "";
        return when + event.title + (event.place ? " @ " + event.place : "");
    }
    function remove(id) { run(["remove", String(id)]); }

    Process {
        id: worker
        onExited: root.next()
    }

    Socket {
        id: query
        path: root.socketPath
        parser: SplitParser {
            onRead: line => {
                try {
                    const reply = JSON.parse(line);
                    if (reply.ok && reply.ok.events !== undefined && reply.ok.from === root.from) root.events = reply.ok.events;
                } catch (e) {
                    console.warn("foo: respuesta inválida de food:", e);
                }
            }
        }
        onConnectedChanged: if (connected) root.refresh()
    }

    // Conexión de eventos: solo interesa `calendar_changed`.
    Socket {
        id: bus
        path: root.socketPath
        parser: SplitParser {
            onRead: line => { if (line.indexOf('"calendar_changed"') !== -1) root.refresh(); }
        }
        onConnectedChanged: {
            root.connected = connected;
            if (connected) {
                write('{"request":"subscribe"}\n');
                flush();
            }
        }
    }

    // Si food no está o se cae, reintenta cada 2 segundos.
    Timer {
        interval: 2000
        running: true
        repeat: true
        triggeredOnStart: true
        onTriggered: {
            if (!bus.connected) bus.connected = true;
            if (!query.connected) query.connected = true;
        }
    }
}
