// Los foodies parados sobre el dock (artboard «Mascotas de IA — m3-pets», ADR 0020): uno por agente
// en el orden en que llegaron, las crías (subagentes) al 72 %. Cada uno ocupa un lugar de 1,45 veces
// su tamaño y 210 px de alto (con 96 de tamaño). Al cambiar de estado (salvo a «idle») muestra un
// globo 2,6 s; al pasar el mouse, una etiqueta con el agente, el proyecto y qué hace. Un clic avisa
// `activated` (la ventana lleva a la terminal del agente); un clic derecho deja fija la etiqueta.
// Quieto, camina de un lado a otro y mira para donde va; al ponerse a trabajar frena de a poco.
//
// No depende de Quickshell: la ventana (FoodiesOverlay) y las hojas de pruebas lo usan igual.
import QtQuick
import "FoodieModel.js" as Model
import "../"

Row {
    id: root

    // [{ id, name, project, species, state, detail, parent, since }]
    property var agents: []
    // Roles de Material 3 del tema (Theme.colors): el globo es primaryContainer, la etiqueta
    // surfaceContainerHighest.
    property var colors: ({
        surfaceContainerHighest: "#36343b", onSurface: "#e6e0e9", onSurfaceVariant: "#cac4d0",   // i18n: no (colores)
        primaryContainer: "#235107", onPrimaryContainer: "#b7f397"
    })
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
    // Para las hojas de pruebas: los globos que se ven ya ({ id: true }).
    property var forcedBubbles: ({})

    // Un clic en un foodie: el agente (como en `agents`, con `agent` y `session`).
    signal activated(var agent)

    // Corre aunque los foodies estén quietos (`running: false`, sin animaciones): si no, el globo de un
    // cambio de estado no se iría nunca.
    Timer {
        interval: 250
        repeat: true
        running: root.visible && root.clock < 0
        onTriggered: root.realNow = Date.now() / 1000
    }

    readonly property var shown: Model.ordered(Model.withSpecies(agents))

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
            readonly property bool bubbleOn: root.forcedBubbles[modelData.id] === true
                || root.now - bubbleAt < root.bubbleMs / 1000
            // El paseo de «idle» (px): sin(t · 0,35 + i) · 18; en otro estado vuelve al centro (×0,85 por
            // cuadro, como el artboard).
            property real walk: 0

            width: Math.round(petSize * 1.45)
            height: Math.round(root.size * 210 / 96)

            onModelDataChanged: {
                if (lastState !== "" && modelData.state !== lastState && modelData.state !== "idle")
                    bubbleAt = root.now;
                lastState = modelData.state;
            }
            Component.onCompleted: lastState = modelData.state

            // El globo: 22 de alto, radio 11, texto de 12 seminegrita; 4 px arriba de la cabeza.
            Rectangle {
                visible: pet.bubbleOn && !pet.labelShown
                anchors.horizontalCenter: parent.horizontalCenter
                anchors.bottom: body.top
                anchors.bottomMargin: 4
                height: 22
                width: bubbleText.implicitWidth + 20
                radius: Style.r(11)
                color: root.colors.primaryContainer
                Text {
                    id: bubbleText
                    anchors.centerIn: parent
                    text: Tr.t("foodie-state-" + pet.modelData.state)
                    color: root.colors.onPrimaryContainer
                    font.pixelSize: 12
                    font.weight: Fonts.weight(Font.DemiBold); font.styleName: Fonts.style(Font.DemiBold)
                }
            }

            Foodie {
                id: body
                anchors.horizontalCenter: parent.horizontalCenter
                anchors.bottom: label.top
                anchors.bottomMargin: 2
                width: pet.petSize
                height: Math.round(pet.petSize * 1.22)
                species: pet.modelData.species
                foodieState: pet.modelData.state
                seed: pet.index
                running: root.running
                clock: root.clock
                // El reloj común (sin el adelanto de cada uno), para caminar como en el diseño.
                readonly property real walkPhase: (t - phase) * 0.35 + pet.index
                face: pet.modelData.state === "idle" && Math.cos(walkPhase) < 0 ? -1 : 1
                transform: Translate { x: Math.round(pet.walk) }
                onTChanged: pet.walk = pet.modelData.state === "idle" ? Math.sin(walkPhase) * 18
                    : (Math.abs(pet.walk) < 0.5 ? 0 : pet.walk * 0.85)

                MouseArea {
                    anchors.fill: parent
                    hoverEnabled: true
                    cursorShape: Qt.PointingHandCursor
                    onEntered: root.hovered = pet.modelData.id
                    onExited: if (root.hovered === pet.modelData.id) root.hovered = ""
                    acceptedButtons: Qt.LeftButton | Qt.RightButton
                    onClicked: mouse => {
                        if (mouse.button === Qt.RightButton)
                            root.pinned = root.pinned === pet.modelData.id ? "" : pet.modelData.id;
                        else
                            root.activated(pet.modelData);
                    }
                }
            }

            // La etiqueta (relleno 3 · 10, radio 10): agente · proyecto en 11 negrita, y qué hace en 10,5.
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
                    height: labelColumn.implicitHeight + 6
                    radius: Style.r(10)
                    color: root.colors.surfaceContainerHighest
                    Column {
                        id: labelColumn
                        anchors.centerIn: parent
                        Text {
                            id: nameText
                            anchors.horizontalCenter: parent.horizontalCenter
                            text: Model.title(Tr.t, pet.modelData)
                            color: root.colors.onSurface
                            font.pixelSize: 11
                            font.weight: Fonts.weight(Font.Bold); font.styleName: Fonts.style(Font.Bold)
                        }
                        Text {
                            id: detailText
                            anchors.horizontalCenter: parent.horizontalCenter
                            text: Model.detail(Tr.t, pet.modelData)
                            color: root.colors.onSurfaceVariant
                            // 10,5 px: pixelSize es entero, así que va en puntos (96 ppp lógicos).
                            font.pointSize: 10.5 * 72 / 96
                        }
                    }
                }
            }
        }
    }
}
