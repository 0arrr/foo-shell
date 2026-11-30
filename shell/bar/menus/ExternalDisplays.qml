// Brillo de los monitores externos (DDC/CI): una barra por monitor, debajo de la del brillo propio.
//
// Detectar los monitores es lento (`ddcutil` tarda segundos), así que se hace una vez cuando se abre
// el panel y no se sondea. Si no hay `ddcutil` ni monitores que lo admitan, no aparece nada. Todo
// pasa por `foo brightness displays` y `foo brightness set N --display ID`.
import QtQuick
import Quickshell
import Quickshell.Io
import "../../"

Column {
    id: root

    required property var palette_
    // El panel está abierto.
    property bool active: false

    readonly property string fuBin: Quickshell.env("FOO_BIN") || "foo"
    property var displays: []
    // Lo que se fue pidiendo, por monitor: la barra no vuelve para atrás mientras `ddcutil` responde.
    property var levels: ({})
    property var pending: ({})

    width: parent ? parent.width : 0
    spacing: 4
    visible: displays.length > 0

    onActiveChanged: if (active) detect()

    function detect() {
        if (!detector.running) detector.running = true;
    }

    function request(id, value) {
        levels = Object.assign({}, levels, { [id]: value });
        pending = Object.assign({}, pending, { [id]: value });
        next();
    }
    function next() {
        if (setter.running) return;
        const ids = Object.keys(pending);
        if (ids.length === 0) return;
        const id = ids[0];
        const value = pending[id];
        const rest = Object.assign({}, pending);
        delete rest[id];
        pending = rest;
        setter.command = [fuBin, "brightness", "set", String(value), "--display", id];
        setter.running = true;
    }

    Process {
        id: detector
        command: [root.fuBin, "brightness", "displays", "--json"]
        stdout: StdioCollector {
            onStreamFinished: {
                try {
                    root.displays = JSON.parse(text).displays || [];
                } catch (e) {
                    root.displays = [];
                }
            }
        }
    }
    Process {
        id: setter
        onExited: root.next()
    }

    Repeater {
        model: root.displays
        delegate: Column {
            id: entry
            required property var modelData
            width: root.width
            spacing: 0

            Text {
                width: parent.width
                leftPadding: 34
                text: entry.modelData.name
                elide: Text.ElideRight
                color: root.palette_.dim
                font { family: Fonts.family; pixelSize: 11 }
            }
            LevelSlider {
                palette_: root.palette_
                glyph: String.fromCodePoint(0xF0379)
                minValue: 1
                value: root.levels[entry.modelData.id] !== undefined ? root.levels[entry.modelData.id] : entry.modelData.percent
                onMoved: v => root.request(entry.modelData.id, v)
            }
        }
    }
}
