// El menú de energía, como el artboard «Main.dc.html» del canvas de diseño: una tarjeta centrada en el
// monitor enfocado con el usuario y el tiempo encendido arriba, seis acciones en una grilla de 3 × 2
// (Bloquear, Suspender, Hibernar, Cerrar sesión, Reiniciar, Apagar) y, para las cuatro que cierran
// todo, una confirmación con cuenta regresiva (`power.countdown`, 10 s). Se abre y se cierra con
// `foo power menu` (que `food` reenvía a la UI), con Mod+Esc, Mod+Supr o con `foo power`.
//
// Con el teclado: la letra de cada acción (B·S·H·C·R·A en español), las flechas recorren la grilla,
// Enter elige y Esc vuelve atrás o cierra. Un clic afuera de la tarjeta cierra. Solo dibuja: lo de
// arriba sale de `foo power info` y la acción la hace `foo power <acción>` (docs/power.md).
//
// Diferencias con el diseño (docs/adr/0008-power-menu.md): Bloquear, Suspender e Hibernar muestran
// su texto «…ando» un instante y cierran el menú antes de actuar (si no, al volver del bloqueo o de
// la suspensión el menú seguiría ahí); Hibernar se ve apagado si el equipo no puede hibernar.
import QtQuick
import Quickshell
import Quickshell.Io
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
        NumberAnimation { duration: Motion.pickerMs; easing.type: win.shown ? Motion.easeIn : Motion.easeOut; easing.bezierCurve: Motion.curve }
    }

    visible: shown || reveal > 0.001
    anchors { top: true; bottom: true; left: true; right: true }
    color: "transparent"
    exclusionMode: ExclusionMode.Ignore
    WlrLayershell.namespace: "foo-power-menu"
    WlrLayershell.layer: WlrLayer.Overlay
    WlrLayershell.keyboardFocus: shown ? WlrKeyboardFocus.Exclusive : WlrKeyboardFocus.None

    // Lo de arriba de la tarjeta: `foo power info --json`, cada vez que se abre.
    property var info: null
    onShownChanged: if (shown) infoProc.running = true
    Process {
        id: infoProc
        command: [win.foo.fooBin, "power", "info", "--json"]
        stdout: StdioCollector {
            onStreamFinished: {
                try { win.info = JSON.parse(text); } catch (e) { win.info = null; }
            }
        }
    }


    // Fondo atenuado: un clic afuera de la tarjeta cierra la ventana.
    Rectangle {
        // Derecha a izquierda: los anclajes y las filas de adentro se espejan solos (el
        // atributo no anda en la ventana, solo en Items).
        LayoutMirroring.enabled: Tr.rtl
        LayoutMirroring.childrenInherit: true
        anchors.fill: parent
        color: "#000000"   // i18n: no (color)
        opacity: 0.55 * win.reveal
        MouseArea {
            anchors.fill: parent
            enabled: win.shown
            onClicked: win.foo.closePowerMenu()
        }
    }

    // En vidrio (`theme.style`), niri desenfoca lo que queda detrás de la tarjeta.
    BackgroundEffect.blurRegion: Region {
        // Recién cuando terminó de entrar (la región no sigue la animación de entrada).
        item: Style.glass && win.reveal >= 1 && cardLoader.item ? cardLoader.item.blurPanel : null
        radius: Style.r(28)
    }

    // Todo el contenido existe solo mientras la ventana está abierta.
    Loader {
        id: cardLoader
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
        PowerMenuCard {
            foo: win.foo
            palette_: win.palette_
            info: win.info
        }
    }
}
