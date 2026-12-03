// La instalación (o la quitada) de un paquete que se pidió desde el lanzador (artboard
// «LauncherInstall»): la lanza con `foo package install|remove`, pregunta cómo va con
// `foo package status --json` mientras corre, y conecta el pedido de contraseña de polkit con el
// lanzador para que se responda adentro de la tarjeta y no en la ventana suelta (polkit/AuthDialog.qml).
//
// Una sola para toda la shell (shell.qml): si el lanzador se cierra y se vuelve a abrir, o se abre en
// otro monitor, sigue mostrando la misma. La contraseña va de LauncherJob.qml a `flow.submit` sin
// pasar por acá más que como argumento: no se guarda.
import QtQuick
import Quickshell
import Quickshell.Io

Scope {
    id: root

    required property var foo        // FooClient: act(), fooBin
    property var polkit: null        // AuthDialog: flow y pending

    // Hay algo para mostrar en el lanzador.
    property bool active: false
    property string name: ""
    property string verb: "install"
    // running, done o failed (como `foo package status`; `cancelled` vuelve a no mostrar nada).
    property string state: "running"
    property int progress: 0
    property var lines: []
    property string log: ""
    // Se canceló antes de que polkit preguntara: cuando pregunte, se le contesta que no.
    property bool cancelRequested: false
    property bool seenRunning: false
    property real startedAt: 0

    readonly property bool running: (active || cancelRequested) && state === "running"
    readonly property var flow: polkit ? polkit.flow : null
    // polkit pide la contraseña y es (casi seguro) para esto: hay una instalación esperándola.
    readonly property bool authPending: active && state === "running" && polkit !== null && polkit.pending
        && flow !== null && flow.isResponseRequired
    readonly property bool authFailed: authPending && flow.failed
    readonly property bool authEcho: authPending && flow.responseVisible
    readonly property string authUser: flow && flow.selectedIdentity && flow.selectedIdentity.displayName
        ? flow.selectedIdentity.displayName : (Quickshell.env("USER") || "")
    // Que la ventana suelta de polkit no aparezca: la contraseña se pide en el lanzador.
    readonly property bool handlesAuth: (active && state === "running" && foo.launcherOpen) || cancelRequested

    function start(item, kind) {
        if (running) return;
        const args = kind === "remove" ? item.secondary : item.action;
        if (!args || args.length === 0) return;
        name = item.package ? item.package.name : item.title;
        verb = kind;
        state = "running";
        progress = 0;
        lines = [];
        log = "";
        cancelRequested = false;
        seenRunning = false;
        startedAt = Date.now();
        active = true;
        foo.act(args);
        poll.restart();
    }
    function submit(password) {
        if (flow && flow.isResponseRequired) flow.submit(password);
    }
    function cancel() {
        if (authPending) flow.cancelAuthenticationRequest();
        else if (state === "running") cancelRequested = true;
        active = false;
    }
    function dismiss() { active = false; }

    onAuthPendingChanged: if (authPending && cancelRequested) flow.cancelAuthenticationRequest()
    // polkit también puede preguntar cuando la instalación ya no se muestra (se canceló antes).
    Connections {
        target: root.polkit
        ignoreUnknownSignals: true
        function onPendingChanged() {
            if (root.cancelRequested && root.polkit.pending && root.flow && root.flow.isResponseRequired)
                root.flow.cancelAuthenticationRequest();
        }
    }

    Timer {
        id: poll
        interval: 400
        repeat: true
        running: root.running
        triggeredOnStart: true
        onTriggered: if (!status.running) status.running = true
    }
    Process {
        id: status
        command: [root.foo.fooBin, "package", "status"].concat(root.verb === "remove" ? ["--remove"] : [])
            .concat([root.name, "--json"])
        stdout: StdioCollector {
            onStreamFinished: {
                let reply = null;
                try { reply = JSON.parse(text); } catch (e) { return; }
                if (!reply) return;
                // Hasta que el trabajo nuevo arranca puede quedar el resultado de una vez anterior.
                if (reply.state === "running") root.seenRunning = true;
                else if (!root.seenRunning && Date.now() - root.startedAt < 5000) return;
                root.progress = reply.progress || 0;
                root.lines = reply.lines || [];
                root.log = reply.log || "";
                if (reply.state === "cancelled" || reply.state === "none") {
                    root.state = "cancelled";
                    root.active = false;
                    root.cancelRequested = false;
                } else {
                    root.state = reply.state;
                    if (reply.state !== "running") root.cancelRequested = false;
                }
            }
        }
    }
}
