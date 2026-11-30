// Los foodies parados en una esquina de la pantalla, sobre el dock (`foodies.dock`, ver
// docs/config.md): uno por agente que corre, con sus crías, el globo al cambiar de estado y la
// etiqueta al pasar el mouse (FoodieStage). Una sola ventana, en el primer monitor.
//
// La ventana no reserva lugar ni roba el foco, y solo recibe el puntero sobre los foodies: el resto
// (los globos, el aire alrededor) deja pasar los clics a lo que esté debajo. Sin agentes no existe.
import QtQuick
import Quickshell
import Quickshell.Wayland
import "../"

PanelWindow {
    id: win

    required property var foo
    required property var palette_
    // Un AgentClient (sin él no hay agentes y la ventana no se muestra).
    property var agent: null

    readonly property var settings: foo.config.foodies
        || ({ enabled: true, dock: true, corner: "bottom-right", size: 96, bar: true })
    readonly property string corner: settings.corner || "bottom-right"
    readonly property bool onTop: corner.startsWith("top")
    readonly property bool onLeft: corner.endsWith("left")
    readonly property real size: settings.size || 96
    readonly property var agents: agent ? agent.agents : []
    // Separación con el borde de la pantalla y, a los costados, lugar para que la etiqueta de un
    // foodie de la punta no se corte.
    readonly property int gap: 12
    readonly property int side: 40
    // La barra tapa el borde donde está: los foodies se paran encima, como sobre el dock.
    readonly property string barEdge: (foo.config.bar && foo.config.bar.position) || "bottom"
    readonly property int barSpace: foo.config.bar ? foo.config.bar.height : 0
    function barOn(edge) { return barEdge === edge ? barSpace : 0; }

    visible: settings.enabled !== false && settings.dock !== false && agents.length > 0
    color: "transparent"
    exclusionMode: ExclusionMode.Ignore
    WlrLayershell.namespace: "foo-foodies"
    WlrLayershell.layer: WlrLayer.Top
    WlrLayershell.keyboardFocus: WlrKeyboardFocus.None

    anchors {
        top: win.onTop
        bottom: !win.onTop
        left: win.onLeft
        right: !win.onLeft
    }
    margins {
        top: win.gap + win.barOn("top")
        bottom: win.gap + win.barOn("bottom")
        left: win.barOn("left")
        right: win.barOn("right")
    }
    // Tamaño fijo (lugar para `slots` foodies grandes), que sale de la config y no de los agentes:
    // probado en un niri anidado, una ventana de capa que cambia de tamaño después de aparecer queda
    // dibujada con el tamaño del principio (80 px de ancho). Lo que sobra es transparente y deja pasar
    // los clics (la máscara de abajo).
    readonly property int slots: 6
    readonly property real stageWidth: Math.round(size * 1.45) * slots
    implicitWidth: stageWidth + 2 * side
    implicitHeight: Math.round(size * 2.2)
    // Solo la franja de los cuerpos recibe el puntero (para la etiqueta y el clic que la deja fija).
    mask: Region { item: bodies }

    FoodieStage {
        id: stage
        // Contra la esquina: el Row ocupa lo que necesita y el resto queda vacío del otro lado.
        x: win.onLeft ? win.side : win.width - win.side - implicitWidth
        height: win.implicitHeight
        agents: win.agents
        size: win.size
        running: Motion.enabled
        // El agente principal (Robotín, el primero) queda contra la esquina.
        layoutDirection: win.onLeft ? Qt.LeftToRight : Qt.RightToLeft
        colors: ({
            surface: win.palette_.surface, text: win.palette_.text, dim: win.palette_.dim,
            bubble: win.palette_.accent, bubbleText: win.palette_.base
        })
    }

    // Dónde están los cuerpos dentro del escenario: arriba de la etiqueta (34 px + 2 de separación),
    // con el alto de un foodie grande (las crías entran de sobra).
    Item {
        id: bodies
        x: stage.x
        width: stage.implicitWidth
        height: Math.round(win.size * 1.22)
        y: stage.height - 36 - height
    }
}
