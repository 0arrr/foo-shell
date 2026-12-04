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

    // Cuánto se ve la tarjeta (0 a 1): entra y sale animada. La ventana sigue visible mientras sale.
    property real shown: open ? 1 : 0
    Behavior on shown {
        NumberAnimation {
            duration: Motion.menusMs
            easing.type: popup.open ? Motion.easeIn : Motion.easeOut; easing.bezierCurve: Motion.curve
        }
    }
    // Hacia dónde está la barra (desde ahí sale la tarjeta y hacia ahí vuelve).
    readonly property real towardX: edge === "left" ? -1 : edge === "right" ? 1 : 0
    readonly property real towardY: edge === "top" ? -1 : edge === "bottom" ? 1 : 0

    visible: open || shown > 0.001
    grabFocus: true
    color: "transparent"
    implicitWidth: cardWidth + (horizontalBar ? 0 : gap)
    implicitHeight: card.height + (horizontalBar ? gap : 0)

    // El compositor cierra el menú con un clic afuera.
    onVisibleChanged: if (!visible && open) dismissed()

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
        opacity: popup.shown
        transform: [
            Translate {
                x: popup.towardX * (1 - popup.shown) * Motion.slide
                y: popup.towardY * (1 - popup.shown) * Motion.slide
            },
            Scale {
                // Crece desde el lado de la barra.
                origin.x: popup.towardX < 0 ? 0 : (popup.towardX > 0 ? card.width : card.width / 2)
                origin.y: popup.towardY < 0 ? 0 : (popup.towardY > 0 ? card.height : card.height / 2)
                xScale: Motion.from + (1 - Motion.from) * popup.shown
                yScale: Motion.from + (1 - Motion.from) * popup.shown
            }
        ]

        Column {
            id: column
            x: popup.pad
            y: popup.pad
            width: parent.width - 2 * popup.pad
            spacing: 8
        }

        Keys.onEscapePressed: popup.dismissed()
        focus: popup.open
    }
}
