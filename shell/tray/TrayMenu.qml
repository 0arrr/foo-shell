// El menú de un ícono de la bandeja. Lo arma la aplicación (protocolo dbusmenu) y acá solo se
// dibuja: entradas, separadores, casillas y selectores, entradas apagadas y submenús (se entra a uno
// con un clic y se vuelve con «Atrás»). Un clic en una entrada común la ejecuta y cierra el menú.
import QtQuick
import Quickshell
import "../bar/menus"
import "../"

MenuPopup {
    id: menu

    required property var trayItem   // el SystemTrayItem
    cardWidth: 260

    // Los submenús abiertos, de afuera hacia adentro. Vacío: el menú principal.
    property var stack: []
    readonly property var current: stack.length > 0 ? stack[stack.length - 1] : trayItem.menu

    onOpenChanged: if (!open) stack = []

    QsMenuOpener {
        id: opener
        menu: menu.current
    }
    readonly property var entries: opener.children && opener.children.values ? opener.children.values : []

    function glyph(entry) {
        // Casillas y selectores: Material Design (checkbox y radio, marcados o no).
        const checked = entry.checkState === Qt.Checked;
        if (entry.buttonType === QsMenuButtonType.CheckBox)
            return String.fromCodePoint(checked ? 0xF0132 : 0xF0131);
        if (entry.buttonType === QsMenuButtonType.RadioButton)
            return String.fromCodePoint(checked ? 0xF0E1E : 0xF0E1D);
        return "";
    }

    MenuRow {
        visible: menu.stack.length > 0
        palette_: menu.palette_
        glyph: String.fromCodePoint(0xF004D)
        label: Tr.t("common-back")
        onClicked: menu.stack = menu.stack.slice(0, -1)
    }

    ListView {
        id: list
        width: parent.width
        height: Math.min(contentHeight, 420)
        clip: true
        spacing: 2
        model: menu.entries

        delegate: Item {
            id: entry
            required property var modelData
            readonly property bool separator: modelData.isSeparator === true
            width: list.width
            height: separator ? 9 : 32

            Rectangle {
                visible: entry.separator
                anchors { left: parent.left; right: parent.right; verticalCenter: parent.verticalCenter; margins: 6 }
                height: 1
                color: menu.palette_.surface
            }

            Rectangle {
                visible: !entry.separator
                anchors.fill: parent
                radius: 8
                color: area.containsMouse && entry.modelData.enabled ? menu.palette_.surface : "transparent"

                // Casilla o selector; si no hay, el ícono que mande la aplicación.
                Text {
                    id: mark
                    anchors { left: parent.left; leftMargin: 8; verticalCenter: parent.verticalCenter }
                    width: 18
                    horizontalAlignment: Text.AlignHCenter
                    visible: text !== ""
                    text: entry.separator ? "" : menu.glyph(entry.modelData)
                    color: entry.modelData.enabled ? menu.palette_.accent : menu.palette_.dim
                    font { family: "Symbols Nerd Font"; pixelSize: 15 }
                }
                Image {
                    anchors { left: parent.left; leftMargin: 8; verticalCenter: parent.verticalCenter }
                    width: 16
                    height: 16
                    visible: !mark.visible && source !== ""
                    sourceSize: Qt.size(32, 32)
                    fillMode: Image.PreserveAspectFit
                    asynchronous: true
                    source: entry.separator ? "" : (entry.modelData.icon || "")
                }

                Text {
                    anchors {
                        left: parent.left; leftMargin: 34
                        right: arrow.left; rightMargin: 6
                        verticalCenter: parent.verticalCenter
                    }
                    // Los atajos de teclado que marca la aplicación con `_` no se muestran.
                    text: entry.separator ? "" : (entry.modelData.text || "").replace(/_/g, "")
                    elide: Text.ElideRight
                    color: entry.modelData.enabled ? menu.palette_.text : menu.palette_.dim
                    font { family: Fonts.family; pixelSize: 13 }
                }

                Text {
                    id: arrow
                    anchors { right: parent.right; rightMargin: 10; verticalCenter: parent.verticalCenter }
                    visible: !entry.separator && entry.modelData.hasChildren === true
                    text: "›"
                    color: menu.palette_.dim
                    font { family: Fonts.family; pixelSize: 16 }
                }

                MouseArea {
                    id: area
                    anchors.fill: parent
                    hoverEnabled: true
                    enabled: entry.modelData.enabled
                    cursorShape: Qt.PointingHandCursor
                    onClicked: {
                        if (entry.modelData.hasChildren) {
                            menu.stack = menu.stack.concat([entry.modelData]);
                        } else {
                            entry.modelData.triggered();
                            menu.dismissed();
                        }
                    }
                }
            }
        }
    }
}
