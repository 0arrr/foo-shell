// Una tarjeta de notificación: ícono o imagen, aplicación, resumen, cuerpo y botones.
//
// Solo dibuja. Pide cosas con señales y quien la usa (NotificationPopups) las manda a food:
//   dismissed()        el usuario la cerró (la ✕, o un clic si no tiene acción por defecto)
//   activated(key)     el usuario apretó un botón; "default" es el clic en la tarjeta
//   hoverChanged(on)   el mouse entró o salió de la tarjeta (mientras está encima no vence)
// El cuerpo trae el marcado simple de la especificación (<b>, <i>, <u>, <a>, <br>) y food ya lo
// dejó limpio: nunca llegan imágenes. Los enlaces solo se abren si son http, https o mailto.
import QtQuick
import Quickshell
import "../"

Rectangle {
    id: card

    required property var item          // la notificación (docs/protocolo-food.md)
    required property var palette_

    // Un texto corto junto al nombre de la aplicación (por ejemplo «hace 5 min» en el historial).
    property string meta: ""

    signal dismissed()
    signal activated(string key)
    signal hoverChanged(bool on)

    readonly property bool critical: item.urgency === "critical"
    // La acción "default" es el clic en la tarjeta: no lleva botón.
    readonly property var buttons: (item.actions || []).filter(a => a.key !== "default")
    readonly property bool hasDefault: (item.actions || []).some(a => a.key === "default")

    readonly property bool hasProgress: item.progress !== null && item.progress !== undefined
    readonly property int progress: hasProgress ? Math.max(0, Math.min(100, item.progress)) : 0
    // Con `action-icons`, la clave de cada botón es un nombre de ícono: se dibuja el ícono (y el
    // texto queda como ayuda). Si el tema no lo tiene, se usa el texto.
    function actionIcon(key) {
        if (item.action_icons !== true) return "";
        const path = Quickshell.iconPath(key, true);
        return path ? path : "";
    }

    width: 380
    height: content.implicitHeight + 24
    radius: 14
    color: palette_.base
    border.width: critical ? 2 : 1
    border.color: critical ? palette_.danger : palette_.surface
    opacity: item.urgency === "low" ? 0.92 : 1

    // El mouse encima, aunque esté sobre un botón: una tarjeta que se está leyendo no se va.
    HoverHandler {
        id: hover
        onHoveredChanged: card.hoverChanged(hovered)
    }

    // Un clic en la tarjeta: la acción por defecto, o descartar si no hay.
    MouseArea {
        anchors.fill: parent
        hoverEnabled: true
        cursorShape: Qt.PointingHandCursor
        onClicked: card.hasDefault ? card.activated("default") : card.dismissed()
    }

    // El ícono: la imagen de la notificación (un avatar, una carátula) si la hay; si no, el ícono
    // de la aplicación (un nombre del tema o una ruta).
    function iconSource() {
        if (item.image) return "file://" + item.image;
        const icon = item.icon || "";
        if (icon.startsWith("/")) return "file://" + icon;
        return Quickshell.iconPath(icon || "dialog-information", "dialog-information");
    }

    Row {
        id: content
        x: 12
        y: 12
        width: parent.width - 24
        spacing: 12

        Image {
            id: icon
            width: 44
            height: 44
            sourceSize: Qt.size(88, 88)
            fillMode: Image.PreserveAspectFit
            asynchronous: true
            source: card.iconSource()
        }

        Column {
            width: parent.width - icon.width - parent.spacing
            spacing: 4

            Row {
                width: parent.width
                Text {
                    width: parent.width - closeButton.width
                    text: card.item.app + (card.meta !== "" ? " · " + card.meta : "")
                    elide: Text.ElideRight
                    color: card.palette_.dim
                    font { family: Fonts.family; pixelSize: 11 }
                }
                Text {
                    id: closeButton
                    text: "✕"
                    color: closeArea.containsMouse ? card.palette_.danger : card.palette_.dim
                    font { family: Fonts.family; pixelSize: 13 }
                    MouseArea {
                        id: closeArea
                        anchors { fill: parent; margins: -6 }
                        hoverEnabled: true
                        cursorShape: Qt.PointingHandCursor
                        onClicked: card.dismissed()
                    }
                }
            }

            Text {
                width: parent.width
                text: card.item.summary
                textFormat: Text.PlainText
                wrapMode: Text.WordWrap
                maximumLineCount: 2
                elide: Text.ElideRight
                color: card.palette_.text
                font { family: Fonts.family; pixelSize: 13; bold: true }
            }

            Text {
                visible: card.item.body !== ""
                width: parent.width
                text: card.item.body
                textFormat: Text.StyledText
                wrapMode: Text.WordWrap
                maximumLineCount: 4
                elide: Text.ElideRight
                linkColor: card.palette_.accent
                color: card.palette_.text
                font { family: Fonts.family; pixelSize: 12 }
                onLinkActivated: link => Qt.openUrlExternally(link)
            }

            // La barra de progreso (el hint `value`), por ejemplo de una copia o una descarga.
            Item {
                visible: card.hasProgress
                width: parent.width
                height: 14
                Rectangle {
                    id: progressTrack
                    anchors { left: parent.left; right: percent.left; rightMargin: 8; verticalCenter: parent.verticalCenter }
                    height: 6
                    radius: 3
                    color: card.palette_.surface
                    Rectangle {
                        width: progressTrack.width * (card.progress / 100)
                        height: parent.height
                        radius: 3
                        color: card.critical ? card.palette_.danger : card.palette_.accent
                        Behavior on width { NumberAnimation { duration: 150 } }
                    }
                }
                Text {
                    id: percent
                    anchors { right: parent.right; verticalCenter: parent.verticalCenter }
                    text: card.progress + "%"
                    color: card.palette_.dim
                    font { family: Fonts.family; pixelSize: 11 }
                }
            }

            Flow {
                visible: card.buttons.length > 0
                width: parent.width
                spacing: 6
                Repeater {
                    model: card.buttons
                    delegate: Rectangle {
                        required property var modelData
                        readonly property string iconPath: card.actionIcon(modelData.key)
                        width: iconPath !== "" ? 34 : label.implicitWidth + 20
                        height: iconPath !== "" ? 30 : 26
                        radius: 8
                        color: buttonArea.containsMouse ? card.palette_.accent : card.palette_.surface
                        Image {
                            visible: parent.iconPath !== ""
                            anchors.centerIn: parent
                            width: 20
                            height: 20
                            sourceSize: Qt.size(40, 40)
                            source: parent.iconPath
                        }
                        Text {
                            id: label
                            visible: parent.iconPath === ""
                            anchors.centerIn: parent
                            text: modelData.label
                            color: buttonArea.containsMouse ? card.palette_.base : card.palette_.text
                            font { family: Fonts.family; pixelSize: 12 }
                        }
                        MouseArea {
                            id: buttonArea
                            anchors.fill: parent
                            hoverEnabled: true
                            cursorShape: Qt.PointingHandCursor
                            onClicked: card.activated(modelData.key)
                        }
                    }
                }
            }
        }
    }
}
