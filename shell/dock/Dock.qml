// El dock del artboard «Dock, capturas y bloqueo»: abajo y al centro de cada monitor, a 20 px del
// borde, encima de las ventanas (capa `top`). Lee `dock.*` de la configuración:
//
// - `dock.enabled`: si se muestra.
// - `dock.autohide`: se esconde hacia abajo cuando el mouse no está encima y vuelve al llevar el mouse
//   al borde de abajo (una franja de 4 px).
// - `dock.exclusive`: reserva su lugar (las ventanas no lo tapan). Con `autohide` no reserva nada.
// - `dock.size`: el lado de los íconos (32 a 72; 48 en el diseño).
// - `dock.pinned` y `dock.running` los resuelve food (`foo dock`, ver DockClient.qml).
//
// El dibujo es DockContent.qml; acá solo están la ventana, la máscara de entrada y el ocultarse.
import QtQuick
import Quickshell
import Quickshell.Wayland
import "../"

PanelWindow {
    id: win

    required property var foo
    required property var palette_
    required property var dock      // DockClient

    readonly property var cfg: foo.config.dock || ({})
    readonly property bool autohide: cfg.autohide === true
    readonly property bool exclusive: cfg.exclusive === true && !autohide
    // A 20 px del borde (el diseño) y lugar arriba para que el ícono crezca y para el nombre.
    readonly property int gap: 20
    // (y para el menú del clic derecho: 14 + dos opciones de 48 + 16).
    readonly property int headroom: 140

    visible: cfg.enabled !== false && dock.items.length > 0
    anchors { bottom: true; left: true; right: true }
    implicitHeight: content.implicitHeight + gap + headroom
    color: "transparent"
    exclusionMode: exclusive ? ExclusionMode.Normal : ExclusionMode.Ignore
    exclusiveZone: exclusive ? content.implicitHeight + gap : 0
    WlrLayershell.namespace: "foo-dock"
    WlrLayershell.layer: WlrLayer.Top
    WlrLayershell.keyboardFocus: WlrKeyboardFocus.None

    // En vidrio (`theme.style`), niri desenfoca lo que queda detrás del panel.
    BackgroundEffect.blurRegion: Region {
        item: Style.glass ? content.blurPanel : null
        radius: Style.r(24)
    }


    // Se ve si no se esconde solo, o si el mouse está encima (o en el borde).
    property bool hovering: false
    readonly property bool shown: !autohide || hovering
    onAutohideChanged: hovering = false
    Timer { id: leave; interval: 400; onTriggered: win.hovering = false }

    // Solo la barra recibe el mouse; escondida, la franja del borde.
    mask: Region {
        item: win.shown ? content.bar : edge
        Region { item: content.menuIndex >= 0 ? content.menu : null }
    }

    Item {
        id: edge
        anchors.bottom: parent.bottom
        anchors.left: parent.left
        anchors.right: parent.right
        height: 4
        HoverHandler {
            enabled: win.autohide && !win.shown
            onHoveredChanged: if (hovered) { leave.stop(); win.hovering = true; }
        }
    }

    DockContent {
        id: content
        anchors.horizontalCenter: parent.horizontalCenter
        anchors.bottom: parent.bottom
        anchors.bottomMargin: win.gap - win.hide
        palette_: win.palette_
        items: win.dock.items
        size: Math.max(32, Math.min(72, win.cfg.size || 48))
        iconSource: name => win.dock.iconSource(name)
        onActivated: item => win.dock.activate(item)
        onPinToggled: item => win.foo.act(["dock", item.pinned ? "unpin" : "pin", item.id])
        onLaunchNew: item => win.foo.act(["launch", item.id])

        HoverHandler {
            onHoveredChanged: {
                OpenMenu.pointerIn(win, hovered);
                if (hovered) { leave.stop(); win.hovering = true; }
                else if (win.autohide) leave.restart();
            }
        }
    }

    // Con un menú de la barra abierto, el primer clic en el dock solo cierra el menú. niri no lo
    // cierra porque el dock es del mismo programa que el menú (ADR 0044). Si Qt le pasa el clic al
    // menú (ver OpenMenu.pointerAway), lo cierra el menú.
    MouseArea {
        anchors.fill: parent
        z: 10
        enabled: OpenMenu.current !== null
        acceptedButtons: Qt.AllButtons
        onPressed: OpenMenu.dismissCurrent()
    }
    Component.onDestruction: OpenMenu.pointerIn(win, false)

    // Cuánto bajó (escondido: todo el alto, el margen y la sombra), con la curva del diseño.
    property real hide: shown ? 0 : content.implicitHeight + gap + 40
    Behavior on hide {
        NumberAnimation {
            duration: Motion.on("dock") ? Motion.slow : 0
            easing.type: Easing.BezierSpline
            easing.bezierCurve: Motion.emphasized
        }
    }
}
