// Corre `foo` para la ventana de ajustes: `json(args, cb)` agrega `--json` y le pasa a `cb(datos, error)`
// lo que imprimió; `run(args, cb)` solo avisa si salió bien, `cb(ok, texto)`. Cada pedido es un proceso
// propio, así una lista que tarda no frena a un interruptor.
import QtQuick
import Quickshell
import Quickshell.Io

QtObject {
    id: root
    readonly property string fooBin: Quickshell.env("FOO_BIN") || "foo"

    property Component job: Component {
        Process {
            id: proc
            property var done: null
            property bool parse: false
            stdout: StdioCollector { id: out }
            stderr: StdioCollector { id: err }
            onExited: code => {
                if (done) {
                    if (parse) {
                        let value = null, error = code === 0 ? "" : (err.text.trim().split("\n")[0] || "error");
                        if (code === 0) {
                            try { value = JSON.parse(out.text); } catch (e) { error = String(e); }
                        }
                        done(value, error);
                    } else {
                        done(code === 0, code === 0 ? out.text : err.text.trim().split("\n")[0]);
                    }
                }
                proc.destroy();
            }
        }
    }

    function start(args, cb, parse) {
        const p = job.createObject(root, { command: [fooBin].concat(args).concat(parse ? ["--json"] : []), done: cb, parse: parse });
        p.running = true;
    }
    function json(args, cb) { start(args, cb, true); }
    function run(args, cb) { start(args, cb || (() => {}), false); }
}
