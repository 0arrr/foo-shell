// Agente de polkit de foo: la ventana que pide la contraseña cuando algo necesita privilegios
// (`pkexec`, instalar un paquete desde el lanzador, etc.).
//
// Se registra solo en polkit para la sesión (Quickshell.Services.Polkit) y muestra una tarjeta
// centrada, en el monitor enfocado, mientras haya una autenticación pendiente. Enter autoriza, Esc
// cancela.
//
// A diferencia del resto de la UI, esto **no pasa por `food` ni por `foo`**: la contraseña va
// directo de este campo al agente de polkit y nunca se guarda, ni se escribe en un registro, ni
// llega a otro proceso de foo (ver docs/adr/0014-agente-de-polkit.md). Si ya hay otro agente
// registrado en la sesión, polkit rechaza el nuestro y este diálogo nunca aparece.
//
// Cuando la contraseña es para una instalación que se pidió desde el lanzador y el lanzador está
// abierto, se pide adentro del lanzador (artboard «LauncherInstall», launcher/PackageJob.qml) y esta
// ventana no aparece (`handledElsewhere`).
import QtQuick
import Quickshell
import Quickshell.Services.Polkit
import Quickshell.Wayland
import "../"

Scope {
    id: root

    required property var foo
    required property var palette_
    // Otro (el lanzador) está mostrando este pedido: esta ventana no aparece.
    property bool handledElsewhere: false

    PolkitAgent { id: agent }

    readonly property var flow: agent.flow
    // Hay una autenticación en curso que todavía no terminó.
    readonly property bool pending: agent.isActive && flow !== null && !flow.isCompleted

    Variants {
        model: Quickshell.screens

        PanelWindow {
            id: win
            required property var modelData
            screen: modelData

            // Se muestra en el monitor enfocado (o en el primero si todavía no se sabe cuál es).
            readonly property bool onThisScreen: root.foo.focusedOutputName === ""
                ? screen === Quickshell.screens[0] : root.foo.focusedOutputName === screen.name

            readonly property bool shown: root.pending && onThisScreen && !root.handledElsewhere
            // Cuánto se ve (0 a 1): entra y sale animado. La ventana sigue visible mientras sale.
            property real reveal: shown ? 1 : 0
            Behavior on reveal {
                NumberAnimation { duration: Motion.polkitMs; easing.type: win.shown ? Motion.easeIn : Motion.easeOut; easing.bezierCurve: Motion.curve }
            }
            visible: shown || reveal > 0.001
            anchors { top: true; bottom: true; left: true; right: true }
            color: "transparent"
            exclusionMode: ExclusionMode.Ignore
            WlrLayershell.namespace: "foo-polkit"
            WlrLayershell.layer: WlrLayer.Overlay
            WlrLayershell.keyboardFocus: shown ? WlrKeyboardFocus.Exclusive : WlrKeyboardFocus.None
            // En vidrio (`theme.style`), niri desenfoca lo que queda detrás de la tarjeta.
            BackgroundEffect.blurRegion: Region {
                item: Style.glass && win.reveal >= 1 ? card : null
                radius: card.radius
            }

            function submit() {
                if (!root.flow || !root.flow.isResponseRequired) return;
                const answer = input.text;
                // Se borra antes de seguir: la contraseña no se queda en el campo.
                input.text = "";
                root.flow.submit(answer);
            }

            function cancel() {
                input.text = "";
                if (root.flow) root.flow.cancelAuthenticationRequest();
            }

            // Cada vez que polkit pide una respuesta (la primera o un nuevo intento) se arranca
            // con el campo vacío y con el foco puesto.
            Connections {
                target: root.flow
                function onIsResponseRequiredChanged() {
                    input.text = "";
                    if (root.flow && root.flow.isResponseRequired) input.forceActiveFocus();
                }
            }
            onVisibleChanged: if (visible) { input.text = ""; input.forceActiveFocus(); }

            // Fondo atenuado. A diferencia del lanzador, un clic afuera **no** cancela: pedir
            // privilegios no se debería poder descartar sin querer.
            Rectangle {
                // Derecha a izquierda: los anclajes y las filas de adentro se espejan solos (el
                // atributo no anda en la ventana, solo en Items).
                LayoutMirroring.enabled: Tr.rtl
                LayoutMirroring.childrenInherit: true
                anchors.fill: parent
                color: "#000000"
                opacity: 0.55 * win.reveal
                MouseArea { anchors.fill: parent }
            }

            Rectangle {
                // Derecha a izquierda: los anclajes y las filas de adentro se espejan solos (el
                // atributo no anda en la ventana, solo en Items).
                LayoutMirroring.enabled: Tr.rtl
                LayoutMirroring.childrenInherit: true
                id: card
                // El borde y la sombra del estilo (`theme.style`, Style.qml).
                StyleEdge { c: root.palette_ }
                StyleShadow { c: root.palette_; fill: root.palette_.base }
                anchors.centerIn: parent
                width: Math.min(440, parent.width - 40)
                height: column.implicitHeight + 36
                radius: Style.r(16)
                color: Style.pixel ? "transparent" : (root.palette_.base)
                border.width: Style.pixel ? 0 : 1
                border.color: root.palette_.accent
                opacity: win.reveal
                transform: [
                    Translate { y: (1 - win.reveal) * -Motion.slide * 1.5 },
                    Scale {
                        origin.x: card.width / 2
                        origin.y: card.height / 2
                        xScale: Motion.from + (1 - Motion.from) * win.reveal
                        yScale: Motion.from + (1 - Motion.from) * win.reveal
                    }
                ]

                Column {
                    id: column
                    x: 18
                    y: 18
                    width: parent.width - 36
                    spacing: 12

                    Row {
                        spacing: 10
                        Image {
                            width: 32
                            height: 32
                            sourceSize: Qt.size(32, 32)
                            source: Quickshell.iconPath(
                                root.flow && root.flow.iconName ? root.flow.iconName : "dialog-password",
                                "dialog-password")
                        }
                        Text {
                            anchors.verticalCenter: parent.verticalCenter
                            text: Tr.t("polkit-title")
                            color: root.palette_.text
                            font { family: Fonts.family; pixelSize: 15; bold: true }
                        }
                    }

                    // Qué se está por autorizar (lo escribe la aplicación que pidió el permiso).
                    Text {
                        width: parent.width
                        wrapMode: Text.Wrap
                        text: root.flow ? root.flow.message : ""
                        color: root.palette_.text
                        font { family: Fonts.family; pixelSize: 13 }
                    }

                    Text {
                        visible: root.flow && root.flow.isResponseRequired
                        width: parent.width
                        text: root.flow && root.flow.inputPrompt ? root.flow.inputPrompt : Tr.t("polkit-password-prompt")
                        color: root.palette_.dim
                        font { family: Fonts.family; pixelSize: 12 }
                    }

                    Rectangle {
                        width: parent.width
                        height: 40
                        radius: Style.r(10)
                        color: root.palette_.surface
                        border.width: 1
                        border.color: input.activeFocus ? root.palette_.accent : "transparent"

                        TextInput {
                            id: input
                            anchors { fill: parent; leftMargin: 12; rightMargin: 12 }
                            verticalAlignment: TextInput.AlignVCenter
                            enabled: root.flow && root.flow.isResponseRequired
                            // La contraseña va oculta salvo que polkit pida lo contrario.
                            echoMode: root.flow && root.flow.responseVisible ? TextInput.Normal : TextInput.Password
                            passwordCharacter: "•"
                            color: root.palette_.text
                            selectionColor: root.palette_.accent
                            selectedTextColor: root.palette_.base
                            font { family: Fonts.family; pixelSize: 15 }
                            clip: true
                            Keys.onReturnPressed: win.submit()
                            Keys.onEnterPressed: win.submit()
                            Keys.onEscapePressed: win.cancel()
                        }
                    }

                    // Un intento fallido: polkit vuelve a pedir la contraseña y esto avisa por qué.
                    Text {
                        visible: root.flow && root.flow.failed
                        width: parent.width
                        wrapMode: Text.Wrap
                        text: Tr.t("polkit-wrong-password")
                        color: root.palette_.danger
                        font { family: Fonts.family; pixelSize: 12 }
                    }

                    // Mensajes de polkit: "Authentication failure" y similares (en rojo si es un error).
                    Text {
                        visible: text !== ""
                        width: parent.width
                        wrapMode: Text.Wrap
                        text: root.flow ? root.flow.supplementaryMessage : ""
                        color: root.flow && root.flow.supplementaryIsError ? root.palette_.danger : root.palette_.dim
                        font { family: Fonts.family; pixelSize: 12 }
                    }

                    Row {
                        spacing: 8
                        anchors.right: parent.right

                        Repeater {
                            model: [
                                { label: Tr.t("common-cancel"), primary: false },
                                { label: Tr.t("polkit-authorize"), primary: true }
                            ]
                            delegate: Rectangle {
                                required property var modelData
                                width: 96
                                height: 34
                                radius: Style.r(10)
                                color: modelData.primary ? root.palette_.accent : root.palette_.surface
                                opacity: modelData.primary && !(root.flow && root.flow.isResponseRequired) ? 0.5 : 1

                                Text {
                                    anchors.centerIn: parent
                                    text: modelData.label
                                    color: modelData.primary ? root.palette_.base : root.palette_.text
                                    font { family: Fonts.family; pixelSize: 13; bold: modelData.primary }
                                }
                                MouseArea {
                                    anchors.fill: parent
                                    cursorShape: Qt.PointingHandCursor
                                    onClicked: modelData.primary ? win.submit() : win.cancel()
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}
