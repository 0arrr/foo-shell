// La bandeja del sistema: un ícono por aplicación que se queda abierta (Discord, Steam, un
// cliente de sincronización...), con el protocolo StatusNotifierItem.
//
// Clic izquierdo: la acción principal de la aplicación (abrir su ventana). Clic derecho: su menú.
// Clic del medio: la acción secundaria. Rueda: la que la aplicación le dé (volumen, por ejemplo).
// Los que la aplicación marca como pasivos no se muestran; los que piden atención llevan un punto.
//
// A diferencia del resto de la UI, esto **no pasa por `food` ni por `foo`**: la bandeja es un
// anfitrión de D-Bus con menús vivos que Quickshell ya implementa entero (ver
// docs/adr/0022-bandeja-del-system.md).
import QtQuick
import Quickshell
import Quickshell.Services.SystemTray
import "../bar/menus"
import "../"

Item {
    id: root

    required property var palette_   // colores de la barra
    required property string edge    // borde de la barra: bottom, top, left o right
    property bool vertical: false
    // Medidas: las de la barra de antes por defecto; la del diseño usa botones de 28 con íconos de 16.
    property int itemSize: 24
    property int glyphSize: 18
    property real itemRadius: Style.r(8)
    property int gap: 4

    // Lo que se muestra: todo menos lo pasivo.
    readonly property var shown: SystemTray.items.values.filter(i => i.status !== Status.Passive)

    visible: shown.length > 0
    implicitWidth: vertical ? itemSize : row.implicitWidth
    implicitHeight: vertical ? column.implicitHeight : itemSize

    component TrayIcon: Item {
        id: icon
        required property var modelData

        width: root.itemSize
        height: root.itemSize

        property bool menuOpen: false
        property bool hovered: false

        Rectangle {
            anchors.fill: parent
            radius: root.itemRadius
            color: root.palette_.surface
            opacity: icon.hovered ? 0.8 : 0
        }

        Image {
            anchors.centerIn: parent
            width: root.glyphSize
            height: root.glyphSize
            sourceSize: Qt.size(36, 36)
            fillMode: Image.PreserveAspectFit
            asynchronous: true
            source: icon.modelData.icon
        }

        // La aplicación pide atención.
        Rectangle {
            visible: icon.modelData.status === Status.NeedsAttention
            anchors { top: parent.top; right: parent.right; topMargin: 1; rightMargin: 1 }
            width: 8
            height: 8
            radius: Style.r(4)
            color: root.palette_.accent
            border.width: 1
            border.color: root.palette_.base
        }

        MouseArea {
            anchors.fill: parent
            hoverEnabled: true
            acceptedButtons: Qt.LeftButton | Qt.RightButton | Qt.MiddleButton
            cursorShape: Qt.PointingHandCursor
            onEntered: icon.hovered = true
            onExited: icon.hovered = false
            onClicked: mouse => {
                const item = icon.modelData;
                if (mouse.button === Qt.MiddleButton) {
                    item.secondaryActivate();
                } else if (mouse.button === Qt.RightButton || item.onlyMenu) {
                    // Sin menú que mostrar, el clic derecho hace la acción principal.
                    if (item.hasMenu) icon.menuOpen = !icon.menuOpen;
                    else item.activate();
                } else {
                    item.activate();
                }
            }
            onWheel: wheel => {
                if (wheel.angleDelta.y !== 0) icon.modelData.scroll(wheel.angleDelta.y, false);
                if (wheel.angleDelta.x !== 0) icon.modelData.scroll(wheel.angleDelta.x, true);
            }
        }

        // Los menús y el cartelito se crean solo para el ícono que los usa.
        LazyLoader {
            active: icon.modelData.hasMenu
            TrayMenu {
                anchorItem: icon
                edge: root.edge
                palette_: root.palette_
                trayItem: icon.modelData
                open: icon.menuOpen
                onDismissed: icon.menuOpen = false
            }
        }
        LazyLoader {
            active: icon.hovered && !icon.menuOpen
            Tip {
                target: icon
                edge: root.edge
                palette_: root.palette_
                text: icon.modelData.tooltipTitle || icon.modelData.title || icon.modelData.id
            }
        }
    }

    Row {
        id: row
        visible: !root.vertical
        spacing: root.gap
        Repeater {
            model: root.vertical ? [] : root.shown
            delegate: TrayIcon {}
        }
    }

    Column {
        id: column
        visible: root.vertical
        spacing: root.gap
        Repeater {
            model: root.vertical ? root.shown : []
            delegate: TrayIcon {}
        }
    }
}
