// Menú flotante pegado a una pastilla de la barra.
//
// Se abre del lado de adentro de la pantalla (arriba de una barra de abajo, a la derecha de una
// barra a la izquierda...). Se cierra con un clic afuera o con Esc. El contenido va como hijos.
import QtQuick
import Quickshell
import "../../"

PopupWindow {
    id: popup

    required property Item anchorItem   // la pastilla que lo abre
    required property string edge       // borde de la barra: bottom, top, left o right
    required property var palette_
    property bool open: false
    property int cardWidth: 300
    default property alias content: column.data

    // Se pidió cerrar el menú (clic afuera o Esc). Quien lo abrió baja `open`: así `open`
    // queda siempre enlazado a su dueño y no se rompe al cerrarse desde acá.
    signal dismissed()

    // Separación entre la barra y la tarjeta: es margen transparente dentro de la ventana,
    // del lado por el que se pega a la pastilla.
    readonly property int gap: 8
    readonly property bool horizontalBar: edge === "bottom" || edge === "top"
    readonly property int pad: 14

    anchor.item: anchorItem
    anchor.edges: edge === "bottom" ? Edges.Top : edge === "top" ? Edges.Bottom
        : edge === "left" ? Edges.Right : Edges.Left
    anchor.gravity: anchor.edges
    anchor.adjustment: PopupAdjustment.Slide | PopupAdjustment.Flip

    // Un solo menú en pantalla a la vez (OpenMenu, ADR 0044). Si hay otro mostrado (abierto o
    // saliendo), este espera a que se vaya; el otro se cierra de golpe, sin la animación de
    // salida, para que el clic abra este al primer intento.
    property bool menuWaiting: false
    // Se cerró de golpe porque se abrió otro: la ventana se va sin esperar a que salga la tarjeta.
    property bool menuCut: false
    readonly property bool menuShowing: open && !menuWaiting

    onOpenChanged: {
        if (!open) {
            menuWaiting = false;
            return;
        }
        menuCut = false;
        const other = OpenMenu.current;
        if (other && other !== popup && other.visible) {
            menuWaiting = true;
            other.closeNow();
        }
    }

    // Lo cierra otro menú que se abre: avisa a su dueño y saca la ventana ya.
    function closeNow() {
        menuCut = true;
        if (open) dismissed();
    }

    Connections {
        target: OpenMenu
        // Un tic después: que el popup del otro termine de irse antes de pedir el nuevo.
        function onReleased() { if (popup.menuWaiting) Qt.callLater(() => popup.menuWaiting = false); }
    }

    // Cuánto se ve la tarjeta (0 a 1): entra y sale animada. La ventana sigue visible mientras sale.
    // Los nombres van con `menu` adelante: un menú que declare `shown` (el calendario tiene uno)
    // taparía el de acá.
    property real menuReveal: menuShowing ? 1 : 0
    Behavior on menuReveal {
        NumberAnimation {
            duration: Motion.menusMs
            easing.type: popup.menuShowing ? Motion.easeIn : Motion.easeOut; easing.bezierCurve: Motion.curve
        }
    }
    // Hacia dónde está la barra (desde ahí sale la tarjeta y hacia ahí vuelve).
    readonly property real towardX: edge === "left" ? -1 : edge === "right" ? 1 : 0
    readonly property real towardY: edge === "top" ? -1 : edge === "bottom" ? 1 : 0

    visible: menuShowing || (menuReveal > 0.001 && !menuCut)
    grabFocus: true
    color: "transparent"
    implicitWidth: cardWidth + (horizontalBar ? 0 : gap)
    implicitHeight: card.height + (horizontalBar ? gap : 0)

    onVisibleChanged: {
        if (visible) {
            OpenMenu.current = popup;
            return;
        }
        // El compositor cierra el menú con un clic afuera.
        if (open) dismissed();
        if (OpenMenu.current === popup) {
            OpenMenu.current = null;
            OpenMenu.released();
        }
    }
    Component.onDestruction: if (OpenMenu.current === popup) {
        OpenMenu.current = null;
        OpenMenu.released();
    }

    Rectangle {
        // Derecha a izquierda: los anclajes y las filas de adentro se espejan solos (el
        // atributo no anda en la ventana, solo en Items).
        LayoutMirroring.enabled: Tr.rtl
        LayoutMirroring.childrenInherit: true
        id: card
        x: edge === "left" ? popup.gap : 0
        y: edge === "top" ? popup.gap : 0
        width: popup.cardWidth
        height: column.implicitHeight + 2 * popup.pad
        radius: Style.r(14)
        color: popup.palette_.base
        border.width: 1
        border.color: popup.palette_.surface
        opacity: popup.menuReveal
        transform: [
            Translate {
                x: popup.towardX * (1 - popup.menuReveal) * Motion.slide
                y: popup.towardY * (1 - popup.menuReveal) * Motion.slide
            },
            Scale {
                // Crece desde el lado de la barra.
                origin.x: popup.towardX < 0 ? 0 : (popup.towardX > 0 ? card.width : card.width / 2)
                origin.y: popup.towardY < 0 ? 0 : (popup.towardY > 0 ? card.height : card.height / 2)
                xScale: Motion.from + (1 - Motion.from) * popup.menuReveal
                yScale: Motion.from + (1 - Motion.from) * popup.menuReveal
            }
        ]

        Column {
            id: column
            x: popup.pad
            y: popup.pad
            width: parent.width - 2 * popup.pad
            spacing: 8
        }

        // Esc lo cierra. niri le da el teclado a la ventana de la barra, no al menú, y Qt no le
        // entrega la tecla a ningún ítem: va como atajo de toda la aplicación, solo con este menú
        // en pantalla (hay uno solo a la vez, así que no se pisan). ADR 0044.
        Shortcut {
            sequence: "Escape"
            context: Qt.ApplicationShortcut
            enabled: popup.menuShowing
            onActivated: popup.dismissed()
        }
    }

    // Con el puntero en otra ventana de foo (el dock), los clics que Qt le pasa a este menú no son
    // de acá (OpenMenu.pointerAway): el primero lo cierra sin tocar nada del menú.
    MouseArea {
        anchors.fill: parent
        z: 100
        enabled: popup.menuShowing && OpenMenu.pointerAway !== null
        acceptedButtons: Qt.AllButtons
        onPressed: OpenMenu.dismissCurrent()
    }
}
