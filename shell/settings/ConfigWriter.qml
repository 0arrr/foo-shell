// Escribe la configuración con `foo`: una cola de pedidos, de a uno, porque cada ajuste es un
// proceso. Un pedido nuevo con la misma `key` reemplaza al que espera (arrastrar un control manda
// muchos valores y solo importa el último). La UI nunca toca el archivo: todo pasa por
// `foo config set`, `foo theme ...`, `foo wallpaper ...` y `foo bar ...` (docs/settings.md).
import QtQuick
import Quickshell
import Quickshell.Io

Item {
    id: root

    required property var foo       // FooClient: la configuración que informa food

    readonly property string fooBin: Quickshell.env("FOO_BIN") || "foo"
    // Lo último que se pidió y todavía no llegó de vuelta desde food: los controles lo muestran para
    // no saltar. Se limpia cuando food informa la configuración (si el pedido falló, vuelve el valor
    // real).
    property var pending: ({})
    // El último error de `foo` (vacío si todo bien).
    property string error: ""
    property var queue: []

    // El valor de una clave con puntos (`bar.height`), o `fallback`.
    function read(key, fallback) {
        if (pending[key] !== undefined) return pending[key];
        let node = foo.config;
        for (const part of key.split(".")) {
            if (node === undefined || node === null) return fallback;
            node = node[part];
        }
        return node === undefined ? fallback : node;
    }

    // Cambia una clave: `foo config set <clave> <JSON>`.
    function set(key, value) {
        pending = Object.assign({}, pending, { [key]: value });
        run(["config", "set", key, JSON.stringify(value)], "set:" + key);
    }

    // Cualquier otro comando de `foo`.
    function run(args, key) {
        const k = key || "";
        queue = queue.filter(item => k === "" || item.key !== k).concat([{ args: args, key: k }]);
        next();
    }

    function next() {
        if (worker.running || queue.length === 0) return;
        worker.command = [fooBin].concat(queue[0].args);
        queue = queue.slice(1);
        worker.running = true;
    }

    Connections {
        target: root.foo
        function onConfigChanged() { root.pending = ({}); }
    }

    Process {
        id: worker
        stderr: StdioCollector { id: errors }
        onExited: code => {
            root.error = code === 0 ? "" : errors.text.trim().split("\n")[0];
            if (code !== 0) root.pending = ({});
            root.next();
        }
    }
}
