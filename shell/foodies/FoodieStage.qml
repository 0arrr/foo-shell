// Los foodies parados sobre el dock (artboard «Mascotas de IA»): uno por agente, las crías (subagentes)
// al 72 %. Al cambiar de estado muestran un globo un rato; al pasar el mouse, una etiqueta con el
// agente, el proyecto y qué está haciendo; un clic la deja fija. Quieto, el foodie camina un poco.
//
// No depende de Quickshell: la ventana (FoodiesOverlay) y la hoja de pruebas lo usan igual.
import QtQuick
import "FoodieModel.js" as Model
import "../"

Row {
    id: root

    // [{ id, name, project, species, state, detail, parent, since }]
    property var agents: []
    property var colors: ({ surface: "#36343B", text: "#E6E0E9", dim: "#CAC4D0", bubble: "#4F378B", bubbleText: "#EADDFF" })
    property real size: 96
    property bool running: true
    property string pinned: ""
    property string hovered: ""
    // Cuánto dura el globo después de un cambio de estado (ms).
    property int bubbleMs: 2600
    // Reloj de afuera en segundos (capturas cuadro por cuadro); con −1, el de verdad.
    property real clock: -1
    property real realNow: Date.now() / 1000
    readonly property real now: clock >= 0 ? clock : realNow

    // Corre aunque los foodies estén quietos (`running: false`, sin animaciones): si no, el globo de un
    // cambio de estado no se iría nunca.
    Timer {
        interval: 250
        repeat: true
        running: root.visible && root.clock < 0
        onTriggered: root.realNow = Date.now() / 1000
    }

    readonly property var shown: Model.ordered(Model.withSpecies(agents))

    layoutDirection: Qt.RightToLeft
    spacing: 0

    Repeater {
        model: root.shown

        Item {
            id: pet
            required property var modelData
            required property int index

            readonly property real k: modelData.parent ? 0.72 : 1
            readonly property real petSize: root.size * k
            readonly property bool labelShown: root.hovered === modelData.id || root.pinned === modelData.id
            property string lastState: ""
            property real bubbleAt: -1000
            readonly property bool bubbleOn: root.now - bubbleAt < root.bubbleMs / 1000

            width: Math.round(petSize * 1.45)
            height: root.size * 2.2

            onModelDataChanged: {
                if (lastState !== "" && modelData.state !== lastState && modelData.state !== "idle")
                    bubbleAt = root.now;
                lastState = modelData.state;
            }
            Component.onCompleted: lastState = modelData.state

            // El globo.
            Rectangle {
                visible: pet.bubbleOn && !pet.labelShown
                anchors.horizontalCenter: parent.horizontalCenter
                anchors.bottom: body.top
                anchors.bottomMargin: 4
                height: 22
                width: bubbleText.implicitWidth + 20
                radius: 11
                color: root.colors.bubble
                Text {
                    id: bubbleText
                    anchors.centerIn: parent
                    text: Tr.t("foodie-state-" + pet.modelData.state)
                    color: root.colors.bubbleText
                    font.pixelSize: 12
                    font.weight: Font.DemiBold
                }
            }

            Foodie {
                id: body
                anchors.horizontalCenter: parent.horizontalCenter
                anchors.bottom: label.top
                anchors.bottomMargin: 2
                width: pet.petSize
                species: pet.modelData.species
                foodieState: pet.modelData.state
                seed: pet.index
                running: root.running
                clock: root.clock
                // Quieto, camina de un lado a otro y mira para donde va.
                readonly property real walkPhase: t * 0.35 + pet.index
                face: pet.modelData.state === "idle" && Math.cos(walkPhase) < 0 ? -1 : 1
                transform: Translate { x: pet.modelData.state === "idle" ? Math.sin(body.walkPhase) * 18 : 0 }

                MouseArea {
                    anchors.fill: parent
                    hoverEnabled: true
                    cursorShape: Qt.PointingHandCursor
                    onEntered: root.hovered = pet.modelData.id
                    onExited: if (root.hovered === pet.modelData.id) root.hovered = ""
                    onClicked: root.pinned = root.pinned === pet.modelData.id ? "" : pet.modelData.id
                }
            }

            // La etiqueta: agente · proyecto, y qué hace.
            Item {
                id: label
                anchors.bottom: parent.bottom
                anchors.horizontalCenter: parent.horizontalCenter
                width: parent.width
                height: 34
                Rectangle {
                    visible: pet.labelShown
                    anchors.horizontalCenter: parent.horizontalCenter
                    anchors.top: parent.top
                    width: Math.max(nameText.implicitWidth, detailText.implicitWidth) + 20
                    height: 32
                    radius: 10
                    color: root.colors.surface
                    Column {
                        anchors.centerIn: parent
                        Text {
                            id: nameText
                            anchors.horizontalCenter: parent.horizontalCenter
                            text: Model.title(Tr.t, pet.modelData)
                            color: root.colors.text
                            font.pixelSize: 11
                            font.weight: Font.Bold
                        }
                        Text {
                            id: detailText
                            anchors.horizontalCenter: parent.horizontalCenter
                            text: Model.detail(Tr.t, pet.modelData)
                            color: root.colors.dim
                            font.pixelSize: 11
                        }
                    }
                }
            }
        }
    }
}
