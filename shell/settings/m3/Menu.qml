// El menú de Material 3 que abren los desplegables: surfaceContainer, radio 4, sombra, opciones de 48
// (14) y la elegida en secondaryContainer. Se dibuja sobre la ventana (`Overlay`), debajo del control.
import QtQuick
import QtQuick.Controls.Basic as QQC
import "../../"

QQC.Popup {
    id: root
    property var c: ({})
    property var a: ({})
    property Item anchorItem
    property var options: []
    property var current
    signal picked(var value)

    parent: anchorItem
    y: anchorItem ? anchorItem.height + 4 : 0
    x: anchorItem ? anchorItem.width - width : 0
    width: Math.max(anchorItem ? anchorItem.width : 0, 200)
    padding: 0
    topPadding: 8
    bottomPadding: 8
    modal: false
    focus: true
    closePolicy: QQC.Popup.CloseOnEscape | QQC.Popup.CloseOnPressOutside

    background: Rectangle {
        radius: Style.r(4)
        color: root.c.card
        border.width: 0
        layer.enabled: true
    }

    contentItem: Column {
        Repeater {
            model: root.options
            Control {
                id: item
                required property var modelData
                required property int index
                c: root.c
                width: root.width
                height: 48
                accessibleName: modelData.label
                focus: index === 0
                onClicked: { root.picked(modelData.value); root.close(); }
                Keys.onUpPressed: if (index > 0) nextItemInFocusChain(false).forceActiveFocus()
                Keys.onDownPressed: if (index < root.options.length - 1) nextItemInFocusChain(true).forceActiveFocus()
                Rectangle {
                    anchors.fill: parent
                    color: item.modelData.value === root.current ? root.a.sc
                        : (item.hovered ? Qt.rgba(1, 1, 1, 0.08) : "transparent")
                }
                Label {
                    anchors.left: parent.left
                    anchors.leftMargin: 16
                    anchors.verticalCenter: parent.verticalCenter
                    text: item.modelData.label
                    size: 14
                    color: item.modelData.value === root.current ? root.a.osc : root.c.onSurface
                }
            }
        }
    }
}
