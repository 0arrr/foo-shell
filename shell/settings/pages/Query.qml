// Pide algo a `foo … --json` cuando aparece la página (y con `refresh()`), y lo deja en `value`.
// `every` > 0 lo vuelve a pedir cada tantos milisegundos mientras la página está abierta.
import QtQuick

Item {
    id: root
    required property var s
    property var args: []
    property var value: null
    property string error: ""
    property bool loading: false
    property int every: 0
    property bool active: true
    signal loaded()

    function refresh() {
        if (!active || args.length === 0) return;
        loading = true;
        s.runner.json(args, (value, err) => {
            loading = false;
            error = err || "";
            if (!err) { root.value = value; loaded(); }
        });
    }
    Component.onCompleted: refresh()
    onArgsChanged: refresh()
    Timer { interval: root.every; running: root.every > 0 && root.active; repeat: true; onTriggered: root.refresh() }
}
