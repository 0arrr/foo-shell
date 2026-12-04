// La ventana de las tarjetas de notificación: el contenido es NotificationPopupsContent.qml.
//
// Una por monitor; por defecto solo se ve en el monitor enfocado (`notifications.monitors: all`, en
// todos). Es una franja transparente de 428 px de ancho y TODO el alto de la pantalla, pegada al lado
// de `notifications.position` (o centrada con `top-center`), y no cambia de tamaño ni se esconde
// cuando llegan o se van tarjetas: solo las tarjetas reciben clics (la máscara), el resto deja pasar
// todo. No toma el teclado.
//
// Por qué tamaño fijo (ADR 0017): antes la ventana medía lo que la pila de tarjetas y se mostraba y
// escondía con ellas. Cada tarjeta nueva obligaba al compositor a redimensionar la superficie y la
// UI dibujaba antes de que llegara el tamaño nuevo: las tarjetas se veían cortadas (o no se veían)
// hasta el cambio siguiente.
import QtQuick
import Quickshell
import Quickshell.Wayland
import "../"

PanelWindow {
    id: win

    required property var foo       // FooClient: monitor enfocado y configuración
    required property var notify    // NotifyClient
    required property var palette_

    readonly property var settings: foo.config.notifications || ({})
    readonly property bool onThisScreen: settings.monitors === "all" ? true
        : foo.focusedOutputName === ""
        ? screen === Quickshell.screens[0] : foo.focusedOutputName === screen.name
    readonly property string position: settings.position || "top-right"
    readonly property bool centered: position === "top-center"
    readonly property bool atRight: position.indexOf("right") !== -1
    // La barra en el borde que diga `bar.position` (ninguno si `bar.enabled` está apagado): la del
    // diseño mide su alto más 4 (44 px por defecto); la de antes, su alto.
    readonly property var bar: foo.config.bar || ({})
    readonly property string barEdge: bar.enabled === false ? "" : (bar.position || "top")
    readonly property real barSize: (bar.style === "modular" || bar.style === "solid")
        ? Math.max(28, Math.min(56, bar.height || 40)) + 4 : (bar.height || 40)

    // «ahora», «hace 1 min»: se recalcula cada medio minuto mientras hay tarjetas.
    property double now: Date.now()
    Timer {
        interval: 30000
        running: win.notify.popups.length > 0
        repeat: true
        onTriggered: win.now = Date.now()
    }
    Connections {
        target: win.notify
        function onSnapshotChanged() { win.now = Date.now(); }
    }

    visible: notify.available && onThisScreen
    anchors { top: true; bottom: true; right: !centered && atRight; left: !centered && !atRight }
    implicitWidth: 428
    color: "transparent"
    exclusionMode: ExclusionMode.Ignore
    WlrLayershell.namespace: "foo-notifications"
    WlrLayershell.layer: WlrLayer.Overlay
    WlrLayershell.keyboardFocus: WlrKeyboardFocus.None
    // Solo las tarjetas reciben clics; el resto de la franja es transparente a ellos.
    mask: Region { item: content.stack }
    // En vidrio (`theme.style`), niri desenfoca lo que queda detrás de cada tarjeta.
    Variants {
        id: cardBlur
        model: Style.glass ? content.cards : []
        Region {
            required property var modelData
            // Recién cuando la tarjeta terminó de entrar (la región no sigue la animación).
            item: modelData.appear >= 1 ? modelData.blurPanel : null
            radius: Style.r(24)
        }
    }
    BackgroundEffect.blurRegion: Region { regions: cardBlur.instances }

    NotificationPopupsContent {
        id: content
        anchors.fill: parent
        notify: win.notify
        palette_: win.palette_
        settings: win.settings
        now: win.now
        topGap: win.barEdge === "top" ? win.barSize + 12 : 16
        bottomGap: win.barEdge === "bottom" ? win.barSize + 12 : 16

        // El puntero sobre las tarjetas: con un menú de la barra abierto, Qt le pasa al menú los
        // clics de esta ventana con las coordenadas mal (OpenMenu.pointerAway).
        HoverHandler { onHoveredChanged: OpenMenu.pointerIn(win, hovered) }
    }

    // Con un menú de la barra abierto, el primer clic en una tarjeta solo cierra el menú. niri no lo
    // cierra porque las notificaciones son del mismo programa que el menú (ADR 0044).
    MouseArea {
        anchors.fill: parent
        z: 10
        enabled: OpenMenu.current !== null
        acceptedButtons: Qt.AllButtons
        onPressed: OpenMenu.dismissCurrent()
    }
    Component.onDestruction: OpenMenu.pointerIn(win, false)
}
