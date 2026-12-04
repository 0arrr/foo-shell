// El panel de agentes que se despliega desde los mini-foodies de la barra (artboard «Mascotas de IA —
// m3-pets», ADR 0020): 400 de ancho, relleno 16, radio 0 · 0 · 28 · 28 y 8 entre renglones. Arriba
// «Agentes» y cuántos son; después un renglón por agente (relleno 8 · 12, radio 16) con su foodie en
// una caja de 40 × 46, el nombre y el proyecto, hace cuánto está en ese estado y qué hace (en el color
// de error si te necesita). Las crías van con 24 px de sangría, en el orden en que llegaron.
import QtQuick
import "FoodieModel.js" as Model
import "../"

Rectangle {
    id: root

    property var agents: []
    // Los colores del tema (Theme.colors, con los nombres de Material 3): el panel es
    // surfaceContainerLowest (el de la barra) y cada renglón surfaceContainer. También acepta los
    // nombres viejos (`panel`, `row`, `text`, `dim`, `danger`) mientras el menú de la barra los pase.
    property var colors: ({})
    readonly property color panelColor: colors.panel || colors.surfaceContainerLowest || "#0f0d13"   // i18n: no (color)
    readonly property color rowColor: colors.row || colors.surfaceContainer || "#211f26"   // i18n: no (color)
    readonly property color textColor: colors.onSurface || colors.text || "#e6e0e9"   // i18n: no (color)
    readonly property color dimColor: colors.onSurfaceVariant || colors.dim || "#cac4d0"   // i18n: no (color)
    readonly property color errorColor: colors.error || colors.danger || "#f2b8b5"   // i18n: no (color)
    property bool running: true
    // Lo que foo tiene y el artboard no (foodies.extras): el texto de «ningún agente» y las horas.
    property bool extras: false
    // Reloj de afuera en segundos (capturas cuadro por cuadro); con −1, el de cada foodie.
    property real clock: -1
    // La hora de referencia para «hace cuánto» (la hoja de pruebas la fija).
    property real now: Date.now()
    property bool liveNow: true
    readonly property var shown: Model.ordered(Model.withSpecies(agents))

    // Un clic (o Enter) en un renglón: el agente, para ir a su terminal (ADR 0028).
    signal activated(var agent)

    width: 400
    implicitHeight: column.implicitHeight + 32
    height: implicitHeight
    radius: Style.r(28)
    topLeftRadius: Style.r(0)
    topRightRadius: Style.r(0)
    color: root.panelColor
    Accessible.role: Accessible.Dialog
    Accessible.name: Tr.t("foodie-panel-title")

    Timer {
        interval: 1000
        repeat: true
        running: root.running && root.visible && root.liveNow
        onTriggered: root.now = Date.now()
    }

    Column {
        id: column
        x: 16; y: 16
        width: parent.width - 32
        spacing: 8

        Item {
            width: parent.width
            height: title.implicitHeight
            Text {
                id: title
                anchors.left: parent.left
                anchors.right: count.left
                text: Tr.t("foodie-panel-title")
                color: root.textColor
                font.pixelSize: 18
                font.weight: Fonts.weight(Font.Medium); font.styleName: Fonts.style(Font.Medium)
            }
            Text {
                id: count
                anchors.right: parent.right
                anchors.verticalCenter: parent.verticalCenter
                text: Tr.t("foodie-panel-count", { count: root.agents.length })
                color: root.dimColor
                font.pixelSize: 12
            }
        }

        Text {
            visible: root.extras && root.agents.length === 0
            width: parent.width
            wrapMode: Text.WordWrap
            text: Tr.t("foodie-panel-empty")
            color: root.dimColor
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
                height: 46 + 16
                radius: Style.r(16)
                color: root.rowColor
                activeFocusOnTab: true
                Accessible.role: Accessible.Button
                Accessible.name: Model.title(Tr.t, modelData)
                Accessible.description: Model.detail(Tr.t, modelData)
                Accessible.onPressAction: root.activated(modelData)
                Keys.onReturnPressed: root.activated(modelData)
                Keys.onEnterPressed: root.activated(modelData)
                Keys.onSpacePressed: root.activated(modelData)

                // Al pasar el mouse o con el foco, una capa del color del texto (el «hover» de M3), y
                // un borde para el foco del teclado.
                Rectangle {
                    anchors.fill: parent
                    radius: parent.radius
                    color: root.textColor
                    opacity: rowArea.containsMouse ? 0.08 : (row.activeFocus ? 0.1 : 0)
                    border.width: row.activeFocus ? Style.focusWidth : 0
                    border.color: root.textColor
                }
                MouseArea {
                    id: rowArea
                    anchors.fill: parent
                    hoverEnabled: true
                    cursorShape: Qt.PointingHandCursor
                    onClicked: root.activated(row.modelData)
                }

                Foodie {
                    id: face
                    x: 12
                    anchors.verticalCenter: parent.verticalCenter
                    width: 40
                    height: 46
                    species: row.modelData.species
                    foodieState: row.modelData.state
                    shadow: false
                    texts: false
                    seed: 0
                    phase: row.index * 0.7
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
                    Item {
                        width: parent.width
                        height: nameText.implicitHeight
                        Text {
                            id: nameText
                            anchors.left: parent.left
                            anchors.right: sinceText.left
                            anchors.rightMargin: 8
                            elide: Text.ElideRight
                            text: Model.title(Tr.t, row.modelData)
                            color: root.textColor
                            font.pixelSize: 14
                            font.weight: Fonts.weight(Font.Medium); font.styleName: Fonts.style(Font.Medium)
                        }
                        Text {
                            id: sinceText
                            anchors.right: parent.right
                            anchors.top: parent.top
                            text: row.modelData.since ? Model.since(Tr.t, row.modelData.since, root.now, root.extras) : ""
                            color: root.dimColor
                            font.pixelSize: 12
                        }
                    }
                    Text {
                        width: parent.width
                        elide: Text.ElideRight
                        text: Model.detail(Tr.t, row.modelData)
                        color: row.modelData.state === "waiting" ? root.errorColor : root.dimColor
                        font.pixelSize: 12
                    }
                }
            }
        }
    }
}
