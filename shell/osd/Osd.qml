// El cartel del volumen y el brillo: un ícono, una barra y el número, centrado arriba o abajo
// (`osd.position`) en el monitor enfocado. Aparece un momento y se va solo.
//
// Una ventana por monitor, transparente a los clics (no se puede tocar) y sin teclado. Solo
// dibuja: qué muestra y cuándo lo decide OsdState.
import QtQuick
import Quickshell
import Quickshell.Wayland
import "../"

PanelWindow {
    id: win

    required property var foo
    required property var osd        // OsdState
    required property var palette_

    // Se muestra en el monitor enfocado (o en el primero si todavía no se sabe cuál es).
    readonly property bool onThisScreen: foo.focusedOutputName === ""
        ? screen === Quickshell.screens[0] : foo.focusedOutputName === screen.name
    readonly property bool atTop: osd.settings.position === "top"
    // La barra tapa el borde donde está: el cartel se corre para no quedar debajo.
    readonly property int barSpace: (foo.config.bar && foo.config.bar.position === (atTop ? "top" : "bottom"))
        ? foo.config.bar.height : 0

    // Sigue en pantalla hasta que termina de desvanecerse.
    visible: onThisScreen && (osd.shown || card.opacity > 0.01)
    anchors { top: atTop; bottom: !atTop }
    margins { top: 50 + barSpace; bottom: 50 + barSpace }
    implicitWidth: card.width
    implicitHeight: card.height
    color: "transparent"
    exclusionMode: ExclusionMode.Ignore
    WlrLayershell.namespace: "foo-osd"
    WlrLayershell.layer: WlrLayer.Overlay
    // Una región vacía: ningún clic llega acá, todos pasan a lo que esté debajo.
    mask: Region {}

    function glyph() {
        // Íconos Nerd Font (Material Design), los mismos que usa la barra.
        const code = osd.kind === "brightness" ? 0xF00DF
            : (osd.muted || osd.value === 0 ? 0xF075F
            : (osd.value < 34 ? 0xF057F : (osd.value < 67 ? 0xF0580 : 0xF057E)));
        return String.fromCodePoint(code);
    }

    Rectangle {
        // Derecha a izquierda: los anclajes y las filas de adentro se espejan solos (el
        // atributo no anda en la ventana, solo en Items).
        LayoutMirroring.enabled: Tr.rtl
        LayoutMirroring.childrenInherit: true
        id: card
        width: 280
        height: 56
        radius: 28
        color: win.palette_.base
        border.width: 1
        border.color: win.palette_.surface
        opacity: win.osd.shown ? 1 : 0
        Behavior on opacity { NumberAnimation { duration: 140 } }

        Row {
            anchors { fill: parent; leftMargin: 20; rightMargin: 20 }
            spacing: 14

            Text {
                anchors.verticalCenter: parent.verticalCenter
                width: 26
                horizontalAlignment: Text.AlignHCenter
                text: win.glyph()
                color: win.osd.muted ? win.palette_.dim : win.palette_.accent
                font { family: "Symbols Nerd Font"; pixelSize: 22 }
            }

            // La barra: llena a 100 %. Un volumen que pasa de 100 se pinta con el color de aviso.
            Rectangle {
                id: track
                anchors.verticalCenter: parent.verticalCenter
                width: parent.width - 26 - 52 - 2 * parent.spacing
                height: 8
                radius: 4
                color: win.palette_.surface

                Rectangle {
                    width: parent.width * Math.min(win.osd.value, 100) / 100
                    height: parent.height
                    radius: 4
                    color: win.osd.muted ? win.palette_.dim
                        : (win.osd.value > 100 ? win.palette_.danger : win.palette_.accent)
                    Behavior on width { NumberAnimation { duration: 90 } }
                }
            }

            Text {
                anchors.verticalCenter: parent.verticalCenter
                width: 52
                horizontalAlignment: Text.AlignRight
                text: win.osd.muted ? Tr.t("osd-muted") : win.osd.value + "%"
                color: win.osd.muted ? win.palette_.dim : win.palette_.text
                font { family: Fonts.family; pixelSize: 14; bold: true }
            }
        }
    }
}
