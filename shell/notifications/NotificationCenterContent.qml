// El centro de notificaciones: lo que despliega el notch de la barra al tocar la campana (artboard
// «NotifyOSD», ADR 0017). 400 de ancho, 10 entre las partes, 4 arriba y 18 abajo:
//   «Notificaciones» (16/500) · «No molestar» (13) y el interruptor de 52 × 32;
//   el historial (HistoryCard), la más nueva arriba; «No hay notificaciones» si está vacío;
//   «Borrar todo» (40 de alto, radio 20) si hay algo.
// Si el historial no entra (la ventana de la barra mide 560), se desplaza adentro.
//
// Solo QtQuick (se prueba offscreen). Los colores son los del notch: quien lo pone (la barra) pasa
// los suyos; por defecto, los tokens del tema. Todo lo que se hace pasa por NotifyClient → `foo notify`.
import QtQuick
import "../"

Column {
    id: center

    required property var notify
    required property var palette_
    property double now: Date.now()
    property color textColor: palette_.onSurface
    property color textVariantColor: palette_.onSurfaceVariant
    property color raisedColor: palette_.surfaceContainer
    property color trackColor: palette_.surfaceContainerHighest
    property real maxListHeight: 400

    readonly property var items: notify.items || []

    width: 400
    spacing: 10
    topPadding: 4
    bottomPadding: 18

    Item {
        width: parent.width
        height: 32
        Row {
            anchors { left: parent.left; right: parent.right; leftMargin: 4; rightMargin: 4; verticalCenter: parent.verticalCenter }
            spacing: 10
            Text {
                anchors.verticalCenter: parent.verticalCenter
                width: parent.width - dndLabel.implicitWidth - dnd.width - 2 * parent.spacing
                text: Tr.t("notifications-title")
                elide: Text.ElideRight
                color: center.textColor
                font { family: Fonts.family; pixelSize: 16; weight: Fonts.weight(Font.Medium); styleName: Fonts.style(Font.Medium)}
            }
            Text {
                id: dndLabel
                anchors.verticalCenter: parent.verticalCenter
                text: Tr.t("notifications-dnd")
                color: center.textVariantColor
                font { family: Fonts.family; pixelSize: 13 }
            }
            // El interruptor de Material 3 (52 × 32, borde de 2, perilla de 16 o 24).
            Rectangle {
                id: dnd
                readonly property bool on: center.notify.dnd === true
                anchors.verticalCenter: parent.verticalCenter
                width: 52
                height: 32
                radius: Style.r(16)
                color: on ? center.palette_.primary : center.trackColor
                border.width: 2
                border.color: on ? center.palette_.primary : center.palette_.outline
                activeFocusOnTab: true
                Accessible.role: Accessible.CheckBox
                Accessible.checkable: true
                Accessible.checked: on
                Accessible.name: Tr.t("notifications-dnd")
                Keys.onSpacePressed: center.notify.toggleDnd()
                Rectangle {
                    readonly property real knob: dnd.on ? 24 : 16
                    width: knob
                    height: knob
                    radius: Style.r(12)
                    anchors.verticalCenter: parent.verticalCenter
                    x: dnd.on ? dnd.width - 5 - knob : 5
                    color: dnd.on ? center.palette_.onPrimary : center.palette_.outline
                }
                Rectangle {
                    visible: dnd.activeFocus
                    anchors { fill: parent; margins: -4 }
                    radius: Style.r(height / 2)
                    color: "transparent"
                    border.width: 2
                    border.color: center.palette_.secondary
                }
                MouseArea { anchors.fill: parent; cursorShape: Qt.PointingHandCursor; onClicked: center.notify.toggleDnd() }
            }
        }
    }

    Flickable {
        id: scroller
        visible: center.items.length > 0
        width: parent.width
        height: Math.min(list.implicitHeight, center.maxListHeight)
        contentHeight: list.implicitHeight
        clip: list.implicitHeight > center.maxListHeight
        interactive: list.implicitHeight > center.maxListHeight
        boundsBehavior: Flickable.StopAtBounds

        Column {
            id: list
            width: scroller.width
            spacing: 10
            Repeater {
                model: center.items
                delegate: HistoryCard {
                    required property var modelData
                    width: list.width
                    item: modelData
                    palette_: center.palette_
                    iconPath: center.notify.iconPath
                    now: center.now
                    color: center.raisedColor
                    textColor: center.textColor
                    textVariantColor: center.textVariantColor
                    onDismissed: center.notify.dismiss(item.id)
                    onActivated: key => center.notify.invoke(item.id, key)
                }
            }
        }
    }

    // `<p style="margin: 16px 0">`: 16 más arriba y más abajo que el resto.
    Text {
        visible: center.items.length === 0
        width: parent.width
        topPadding: 16
        bottomPadding: 16
        horizontalAlignment: Text.AlignHCenter
        text: Tr.t("notifications-center-empty")
        color: center.textVariantColor
        font { family: Fonts.family; pixelSize: 14 }
    }

    NotificationButton {
        visible: center.items.length > 0
        width: parent.width
        height: 40
        palette_: center.palette_
        color: center.raisedColor
        fg: center.textColor
        fontSize: 14
        text: Tr.t("notifications-clear-all")
        onClicked: center.notify.clear()
    }
}
