// La ventana de energía: Apagar, Reiniciar, Suspender y Cerrar sesión, en una tarjeta centrada en el monitor
// enfocado. Se abre y se cierra con `foo power menu` (que `food` reenvía a la UI), con la tecla que el
// compositor le asigne (Mod+Esc en los ejemplos de `compositors/`) o con `foo power`.
//
// Con el teclado: ← → eligen, Enter ejecuta, 1 a 4 ejecutan directo y Esc cierra; un clic en un botón
// ejecuta y un clic afuera de la tarjeta cierra. Solo dibuja: la acción la hace `foo power <acción>`
// (docs/power.md).
import QtQuick
import Quickshell
import Quickshell.Wayland
import "../"

PanelWindow {
    id: win

    required property var foo
    required property var palette_

    // Se muestra en el monitor enfocado (o en el primero si todavía no se sabe cuál es).
    readonly property bool onThisScreen: foo.focusedOutputName === "" || foo.focusedOutputName === screen.name
    readonly property bool shown: foo.powerMenuOpen && onThisScreen

    // Cuánto se ve (0 a 1): entra y sale animado. La ventana sigue visible mientras sale.
    property real reveal: shown ? 1 : 0
    Behavior on reveal {
        NumberAnimation { duration: Motion.pickerMs; easing.type: win.shown ? Motion.easeIn : Motion.easeOut }
    }

    visible: shown || reveal > 0.001
    anchors { top: true; bottom: true; left: true; right: true }
    color: "transparent"
    exclusionMode: ExclusionMode.Ignore
    WlrLayershell.namespace: "foo-power-menu"
    WlrLayershell.layer: WlrLayer.Overlay
    WlrLayershell.keyboardFocus: shown ? WlrKeyboardFocus.Exclusive : WlrKeyboardFocus.None

    // Fondo atenuado: un clic afuera de la tarjeta cierra la ventana.
    Rectangle {
        // Derecha a izquierda: los anclajes y las filas de adentro se espejan solos (el
        // atributo no anda en la ventana, solo en Items).
        LayoutMirroring.enabled: Tr.rtl
        LayoutMirroring.childrenInherit: true
        anchors.fill: parent
        color: "#000000"
        opacity: 0.55 * win.reveal
        MouseArea {
            anchors.fill: parent
            enabled: win.shown
            onClicked: win.foo.closePowerMenu()
        }
    }

    // Todo el contenido existe solo mientras la ventana está abierta.
    Loader {
        // Derecha a izquierda: los anclajes y las filas de adentro se espejan solos (el
        // atributo no anda en la ventana, solo en Items).
        LayoutMirroring.enabled: Tr.rtl
        LayoutMirroring.childrenInherit: true
        anchors.fill: parent
        active: win.visible
        opacity: win.reveal
        transform: Translate { y: (1 - win.reveal) * -Motion.slide * 1.5 }
        sourceComponent: content
    }

    Component {
        id: content

        FocusScope {
            id: root
            focus: true

            readonly property var palette_: win.palette_
            // Los íconos son de la fuente de símbolos (Nerd Font, la misma de la barra).
            readonly property var actions: [
                { id: "off", label: Tr.t("power-shutdown"), glyph: 0xF0425, danger: true },
                { id: "reboot", label: Tr.t("power-reboot"), glyph: 0xF0709, danger: true },
                { id: "suspend", label: Tr.t("power-suspend"), glyph: 0xF04B2, danger: false },
                { id: "logout", label: Tr.t("power-logout"), glyph: 0xF0343, danger: false }
            ]
            property int selected: 0

            function run(index) {
                if (index < 0 || index >= actions.length) return;
                win.foo.closePowerMenu();
                win.foo.act(["power", actions[index].id]);
            }
            function move(delta) { selected = (selected + delta + actions.length) % actions.length; }

            Component.onCompleted: forceActiveFocus()

            Keys.onPressed: event => {
                if (event.key === Qt.Key_Escape) {
                    win.foo.closePowerMenu();
                } else if (event.key === Qt.Key_Return || event.key === Qt.Key_Enter || event.key === Qt.Key_Space) {
                    root.run(root.selected);
                } else if (event.key === Qt.Key_Left || event.key === Qt.Key_Up) {
                    root.move(-1);
                } else if (event.key === Qt.Key_Right || event.key === Qt.Key_Down || event.key === Qt.Key_Tab) {
                    root.move(1);
                } else if (event.key >= Qt.Key_1 && event.key <= Qt.Key_4) {
                    root.run(event.key - Qt.Key_1);
                } else {
                    return;
                }
                event.accepted = true;
            }

            Rectangle {
                id: card
                anchors.centerIn: parent
                width: row.implicitWidth + 64
                height: row.implicitHeight + 120
                radius: 22
                color: root.palette_.base
                border { width: 1; color: Qt.alpha(root.palette_.accent, 0.35) }

                Text {
                    anchors { top: parent.top; topMargin: 24; horizontalCenter: parent.horizontalCenter }
                    text: Tr.t("power-title")
                    color: root.palette_.text
                    font { family: Fonts.family; pixelSize: 18; bold: true }
                }

                Row {
                    id: row
                    anchors { centerIn: parent; verticalCenterOffset: 4 }
                    spacing: 14

                    Repeater {
                        model: root.actions
                        Rectangle {
                            id: button
                            required property var modelData
                            required property int index
                            readonly property bool current: root.selected === index
                            readonly property color tint: modelData.danger ? root.palette_.danger : root.palette_.accent
                            width: 112
                            height: 112
                            radius: 18
                            color: current ? Qt.alpha(tint, 0.18) : root.palette_.surface
                            border { width: current ? 2 : 1; color: current ? tint : Qt.alpha(root.palette_.dim, 0.25) }
                            Behavior on color { ColorAnimation { duration: Motion.fast } }

                            Column {
                                anchors.centerIn: parent
                                spacing: 10
                                Text {
                                    anchors.horizontalCenter: parent.horizontalCenter
                                    text: String.fromCodePoint(button.modelData.glyph)
                                    color: button.current ? button.tint : root.palette_.text
                                    font { family: "Symbols Nerd Font"; pixelSize: 34 }
                                }
                                Text {
                                    anchors.horizontalCenter: parent.horizontalCenter
                                    text: button.modelData.label
                                    color: root.palette_.text
                                    font { family: Fonts.family; pixelSize: 13; bold: button.current }
                                }
                            }
                            Text {
                                anchors { top: parent.top; right: parent.right; margins: 8 }
                                text: String(button.index + 1)
                                color: root.palette_.dim
                                font { family: Fonts.family; pixelSize: 10 }
                            }

                            MouseArea {
                                anchors.fill: parent
                                hoverEnabled: true
                                onEntered: root.selected = button.index
                                onClicked: root.run(button.index)
                            }
                        }
                    }
                }

                Text {
                    anchors { bottom: parent.bottom; bottomMargin: 20; horizontalCenter: parent.horizontalCenter }
                    text: Tr.t("power-hints")
                    color: root.palette_.dim
                    font { family: Fonts.family; pixelSize: 11 }
                }
            }
        }
    }
}
