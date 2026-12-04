// Una tarjeta de notificación en pantalla, copiada del artboard «NotifyOSD» (ADR 0017): 380 de
// ancho, radio 24, surfaceContainerHigh, relleno 14 y sombra 0 8 24 al 35 %. Arriba el cuadrado de
// color (NotificationIcon), la aplicación y «ahora», el resumen (15/500) y el cuerpo (13, interlineado
// 18) y la ✕; abajo, si hay, la barra de progreso (6 px) y los botones (a la derecha, el primero lleno).
//
// Solo dibuja y solo usa QtQuick (se prueba offscreen con tools/notify-sheet.sh). Pide cosas con
// señales y quien la usa las manda a food:
//   dismissed()        la ✕ (o un clic en la tarjeta si no tiene acción por defecto)
//   activated(key)     un botón; "default" es el clic en la tarjeta
//   hoverChanged(on)   el mouse entró o salió (mientras está encima no vence)
// El cuerpo trae el marcado simple de la especificación (<b>, <i>, <u>, <a>, <br>) y food ya lo dejó
// limpio. Los enlaces solo se abren si son http, https o mailto.
import QtQuick
import QtQuick.Effects
import "../"

Item {
    id: card
    // El panel de afuera: la ventana le pide a niri el desenfoque de lo de atrás (vidrio).
    readonly property Item blurPanel: body

    required property var item          // la notificación (docs/notifications.md)
    required property var palette_
    property var iconPath: name => ""   // NotifyClient.iconPath
    property double now: Date.now()

    signal dismissed()
    signal activated(string key)
    signal hoverChanged(bool on)

    readonly property var c: palette_
    // La acción "default" es el clic en la tarjeta: no lleva botón.
    readonly property var buttons: (item.actions || []).filter(a => a.key !== "default")
    readonly property bool hasDefault: (item.actions || []).some(a => a.key === "default")
    readonly property bool hasProgress: item.progress !== null && item.progress !== undefined
    readonly property int progress: hasProgress ? Math.max(0, Math.min(100, item.progress)) : 0

    implicitWidth: 380
    implicitHeight: column.implicitHeight + 28
    width: implicitWidth
    height: implicitHeight
    Accessible.role: Accessible.AlertMessage
    Accessible.name: (item.app || "") + ": " + (item.summary || "")

    RectangularShadow {
        visible: !Style.pixel   // en pixel art, la sombra dura (StyleShadow)
        anchors.fill: body
        radius: body.radius
        offset.y: 8
        blur: 24
        color: Qt.rgba(0, 0, 0, 0.35)
    }

    Rectangle {
        id: body
        // El borde y la sombra del estilo (`theme.style`, Style.qml).
        StyleEdge { c: card.palette_ }
        StyleShadow { c: card.palette_; fill: card.c.surfaceContainerHigh }
        anchors.fill: parent
        radius: Style.r(24)
        color: Style.pixel ? "transparent" : (card.c.surfaceContainerHigh)
    }

    // El mouse encima, aunque esté sobre un botón: una tarjeta que se está leyendo no se va.
    HoverHandler { onHoveredChanged: card.hoverChanged(hovered) }

    // Un clic en la tarjeta: la acción por defecto, o descartar si no hay.
    MouseArea {
        anchors.fill: parent
        cursorShape: Qt.PointingHandCursor
        onClicked: card.hasDefault ? card.activated("default") : card.dismissed()
    }

    Column {
        id: column
        x: 14
        y: 14
        width: parent.width - 28
        spacing: 10

        Row {
            width: parent.width
            spacing: 12

            NotificationIcon {
                item: card.item
                palette_: card.c
                iconPath: card.iconPath
                size: 40
                radius: Style.r(14)
                letterSize: 16
            }

            Column {
                width: parent.width - 40 - 28 - 2 * parent.spacing
                spacing: 2

                Row {
                    width: parent.width
                    spacing: 8
                    Text {
                        width: parent.width - when.implicitWidth - parent.spacing
                        text: card.item.app || ""
                        elide: Text.ElideRight
                        color: card.c.onSurfaceVariant
                        font { family: Fonts.family; pixelSize: 12 }
                    }
                    NotificationTime {
                        id: when
                        timeMs: card.item.time_ms || card.now
                        now: card.now
                        color: card.c.onSurfaceVariant
                    }
                }
                Text {
                    width: parent.width
                    text: card.item.summary || ""
                    textFormat: Text.PlainText
                    wrapMode: Text.Wrap
                    maximumLineCount: 3
                    elide: Text.ElideRight
                    color: card.c.onSurface
                    font { family: Fonts.family; pixelSize: 15; weight: Fonts.weight(Font.Medium); styleName: Fonts.style(Font.Medium)}
                }
                Text {
                    visible: (card.item.body || "") !== ""
                    width: parent.width
                    text: card.item.body || ""
                    textFormat: Text.StyledText
                    wrapMode: Text.Wrap
                    maximumLineCount: 6
                    elide: Text.ElideRight
                    lineHeight: 18
                    lineHeightMode: Text.FixedHeight
                    linkColor: card.c.primary
                    color: card.c.onSurfaceVariant
                    font { family: Fonts.family; pixelSize: 13 }
                    onLinkActivated: link => {
                        if (/^(https?:|mailto:)/i.test(link)) Qt.openUrlExternally(link);
                    }
                    HoverHandler { enabled: parent.hoveredLink !== ""; cursorShape: Qt.PointingHandCursor }
                }
            }

            NotificationButton {
                palette_: card.c
                width: 28
                height: 28
                icon: "close"
                label: Tr.t("notifications-close")
                onClicked: card.dismissed()
            }
        }

        // La barra de progreso (el hint `value`), por ejemplo de una descarga.
        Rectangle {
            visible: card.hasProgress
            width: parent.width
            height: Style.pixel ? 8 : 6
            radius: Style.r(3)
            color: Style.pixel ? "transparent" : card.c.surfaceContainerHighest
            clip: true
            // Pixel art: 25 bloques.
            PixelBlocks { anchors.fill: parent; count: 25; ratio: card.progress / 100; on: card.c.primary; off: card.c.surfaceContainerHighest }
            Rectangle {
                visible: !Style.pixel
                width: parent.width * card.progress / 100
                height: 6
                radius: Style.r(3)
                color: card.c.primary
                Behavior on width { NumberAnimation { duration: Motion.enabled ? Motion.cap(150) : 0 } }
            }
        }

        // Los botones, a la derecha: el primero lleno (primario), los demás de texto.
        Row {
            visible: card.buttons.length > 0
            anchors.right: parent.right
            spacing: 8
            Repeater {
                model: card.buttons
                delegate: NotificationButton {
                    required property var modelData
                    required property int index
                    // Con `action-icons` la clave es un ícono del tema; si no está, el texto.
                    readonly property string iconUrl: card.item.action_icons === true ? card.iconPath(modelData.key) : ""
                    palette_: card.c
                    height: 36
                    text: iconUrl === "" ? modelData.label : ""
                    imageSource: iconUrl
                    label: modelData.label
                    color: index === 0 ? card.c.primary : "transparent"
                    fg: index === 0 ? card.c.onPrimary : card.c.primary
                    onClicked: card.activated(modelData.key)
                }
            }
        }
    }
}
