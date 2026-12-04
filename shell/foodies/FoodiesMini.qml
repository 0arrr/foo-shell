// Los mini-foodies de la barra (artboard «Mascotas de IA — m3-pets», ADR 0020): un botón de 32 de
// alto, radio 16 y relleno 0 · 6 con hasta cuatro foodies de 26 × 30 pegados (primero los agentes y
// después las crías), «+N» si hay más, y a 18 px el resumen («2 trabajando», «1 te necesita»). Abierto
// el panel, el botón lleva surfaceContainerHigh; al pasar el mouse brilla (el brightness(1.15) del
// diseño). Un clic abre el panel de agentes (`clicked`).
//
// Sin agentes queda el botón vacío y «0 trabajando», como el diseño. Con `extras` (foodies.extras) va
// Robotín durmiendo en el botón y el resumen se esconde, como antes.
import QtQuick
import QtQuick.Effects
import "FoodieModel.js" as Model
import "../"

Row {
    id: root

    property var agents: []
    // Los colores del tema (Theme.colors, con los nombres de Material 3). También acepta los nombres
    // viejos (`dim`, `hover`) mientras la barra no pase Theme.colors.
    property var colors: ({})
    readonly property color dimColor: colors.onSurfaceVariant || colors.dim || "#cac4d0"   // i18n: no (color)
    readonly property color openColor: colors.surfaceContainerHigh || colors.hover || "#2b2930"   // i18n: no (color)
    property bool open: false
    property bool running: true
    // Lo que foo tiene y el artboard no (foodies.extras): Robotín durmiendo cuando no hay agentes.
    property bool extras: false
    // Reloj de afuera en segundos (capturas cuadro por cuadro); con −1, el de cada foodie.
    property real clock: -1
    // Cuántos mini-foodies entran (en una barra vertical, uno) y si va el resumen al lado.
    property int maxShown: 4
    property bool showSummary: true
    readonly property var all: Model.barOrder(Model.withSpecies(agents))
    readonly property var shownMinis: all.length > 0 ? all.slice(0, maxShown)
        : (extras ? [{ species: "robot", state: "sleeping" }] : [])

    signal clicked()

    spacing: 18

    Rectangle {
        id: button
        height: 32
        width: minis.implicitWidth + 12
        radius: Style.r(16)
        color: root.open ? root.openColor : "transparent"
        Accessible.role: Accessible.Button
        Accessible.name: Tr.t("foodie-bar-button")
        // brightness(1.15) al pasar el mouse (con la GPU; en una captura sin GPU no se ve).
        layer.enabled: area.containsMouse
        layer.effect: MultiEffect { brightness: 0.08 }

        Row {
            id: minis
            anchors.left: parent.left
            anchors.leftMargin: 6
            anchors.bottom: parent.bottom
            Repeater {
                model: root.shownMinis
                Foodie {
                    required property var modelData
                    required property int index
                    width: 26
                    height: 30
                    species: modelData.species
                    foodieState: modelData.state === "hello" ? "done" : modelData.state
                    shadow: false
                    texts: false
                    seed: 0
                    phase: index
                    running: root.running
                    clock: root.clock
                }
            }
            Text {
                visible: root.all.length > root.maxShown
                anchors.bottom: parent.bottom
                anchors.bottomMargin: 8
                leftPadding: 4; rightPadding: 4
                text: Tr.t("foodie-bar-more", { count: root.all.length - root.maxShown })
                color: root.dimColor
                font.pixelSize: 12
            }
        }

        MouseArea {
            id: area
            anchors.fill: parent
            hoverEnabled: true
            cursorShape: Qt.PointingHandCursor
            onClicked: root.clicked()
        }
    }

    Text {
        visible: root.showSummary && !(root.extras && root.agents.length === 0)
        anchors.verticalCenter: button.verticalCenter
        text: Model.summary(Tr.t, root.agents)
        color: root.dimColor
        font.pixelSize: 13
    }
}
