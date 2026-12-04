// La campana de la barra (artboard «NotifyOSD»): una cápsula de 32 de alto con la campana de 16 (trazo
// 2,2; tachada con «no molestar») y, si hay notificaciones guardadas y el centro está cerrado, el
// contador rojo (18 de alto, error / onError, 11 negrita). Con el centro abierto se pinta de
// secondaryContainer. Un clic avisa (`clicked`): quien la pone abre o cierra el centro.
// `compact` (la barra a un costado): redonda, y el contador pasa a ser un punto rojo en la esquina.
// Solo QtQuick (la usa TopBarContent, que se prueba offscreen).
import QtQuick
import "../"

Rectangle {
    id: bell

    required property var notify
    required property var palette_
    property bool open: false
    property bool compact: false
    property color pillColor: palette_.surfaceContainerHigh
    signal clicked()

    readonly property int count: (notify.items || []).length
    readonly property bool hasCount: count > 0 && !open

    implicitHeight: 32
    implicitWidth: compact ? height : row.implicitWidth + 24
    radius: Style.r(16)
    color: open ? palette_.secondaryContainer : pillColor
    activeFocusOnTab: true
    Accessible.role: Accessible.Button
    Accessible.name: Tr.t("notifications-title")
    Keys.onSpacePressed: clicked()
    Keys.onReturnPressed: clicked()

    Row {
        id: row
        anchors.centerIn: parent
        spacing: 6
        Icon {
            anchors.verticalCenter: parent.verticalCenter
            name: bell.notify.dnd ? "bell-off" : "bell"
            size: 16
            strokeWidth: 2.2
            color: bell.open ? bell.palette_.onSecondaryContainer : bell.palette_.onSurface
        }
        Rectangle {
            visible: bell.hasCount && !bell.compact
            anchors.verticalCenter: parent.verticalCenter
            height: 18
            width: Math.max(18, countText.implicitWidth + 10)
            radius: Style.r(9)
            color: bell.palette_.error
            Text {
                id: countText
                anchors.centerIn: parent
                text: String(bell.count)
                color: bell.palette_.onError
                font { family: Fonts.family; pixelSize: 11; weight: Fonts.weight(Font.Bold); styleName: Fonts.style(Font.Bold)}
            }
        }
    }

    // Compacta: hay notificaciones guardadas.
    Rectangle {
        visible: bell.hasCount && bell.compact
        x: parent.width - width - 5
        y: 5
        width: 8; height: 8; radius: Style.r(4)
        color: bell.palette_.error
    }

    Rectangle {
        anchors.fill: parent
        radius: parent.radius
        color: bell.palette_.onSurface
        opacity: area.containsMouse ? 0.08 : 0
        Behavior on opacity { NumberAnimation { duration: Motion.enabled ? Motion.cap(150) : 0 } }
    }
    Rectangle {
        visible: bell.activeFocus
        anchors { fill: parent; margins: -4 }
        radius: Style.r(height / 2)
        color: "transparent"
        border.width: 2
        border.color: bell.palette_.secondary
    }
    MouseArea {
        id: area
        anchors.fill: parent
        hoverEnabled: true
        cursorShape: Qt.PointingHandCursor
        onClicked: bell.clicked()
    }
}
