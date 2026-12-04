// La ventana del OSD: el contenido es OsdContent.qml (artboard «NotifyOSD», ADR 0017). Centrada a
// 84 px del borde de abajo (o de arriba, con `osd.position: top`) en el monitor enfocado.
//
// Una ventana por monitor, transparente a los clics (no se puede tocar) y sin teclado. Tiene tamaño
// fijo y queda abierta mientras el OSD está encendido: mostrar el cartel solo lo dibuja, no crea ni
// redimensiona la superficie (si no, el primer cuadro llegaba tarde o cortado, igual que pasaba con
// las notificaciones).
import QtQuick
import Quickshell
import Quickshell.Wayland
import "../"

PanelWindow {
    id: win

    required property var foo
    required property var osd        // OsdState
    required property var palette_

    // Se muestra en el monitor enfocado (o en el primero si todavía no se sabe cuál es).
    readonly property bool onThisScreen: foo.focusedOutputName === ""
        ? screen === Quickshell.screens[0] : foo.focusedOutputName === screen.name
    readonly property bool atTop: osd.settings.position === "top"

    visible: onThisScreen && osd.settings.enabled !== false
    anchors { top: atTop; bottom: !atTop }
    // 84 del borde, como en el diseño (con la barra de 44 arriba, también arriba queda debajo).
    // 40 de aire arriba y abajo de la cápsula para la sombra (8 + 24 de desenfoque) y la entrada.
    margins { top: 84 - 40; bottom: 84 - 40 }
    implicitWidth: 640
    implicitHeight: 40 + 56 + 40
    color: "transparent"
    exclusionMode: ExclusionMode.Ignore
    WlrLayershell.namespace: "foo-osd"
    WlrLayershell.layer: WlrLayer.Overlay
    WlrLayershell.keyboardFocus: WlrKeyboardFocus.None

    // En vidrio (`theme.style`), niri desenfoca lo que queda detrás del panel.
    BackgroundEffect.blurRegion: Region {
        item: Style.glass && osdContent.blurReady ? osdContent.blurPanel : null
        radius: Style.r(28)
    }

    // Una región vacía: ningún clic llega acá, todos pasan a lo que esté debajo.
    mask: Region {}

    OsdContent {
        id: osdContent
        anchors.fill: parent
        osd: win.osd
        palette_: win.palette_
    }
}
