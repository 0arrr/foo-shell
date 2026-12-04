// La ventana de la barra del diseño: en el borde de `bar.position` (arriba por defecto), reserva la franja (44 px con el alto por
// defecto) y deja pasar los clics salvo donde hay algo (o en todo, con un panel abierto, para plegarlo
// con un clic afuera). Mide 560 hacia el centro de la pantalla, lo que necesitan los paneles. El
// contenido es TopBarContent.qml (docs/adr/0009-identical-to-design.md, docs/adr/0037-bar-toggle-and-edges.md).
import QtQuick
import Quickshell
import Quickshell.Wayland
import "../tray"
import "../"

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

    mask: rise.done ? clickable : nothing
    property Region clickable: Region {
        item: content.panel !== "" ? content : null
        Region { item: content.stripItem.visible ? content.stripItem : null }
        Region { item: content.leftItem }
        Region { item: content.rightItem }
        Region { item: content.notchItem }
    }
    // En vidrio (`theme.style`), niri desenfoca lo que queda detrás de las cápsulas, el notch y la franja.
    Variants {
        id: capsuleBlur
        model: Style.glass ? content.capsules : []
        Region {
            required property var modelData
            item: modelData
            radius: modelData.radius
        }
    }
    BackgroundEffect.blurRegion: Region {
        // Recién cuando terminó de subir (BarRise): mientras sube, el desenfoque quedaría en su lugar final.
        regions: Style.glass && rise.done ? capsuleBlur.instances.concat([stripBlur, notchBlur, notchEdgeBlur, panelBlur]) : []
    }
    Region { id: stripBlur; item: content.stripItem.visible ? content.stripItem : null }
    Region { id: notchBlur; item: content.notchBodyItem.color.a > 0 ? content.notchBodyItem : null; radius: content.notchBodyItem.radiusOut }
    Region { id: notchEdgeBlur; item: content.notchBodyItem.color.a > 0 ? content.notchEdgeItem : null }
    Region { id: panelBlur; item: content.panelCardItem.visible && content.panelCardItem.color.a > 0 ? content.panelCardItem : null; radius: content.panelCardItem.radius }

    // Mientras sube al arrancar: nada recibe clics (ver BarRise.done).
    property Region nothing: Region {}

    // Al arrancar la sesión sube desde su borde (`animations.bar`).
    BarRise {
        id: rise
        foo: win.foo
        target: content
        edge: win.edge
        distance: content.stripH + 12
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
