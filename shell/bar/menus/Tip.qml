// Cartelito de una línea pegado a un elemento de la barra (por ejemplo el nombre completo de un
// workspace recortado). No toma el foco ni cierra otros menús: existe solo mientras se lo necesita.
import QtQuick
import Quickshell
import "../../"

PopupWindow {
    id: tip

    required property Item target
    required property string edge        // borde de la barra: bottom, top, left o right
    required property string text
    required property var palette_

    readonly property bool horizontalBar: edge === "bottom" || edge === "top"
    readonly property int gap: 6
    readonly property int cardWidth: label.implicitWidth + 20

    anchor.item: target
    anchor.edges: edge === "bottom" ? Edges.Top : edge === "top" ? Edges.Bottom
        : edge === "left" ? Edges.Right : Edges.Left
    anchor.gravity: anchor.edges
    anchor.adjustment: PopupAdjustment.Slide | PopupAdjustment.Flip

    visible: true
    color: "transparent"
    implicitWidth: cardWidth + (horizontalBar ? 0 : gap)
    implicitHeight: 28 + (horizontalBar ? gap : 0)

    Rectangle {
        x: tip.edge === "left" ? tip.gap : 0
        y: tip.edge === "top" ? tip.gap : 0
        width: tip.cardWidth
        height: 28
        radius: Style.r(8)
        color: tip.palette_.base
        border.width: 1
        border.color: tip.palette_.surface

        Text {
            id: label
            anchors.centerIn: parent
            text: tip.text
            color: tip.palette_.text
            font { family: Fonts.family; pixelSize: 12 }
        }
    }
}
