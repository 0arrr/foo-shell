// La ventana de la barra del diseño: arriba de todo (o abajo, con `bar.position` «bottom»), reserva la franja (44 px con el alto por defecto) y deja pasar los clics salvo donde
// hay algo (o en todo, con un panel abierto, para plegarlo con un clic afuera). El contenido es
// TopBarContent.qml (docs/adr/0009-identical-to-design.md).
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

    readonly property bool atBottom: (foo.config.bar.position || "top") === "bottom"
    anchors { top: !atBottom; bottom: atBottom; left: true; right: true }
    implicitHeight: 560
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
        screenName: win.screen ? win.screen.name : ""
        trayComponent: Component {
            TrayItems {
                palette_: ({ surface: win.theme.colors.surfaceContainerHighest, accent: win.theme.colors.primary, base: win.theme.colors.base })
                edge: win.atBottom ? "bottom" : "top"
                itemSize: 28; glyphSize: 16; itemRadius: 14; gap: 2
            }
        }
    }
}
