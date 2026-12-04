// Los botones del artboard «NotifyOSD»: la ✕ redonda (28 × 28, ícono de 14 con trazo 2,4) y los
// botones de las acciones (36 de alto, radio 18, relleno 0 16; el primero lleno de primario, los demás
// transparentes con texto primario), y «Borrar todo» del centro (40 de alto). Al pasar el mouse
// brillan (`filter: brightness(1.15)`) y con el teclado muestran el anillo de foco.
import QtQuick
import "../"

Rectangle {
    id: button
    // Pixel art: al apretar se hunde 2 px (artboards `*Pixel`).
    transform: Translate { x: Style.press(area.pressed); y: Style.press(area.pressed) }

    required property var palette_
    property string icon: ""          // un ícono de IconPaths.js (la ✕: "close")
    property string imageSource: ""   // o una imagen (los botones con `action-icons`)
    property string text: ""
    property string label: text       // para lectores de pantalla
    property color fg: palette_.onSurfaceVariant
    property real fontSize: 13
    property real iconSize: 14
    property real hpad: 16
    signal clicked()

    implicitHeight: 36
    implicitWidth: text !== "" ? textItem.implicitWidth + 2 * hpad : implicitHeight
    radius: Style.r(height / 2)
    color: "transparent"
    activeFocusOnTab: true
    Accessible.role: Accessible.Button
    Accessible.name: label
    Keys.onSpacePressed: clicked()
    Keys.onReturnPressed: clicked()

    // Solo se crea lo que se usa: un Icon sin nombre (un Shape vacío) o un Image sin archivo de más
    // dejaban la ventana de las tarjetas sin dibujar en Quickshell (ADR 0017).
    Loader {
        active: button.icon !== ""
        anchors.centerIn: parent
        sourceComponent: Icon {
            name: button.icon
            size: button.iconSize
            strokeWidth: 2.4
            color: button.fg
        }
    }
    Loader {
        active: button.imageSource !== ""
        anchors.centerIn: parent
        sourceComponent: Image {
            width: 20
            height: 20
            sourceSize: Qt.size(40, 40)
            source: button.imageSource
        }
    }
    Text {
        id: textItem
        visible: button.text !== ""
        anchors.centerIn: parent
        text: button.text
        color: button.fg
        font { family: Fonts.face(button.fontSize); pixelSize: button.fontSize; weight: Fonts.weight(Font.Medium, button.fontSize); styleName: Fonts.style(Font.Medium, button.fontSize); features: Fonts.features(button.fontSize) }
    }

    // brightness(1.15): una capa blanca muy suave encima.
    Rectangle {
        anchors.fill: parent
        radius: parent.radius
        color: button.palette_.onSurface
        opacity: area.containsMouse ? 0.08 : 0
        Behavior on opacity { NumberAnimation { duration: Motion.enabled ? Motion.cap(150) : 0 } }
    }
    // `.hov:focus-visible { outline: 2px solid secondary; outline-offset: 2px }`
    Rectangle {
        visible: button.activeFocus
        anchors { fill: parent; margins: -4 }
        radius: Style.r(height / 2)
        color: "transparent"
        border.width: 2
        border.color: button.palette_.secondary
    }
    MouseArea {
        id: area
        anchors.fill: parent
        hoverEnabled: true
        cursorShape: Qt.PointingHandCursor
        onClicked: button.clicked()
    }
}
