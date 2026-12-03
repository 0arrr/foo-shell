// La ventana de la barra del diseño: en el borde de `bar.position` (arriba por defecto), reserva la franja (44 px con el alto por
// defecto) y deja pasar los clics salvo donde hay algo (o en todo, con un panel abierto, para plegarlo
// con un clic afuera). Mide 560 hacia el centro de la pantalla, lo que necesitan los paneles. El
// contenido es TopBarContent.qml (docs/adr/0009-identical-to-design.md, docs/adr/0037-bar-toggle-and-edges.md).
import QtQuick
import Quickshell
import Quickshell.Wayland
import "../tray"

PanelWindow {
    id: win

    required property var foo
    required property var theme
    property var media: null
    property var stats: null
    property var agent: null
    property var notify: null

    readonly property string edge: {
        const p = foo.config && foo.config.bar ? foo.config.bar.position : "";
        return p === "bottom" || p === "left" || p === "right" ? p : "top";
    }
    readonly property bool vertical: edge === "left" || edge === "right"
    anchors {
        top: edge !== "bottom"
        bottom: edge !== "top"
        left: edge !== "right"
        right: edge !== "left"
    }
    implicitHeight: vertical ? 0 : 560
    implicitWidth: vertical ? 560 : 0
    exclusiveZone: content.stripH
    color: "transparent"
    WlrLayershell.namespace: "foo-bar"
    WlrLayershell.layer: WlrLayer.Top
    WlrLayershell.keyboardFocus: content.panel !== "" ? WlrKeyboardFocus.OnDemand : WlrKeyboardFocus.None

    mask: Region {
        item: content.panel !== "" ? content : null
        Region { item: content.stripItem.visible ? content.stripItem : null }
        Region { item: content.leftItem }
        Region { item: content.rightItem }
        Region { item: content.notchItem }
    }

    TopBarContent {
        id: content
        anchors.fill: parent
        foo: win.foo
        theme: win.theme
        media: win.media
        stats: win.stats
        agent: win.agent
        notify: win.notify
        edge: win.edge
        screenName: win.screen ? win.screen.name : ""
        trayComponent: Component {
            TrayItems {
                palette_: ({ surface: win.theme.colors.surfaceContainerHighest, accent: win.theme.colors.primary, base: win.theme.colors.base })
                edge: win.edge
                vertical: win.vertical
                itemSize: 28; glyphSize: 16; itemRadius: 14; gap: 2
            }
        }
    }
}
