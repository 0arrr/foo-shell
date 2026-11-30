// Cliente de food para el uso de CPU y memoria.
//
// Pregunta `{"request":"stats"}` cada 2 segundos (cada segundo mientras el panel está abierto) y
// solo si `stats.enabled`: apagado, no se mide nada. food mide la CPU entre un pedido y el siguiente,
// así que no hay evento ni sondeo en segundo plano del lado de food. docs/system.md.
import QtQuick
import Quickshell
import Quickshell.Io

Item {
    id: root

    required property var foo          // FooClient: configuración
    // El panel de recursos está abierto: se mide más seguido.
    property bool fast: false

    readonly property var settings: foo.config.stats || ({ enabled: true, warn: 90 })
    readonly property bool enabled: settings.enabled !== false
    readonly property int warn: settings.warn || 90

    property var snapshot: ({ available: false, cpu: { percent: 0, cores: [], load: [0, 0, 0] }, memory: {} })
    readonly property bool available: enabled && snapshot.available === true
    readonly property var cpu: snapshot.cpu
    readonly property var memory: snapshot.memory
    // La temperatura del procesador (o null) y los procesos que más usan (solo con el panel abierto).
    readonly property var temperature: snapshot.temperature === undefined ? null : snapshot.temperature
    readonly property var temperatures: snapshot.temperatures || []
    readonly property var gpuTemperature: snapshot.gpu_temperature === undefined ? null : snapshot.gpu_temperature

    // Lo que se midió en los últimos minutos (para dibujar la evolución): una lista de números por
    // magnitud, la más vieja primero. Solo vive en la UI: al reiniciar la shell empieza de cero.
    readonly property int historySize: 90
    property var cpuHistory: []
    property var memoryHistory: []
    property var temperatureHistory: []
    function pushed(list, value) {
        const next = list.concat([value]);
        return next.length > historySize ? next.slice(next.length - historySize) : next;
    }
    readonly property var processes: snapshot.processes || ({ cpu: [], memory: [] })

    readonly property string socketPath:
        (Quickshell.env("XDG_RUNTIME_DIR") || "/tmp") + "/foo/food.sock"

    function ask() {
        if (!enabled || !query.connected) return;
        // Con el panel abierto se piden también los procesos que más usan (recorrer /proc cuesta).
        query.write(fast ? '{"request":"stats","processes":true}\n' : '{"request":"stats"}\n');
        query.flush();
    }

    Socket {
        id: query
        path: root.socketPath
        parser: SplitParser {
            onRead: line => {
                try {
                    const reply = JSON.parse(line);
                    if (reply.ok && reply.ok.cpu !== undefined) {
                        root.snapshot = reply.ok;
                        if (reply.ok.available) {
                            root.cpuHistory = root.pushed(root.cpuHistory, reply.ok.cpu.percent || 0);
                            root.memoryHistory = root.pushed(root.memoryHistory, (reply.ok.memory || {}).percent || 0);
                            if (reply.ok.temperature !== undefined && reply.ok.temperature !== null)
                                root.temperatureHistory = root.pushed(root.temperatureHistory, reply.ok.temperature);
                        }
                    }
                } catch (e) {
                    console.warn("foo: respuesta inválida de food:", e);
                }
            }
        }
        onConnectedChanged: {
            if (connected) root.ask();
            else root.snapshot = { available: false, cpu: { percent: 0, cores: [], load: [0, 0, 0] }, memory: {} };
        }
    }

    // Pide cada 2 s (1 s con el panel abierto). Si food no está, reintenta conectar.
    Timer {
        interval: root.fast ? 1000 : 2000
        running: root.enabled
        repeat: true
        triggeredOnStart: true
        onTriggered: {
            if (!query.connected) query.connected = true;
            else root.ask();
        }
    }
}
