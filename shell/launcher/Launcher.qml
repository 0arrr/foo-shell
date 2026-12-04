// El lanzador: la ventana (capa Overlay de wlr-layer-shell, en el monitor enfocado) con el contenido de
// los artboards «Launcher» y «LauncherInstall» (LauncherContent.qml). Se abre y se cierra con
// `foo launcher toggle [pestaña]` (que `food` reenvía a la UI), con el botón de la barra o con la
// tecla que el compositor tenga asignada a ese comando.
//
// Esta ventana solo pone lo que necesita Quickshell: la capa, el foco del teclado, el fondo atenuado
// (un clic afuera cierra), la animación de entrada, los íconos de las aplicaciones (con
// `launcher.extras`) y si hay cliphist. La búsqueda, el ranking y qué hace cada resultado son de
// foo-apps (docs/launcher.md); la instalación, de PackageJob.qml.
import QtQuick
import Quickshell
import Quickshell.Io
import Quickshell.Wayland
import "../"

PanelWindow {
    id: win

    required property var foo
    required property var palette_
    // La instalación en curso (una para toda la shell, ver shell.qml).
    property var job: null

    // Se muestra en el monitor enfocado (o en el primero si todavía no se sabe cuál es).
    readonly property bool onThisScreen: foo.focusedOutputName === "" || foo.focusedOutputName === screen.name
    readonly property bool shown: foo.launcherOpen && onThisScreen
    readonly property var cfg: foo.config && foo.config.launcher ? foo.config.launcher : ({})

    // Cuánto se ve (0 a 1): entra y sale animado. La ventana sigue visible mientras sale.
    property real reveal: shown ? 1 : 0
    Behavior on reveal {
        NumberAnimation { duration: Motion.launcherMs; easing.type: win.shown ? Motion.easeIn : Motion.easeOut; easing.bezierCurve: Motion.curve }
    }

    visible: shown || reveal > 0.001
    anchors { top: true; bottom: true; left: true; right: true }
    color: "transparent"
    exclusionMode: ExclusionMode.Ignore
    WlrLayershell.namespace: "foo-launcher"
    WlrLayershell.layer: WlrLayer.Overlay
    WlrLayershell.keyboardFocus: shown ? WlrKeyboardFocus.Exclusive : WlrKeyboardFocus.None

    // En vidrio (`theme.style`), niri desenfoca lo que queda detrás del panel.
    BackgroundEffect.blurRegion: Region {
        // Recién cuando terminó de entrar: la región toma la posición del panel al ponerse y no sigue
        // la animación de entrada.
        item: Style.glass && win.reveal >= 1 ? content.blurPanel : null
        radius: Style.r(28)
    }

    // El ícono de una aplicación, una ventana o un archivo (solo se usa con `launcher.extras`).
    function iconFor(item) {
        const fallback = item.kind === "folder" ? "folder"
            : (item.kind === "file" ? "text-x-generic"
            : (item.kind === "command" ? "utilities-terminal" : "application-x-executable"));
        const name = item.icon;
        if (name && name.startsWith("/")) return "file://" + name;
        // Con `true` da "" si el tema no lo tiene: sin ícono queda la inicial, no el cuadro de «falta».
        return (name ? Quickshell.iconPath(name, true) : "") || Quickshell.iconPath(fallback, true) || "";
    }

    // Al abrir: la pestaña de `launcher.tab` la primera vez (después, la última que se usó o la que
    // pidió `foo launcher open <pestaña>`), el campo vacío y lo más usado.
    onShownChanged: {
        if (!shown) return;
        if (foo.launcherTab === "") foo.launcherTab = cfg.tab || "apps";
        content.reset();
        if (cfg.clipboard !== false && !clipCheck.running) clipCheck.running = true;
    }

    // ¿Hay historial del portapapeles? `foo clipboard list` sale bien solo si cliphist está.
    property bool clipboardAvailable: false
    Process {
        id: clipCheck
        command: [win.foo.fooBin, "clipboard", "list", "--limit", "1", "--json"]
        onExited: code => win.clipboardAvailable = code === 0
    }

    // Mientras food arma el índice de archivos (pestaña Archivos, con `launcher.extras`) se vuelve a
    // buscar cada tanto, así los resultados aparecen solos cuando termina. El aviso ya viene traducido,
    // así que no se compara su texto: se reintenta mientras haya un aviso y ningún resultado, solo en
    // Archivos (Paquetes consulta la red y el resto no tiene que esperar a nada).
    Timer {
        interval: 1000
        repeat: true
        running: win.shown && win.foo.launcherNote !== "" && win.foo.launcherItems.length === 0
            && content.tab === "files"
        onTriggered: win.foo.searchLauncher(content.query)
    }

    // Fondo atenuado: un clic afuera de la tarjeta cierra el lanzador.
    Rectangle {
        anchors.fill: parent
        color: "black"
        opacity: 0.35 * win.reveal
        MouseArea {
            anchors.fill: parent
            enabled: win.shown
            onClicked: win.foo.closeLauncher()
        }
    }

    LauncherContent {
        id: content
        foo: win.foo
        colors: win.palette_
        job: win.job
        clipboardAvailable: win.clipboardAvailable
        iconFor: win.iconFor
        anchors.horizontalCenter: parent.horizontalCenter
        // Arriba, como en el artboard; si la tarjeta crece (una instalación), sube para entrar.
        y: Math.max(16, Math.min(Math.round(win.height * 0.22), win.height - implicitHeight - 16))
        width: 640
        height: implicitHeight
        opacity: win.reveal
        transform: [
            Translate { y: (1 - win.reveal) * -Motion.slide * 1.5 },
            Scale {
                origin.x: 320
                origin.y: 0
                xScale: Motion.from + (1 - Motion.from) * win.reveal
                yScale: Motion.from + (1 - Motion.from) * win.reveal
            }
        ]
    }
}
