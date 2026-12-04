// El dock del artboard «Dock, capturas y bloqueo» (DockShotLock.dc.html), sin Quickshell: la barra
// redondeada con un ícono por aplicación (fijadas, una línea y las abiertas que no están fijadas), el
// puntito de abajo (ancho si tiene varias ventanas, del color primario si es la enfocada), el ícono que
// sube y crece al pasar el mouse y el nombre arriba (el `title` del diseño).
//
// La dibuja Dock.qml dentro de su ventana y la hoja de pruebas (dock-sheet.qml) sola. Solo dibuja:
// los íconos salen de `foo dock` (food) y el clic lo resuelve quien la usa (`activated`).
import QtQuick
import QtQuick.Effects
import "../"

Item {
    id: root
    // El panel de afuera: la ventana le pide a niri el desenfoque de lo de atrás (vidrio).
    readonly property Item blurPanel: barRect

    // Los colores del tema (`Theme.colors`).
    required property var palette_
    // Los íconos (`foo dock --json`): { id, name, icon, pinned, launchable, windows, focused }. La hoja
    // de pruebas agrega `letter`, `tint` y `fg` para dibujar las letras de colores del artboard.
    property var items: []
    // El lado de cada ícono (`dock.size`; 48 en el diseño).
    property int size: 48
    // De nombre de ícono a URL de imagen ("" si no hay: se dibuja la inicial).
    property var iconSource: name => ""
    // Para la hoja de pruebas: forzar el mouse sobre un ícono.
    property int forcedHover: -1

    signal activated(var item)
    // El menú del clic derecho: fijar o sacar del dock, y abrir otra ventana.
    signal pinToggled(var item)
    signal launchNew(var item)

    // El ícono con el menú abierto (-1: cerrado) y dónde va.
    property int menuIndex: -1
    property Item menuAnchor: null
    readonly property var menuItem: menuIndex >= 0 ? items[menuIndex] : null
    // El menú, para la máscara de entrada de la ventana.
    readonly property Item menu: contextMenu
    // Abrir el menú de un ícono por su número (la hoja de pruebas).
    function openMenuFor(index) {
        const s = slots.itemAt(index);
        if (s) openMenu(index, s.children[1]);
    }
    function openMenu(index, anchor) {
        if (menuIndex === index) { menuIndex = -1; return; }
        menuAnchor = anchor;
        menuIndex = index;
    }

    readonly property var c: palette_
    readonly property int hovered: forcedHover >= 0 ? forcedHover : mouseIndex
    property int mouseIndex: -1
    // La línea va entre las fijadas y las demás (en el diseño, antes de la séptima).
    readonly property int separatorBefore: {
        const first = items.findIndex(i => !i.pinned);
        return first > 0 ? first : -1;
    }
    // El rectángulo de la barra, para la máscara de entrada de la ventana.
    readonly property Item bar: barRect

    implicitWidth: barRect.width
    implicitHeight: barRect.height

    function tooltip(item) {
        const n = (item.windows || []).length;
        if (n > 1) return Tr.t("dock-item-windows", { name: item.name, count: n });
        if (n === 1) return Tr.t("dock-item-open", { name: item.name });
        return item.name;
    }

    // La sombra del diseño: 0 8px 24px rgba(0,0,0,.35).
    RectangularShadow {
        anchors.fill: barRect
        // En pixel art, la sombra dura (StyleShadow).
        visible: barRect.visible && !Style.pixel
        radius: barRect.radius
        offset.y: 8
        blur: 24
        color: Qt.rgba(0, 0, 0, 0.35)
    }
    Rectangle {
        id: barRect
        // El borde y la sombra del estilo (`theme.style`, Style.qml).
        StyleEdge { c: root.palette_ }
        StyleShadow { c: root.palette_; fill: root.c.surfaceContainerHigh }
        anchors.bottom: parent.bottom
        anchors.horizontalCenter: parent.horizontalCenter
        width: row.width + 20
        height: row.height + 16
        radius: Style.r(24)
        color: Style.pixel ? "transparent" : (root.c.surfaceContainerHigh)
    }

    Row {
        id: row
        anchors.bottom: barRect.bottom
        anchors.bottomMargin: 8
        anchors.horizontalCenter: barRect.horizontalCenter
        spacing: 6

        Repeater {
            id: slots
            model: root.items

            Row {
                id: slot
                required property var modelData
                required property int index
                spacing: 6

                // La línea entre las fijadas y las demás: 1 × 36, margen 0 6 8.
                Item {
                    visible: slot.index === root.separatorBefore
                    width: 13
                    height: root.size + 8
                    Rectangle {
                        x: 6
                        width: 1
                        height: 36
                        anchors.bottom: parent.bottom
                        anchors.bottomMargin: 8
                        color: root.c.outlineVariant
                    }
                }

                FocusScope {
                    id: button
                    readonly property var item: slot.modelData
                    readonly property int windows: (item.windows || []).length
                    readonly property bool lifted: root.hovered === slot.index && root.menuIndex < 0
                    width: root.size + 4
                    height: root.size + 8
                    activeFocusOnTab: true
                    Accessible.role: Accessible.Button
                    Accessible.name: root.tooltip(item)
                    Keys.onReturnPressed: root.activated(item)
                    Keys.onSpacePressed: root.activated(item)

                    // translateY(-6px) scale(1.18), 180 ms con la curva del diseño.
                    property real lift: lifted ? 1 : 0
                    Behavior on lift {
                        NumberAnimation {
                            duration: Motion.enabled ? Motion.ms(180) : 0
                            easing.type: Easing.BezierSpline
                            easing.bezierCurve: Motion.emphasized
                        }
                    }

                    Item {
                        id: face
                        anchors.fill: parent
                        transformOrigin: Item.Center
                        scale: 1 + 0.18 * button.lift
                        transform: Translate { y: -6 * button.lift }

                        Rectangle {
                            id: tile
                            width: root.size
                            height: root.size
                            anchors.horizontalCenter: parent.horizontalCenter
                            radius: Style.r(root.size / 3)
                            readonly property string url: button.item.icon ? root.iconSource(button.item.icon) : ""
                            color: icon.status === Image.Ready ? "transparent"
                                : (button.item.tint || root.c.secondaryContainer)
                            Text {
                                anchors.centerIn: parent
                                visible: icon.status !== Image.Ready
                                text: button.item.letter || (button.item.name || "?").charAt(0).toUpperCase()
                                color: button.item.fg || root.c.onSecondaryContainer
                                font.family: Fonts.face(Math.round(root.size * 20 / 48))
                                font.pixelSize: Math.round(root.size * 20 / 48)
                                font.weight: Fonts.weight(Font.DemiBold, Math.round(root.size * 20 / 48)); font.styleName: Fonts.style(Font.DemiBold, Math.round(root.size * 20 / 48))
                                font.features: Fonts.features(Math.round(root.size * 20 / 48))
                            }
                            Image {
                                id: icon
                                anchors.fill: parent
                                source: tile.url
                                sourceSize: Qt.size(root.size * 2, root.size * 2)
                                fillMode: Image.PreserveAspectFit
                                smooth: true
                                mipmap: true
                                asynchronous: true
                            }
                        }

                        // El puntito: 6 de ancho con una ventana, 14 con varias; transparente si no hay.
                        Rectangle {
                            anchors.top: tile.bottom
                            anchors.topMargin: 4
                            anchors.horizontalCenter: parent.horizontalCenter
                            width: button.windows > 1 ? 14 : 6
                            height: 4
                            radius: Style.r(2)
                            color: button.windows === 0 ? "transparent"
                                : (button.item.focused ? root.c.primary : root.c.onSurfaceVariant)
                        }
                    }

                    // El anillo de foco del diseño: 2 px de secondary, separado 2 px.
                    Rectangle {
                        visible: button.activeFocus
                        anchors.fill: parent
                        anchors.margins: -4
                        radius: Style.r(4)
                        color: "transparent"
                        border.width: Style.focusWidth
                        border.color: Style.focusColor(root.c)
                    }

                    MouseArea {
                        anchors.fill: parent
                        hoverEnabled: true
                        acceptedButtons: Qt.LeftButton | Qt.RightButton
                        cursorShape: Qt.PointingHandCursor
                        onEntered: root.mouseIndex = slot.index
                        onExited: if (root.mouseIndex === slot.index) root.mouseIndex = -1
                        onClicked: mouse => {
                            if (mouse.button === Qt.RightButton) { root.openMenu(slot.index, button); return; }
                            root.menuIndex = -1;
                            root.activated(button.item);
                        }
                    }
                    Keys.onMenuPressed: root.openMenu(slot.index, button)

                    // El nombre (el `title` del diseño): un globo de Material 3 arriba del ícono.
                    Rectangle {
                        id: tip
                        visible: button.lifted
                        z: 10
                        anchors.bottom: parent.top
                        anchors.bottomMargin: 14
                        anchors.horizontalCenter: parent.horizontalCenter
                        width: tipText.implicitWidth + 16
                        height: 24
                        radius: Style.r(4)
                        color: root.c.inverseSurface
                        Text {
                            id: tipText
                            anchors.centerIn: parent
                            text: root.tooltip(button.item)
                            color: root.c.inverseOnSurface
                            font.family: Fonts.family
                            font.pixelSize: 12
                        }
                    }
                }
            }
        }
    }

    // El menú del clic derecho, arriba del ícono (14 px, como el nombre). Se cierra al elegir, con
    // otro clic en el dock o cuando el mouse se va del dock y del menú.
    ContextMenu {
        id: contextMenu
        z: 20
        visible: root.menuItem !== null
        palette_: root.palette_
        options: {
            const it = root.menuItem;
            if (!it) return [];
            const list = [{ label: it.pinned ? Tr.t("dock-menu-unpin") : Tr.t("dock-menu-pin") }];
            if (it.launchable && (it.windows || []).length > 0) list.push({ label: Tr.t("dock-menu-new-window") });
            return list;
        }
        x: {
            if (!root.menuAnchor) return 0;
            const p = root.menuAnchor.mapToItem(root, root.menuAnchor.width / 2, 0);
            return Math.round(Math.max(0, Math.min(root.width - width, p.x - width / 2)));
        }
        y: root.menuAnchor ? Math.round(root.menuAnchor.mapToItem(root, 0, 0).y - height - 14) : 0
        onPicked: index => {
            const it = root.menuItem;
            root.menuIndex = -1;
            if (!it) return;
            if (index === 0) root.pinToggled(it);
            else root.launchNew(it);
        }
    }
    HoverHandler { id: dockHover }
    Timer {
        interval: 700
        running: root.menuIndex >= 0 && !dockHover.hovered && !contextMenu.hovered
        onTriggered: root.menuIndex = -1
    }
}
