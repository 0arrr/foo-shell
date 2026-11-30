// El panel de agentes que se despliega desde la barra: un renglón por agente con su foodie, el nombre
// y el proyecto, hace cuánto está en ese estado y qué hace (en rojo si te necesita). Las crías van
// debajo de su agente, con sangría.
import QtQuick
import "FoodieModel.js" as Model
import "../"

Rectangle {
    id: root

    property var agents: []
    property var colors: ({ panel: "#0F0D13", row: "#211F26", text: "#E6E0E9", dim: "#CAC4D0", danger: "#F2B8B5" })
    property bool running: true
    // Reloj de afuera en segundos (capturas cuadro por cuadro); con −1, el de cada foodie.
    property real clock: -1
    // La hora de referencia para «hace cuánto» (la hoja de pruebas la fija).
    property real now: Date.now()
    readonly property var shown: Model.ordered(Model.withSpecies(agents))

    width: 400
    implicitHeight: column.implicitHeight + 32
    height: implicitHeight
    radius: 28
    topLeftRadius: 0
    topRightRadius: 0
    color: root.colors.panel
    Accessible.role: Accessible.Dialog
    Accessible.name: Tr.t("foodie-panel-title")

    Timer {
        interval: 1000
        repeat: true
        running: root.running && root.visible
        onTriggered: root.now = Date.now()
    }

    Column {
        id: column
        x: 16; y: 16
        width: parent.width - 32
        spacing: 8

        Row {
            width: parent.width
            Text {
                width: parent.width - count.implicitWidth
                text: Tr.t("foodie-panel-title")
                color: root.colors.text
                font.pixelSize: 18
                font.weight: Font.Medium
            }
            Text {
                id: count
                anchors.verticalCenter: parent.verticalCenter
                text: Tr.t("foodie-panel-count", { count: root.agents.length })
                color: root.colors.dim
                font.pixelSize: 12
            }
        }

        Text {
            visible: root.agents.length === 0
            width: parent.width
            wrapMode: Text.WordWrap
            text: Tr.t("foodie-panel-empty")
            color: root.colors.dim
            font.pixelSize: 13
        }

        Repeater {
            model: root.shown
            Rectangle {
                id: row
                required property var modelData
                required property int index
                x: modelData.parent ? 24 : 0
                width: column.width - x
                height: 62
                radius: 16
                color: root.colors.row

                Foodie {
                    id: face
                    x: 12
                    anchors.verticalCenter: parent.verticalCenter
                    width: 40
                    species: row.modelData.species
                    foodieState: row.modelData.state
                    shadow: false
                    seed: row.index
                    running: root.running
                    clock: root.clock
                }
                Column {
                    anchors.left: face.right
                    anchors.leftMargin: 12
                    anchors.right: parent.right
                    anchors.rightMargin: 12
                    anchors.verticalCenter: parent.verticalCenter
                    spacing: 2
                    Row {
                        width: parent.width
                        spacing: 8
                        Text {
                            width: parent.width - sinceText.implicitWidth - 8
                            elide: Text.ElideRight
                            text: Model.title(Tr.t, row.modelData)
                            color: root.colors.text
                            font.pixelSize: 14
                            font.weight: Font.Medium
                        }
                        Text {
                            id: sinceText
                            text: row.modelData.since ? Model.since(Tr.t, row.modelData.since, root.now) : ""
                            color: root.colors.dim
                            font.pixelSize: 12
                        }
                    }
                    Text {
                        width: parent.width
                        elide: Text.ElideRight
                        text: Model.detail(Tr.t, row.modelData)
                        color: row.modelData.state === "waiting" ? root.colors.danger : root.colors.dim
                        font.pixelSize: 12
                    }
                }
            }
        }
    }
}
