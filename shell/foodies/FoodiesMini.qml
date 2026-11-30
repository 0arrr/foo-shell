// Los mini-foodies de la barra: hasta cuatro agentes principales, «+N» si hay más, y al lado el
// resumen («2 trabajando», «1 te necesita»). Un clic abre el panel de agentes (`clicked`). Sin
// agentes queda Robotín durmiendo, solo (sin resumen), para que el panel se pueda abrir igual.
import QtQuick
import "FoodieModel.js" as Model
import "../"

Row {
    id: root

    property var agents: []
    property var colors: ({ text: "#E6E0E9", dim: "#CAC4D0", hover: "#2B2930" })
    property bool open: false
    property bool running: true
    // Reloj de afuera en segundos (capturas cuadro por cuadro); con −1, el de cada foodie.
    property real clock: -1
    // Cuántos mini-foodies entran (en una barra vertical, uno) y si va el resumen al lado.
    property int maxShown: 4
    property bool showSummary: true
    readonly property var main: Model.withSpecies(agents).filter(a => !a.parent)
    readonly property var shownMinis: main.length > 0 ? main.slice(0, maxShown) : [{ species: "robot", state: "sleeping" }]

    signal clicked()

    spacing: 10

    Rectangle {
        id: button
        height: 32
        width: minis.implicitWidth + 12
        radius: 16
        color: root.open || area.containsMouse ? root.colors.hover : "transparent"
        Accessible.role: Accessible.Button
        Accessible.name: Tr.t("foodie-bar-button")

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
                    species: modelData.species
                    foodieState: modelData.state === "hello" ? "done" : modelData.state
                    shadow: false
                    seed: index
                    running: root.running
                    clock: root.clock
                }
            }
            Text {
                visible: root.main.length > root.maxShown
                anchors.bottom: parent.bottom
                anchors.bottomMargin: 8
                leftPadding: 4; rightPadding: 4
                text: Tr.t("foodie-bar-more", { count: root.main.length - root.maxShown })
                color: root.colors.dim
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
        visible: root.showSummary && root.agents.length > 0
        anchors.verticalCenter: button.verticalCenter
        text: Model.summary(Tr.t, root.agents)
        color: root.colors.dim
        font.pixelSize: 13
    }
}
