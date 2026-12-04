// Una notificación del historial, en el centro de notificaciones (artboard «NotifyOSD»): radio 16,
// surfaceContainer, relleno 12; el cuadrado de 36 con radio 12, la aplicación y hace cuánto (12), el
// resumen (14/500), el cuerpo (13) y la ✕ para descartarla. Un clic en ella hace su acción por
// defecto, si tiene. Solo QtQuick.
import QtQuick
import "../"

Rectangle {
    id: card

    required property var item
    required property var palette_
    property var iconPath: name => ""
    property double now: Date.now()
    property color textColor: palette_.onSurface
    property color textVariantColor: palette_.onSurfaceVariant

    signal dismissed()
    signal activated(string key)

    readonly property bool hasDefault: (item.actions || []).some(a => a.key === "default")

    implicitHeight: Math.max(36, texts.implicitHeight) + 24
    radius: Style.r(16)
    color: palette_.surfaceContainer
    Accessible.role: Accessible.ListItem
    Accessible.name: (item.app || "") + ": " + (item.summary || "")

    MouseArea {
        anchors.fill: parent
        enabled: card.hasDefault
        cursorShape: Qt.PointingHandCursor
        onClicked: card.activated("default")
    }

    NotificationIcon {
        id: icon
        x: 12
        y: 12
        item: card.item
        palette_: card.palette_
        iconPath: card.iconPath
        size: 36
        radius: Style.r(12)
        letterSize: 15
    }

    Column {
        id: texts
        x: 12 + 36 + 12
        y: 12
        width: card.width - x - 12 - 28 - 12
        spacing: 2
        Row {
            width: parent.width
            spacing: 8
            Text {
                width: parent.width - when.implicitWidth - parent.spacing
                text: card.item.app || ""
                elide: Text.ElideRight
                color: card.textVariantColor
                font { family: Fonts.family; pixelSize: 12 }
            }
            NotificationTime {
                id: when
                timeMs: card.item.time_ms || card.now
                now: card.now
                color: card.textVariantColor
            }
        }
        Text {
            width: parent.width
            text: card.item.summary || ""
            textFormat: Text.PlainText
            wrapMode: Text.Wrap
            maximumLineCount: 2
            elide: Text.ElideRight
            color: card.textColor
            font { family: Fonts.family; pixelSize: 14; weight: Fonts.weight(Font.Medium); styleName: Fonts.style(Font.Medium)}
        }
        Text {
            visible: (card.item.body || "") !== ""
            width: parent.width
            text: card.item.body || ""
            textFormat: Text.StyledText
            wrapMode: Text.Wrap
            maximumLineCount: 3
            elide: Text.ElideRight
            linkColor: card.palette_.primary
            color: card.textVariantColor
            font { family: Fonts.family; pixelSize: 13 }
            onLinkActivated: link => {
                if (/^(https?:|mailto:)/i.test(link)) Qt.openUrlExternally(link);
            }
        }
    }

    NotificationButton {
        x: card.width - 12 - width
        y: 12
        width: 28
        height: 28
        palette_: card.palette_
        icon: "close"
        fg: card.textVariantColor
        label: Tr.t("notifications-dismiss")
        onClicked: card.dismissed()
    }
}
