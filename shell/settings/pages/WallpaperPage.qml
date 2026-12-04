// Página «Fondo de pantalla»: la carpeta (con «Cambiar carpeta»), los fondos en una grilla de 4 y las
// opciones (tomar los colores, la herramienta, la transición). La lista sale de `foo wallpaper list`.
import QtQuick
import QtQuick.Dialogs
import "../m3"
import "../../"

Column {
    id: page
    required property var s
    width: parent ? parent.width : 0
    spacing: 20

    Query { id: info; s: page.s; args: ["wallpaper"] }
    Query { id: walls; s: page.s; args: ["wallpaper", "list", "--colors"] }
    readonly property string dir: (walls.value && walls.value.dir) || (info.value && info.value.dir) || page.s.writer.read("wallpaper.dir", "")
    function tilde(path) {
        const home = page.s.home || "";
        return home !== "" && path.indexOf(home) === 0 ? "~" + path.slice(home.length) : path;
    }

    Card {
        c: page.s.c
        padded: true
        CardHeader {
            c: page.s.c
            title: page.tilde(page.dir)
            trailing: Button {
                c: page.s.c; a: page.s.a
                small: true
                text: Tr.t("settings-wallpaper-change-dir")
                onClicked: folderDialog.open()
            }
        }
        Grid {
            id: grid
            width: parent.width
            columns: 4
            spacing: 12
            readonly property real cell: (width - 36) / 4
            Repeater {
                model: (walls.value && walls.value.images) || []
                Control {
                    id: tile
                    required property var modelData
                    c: page.s.c
                    radius: Style.r(16)
                    width: grid.cell
                    height: 118
                    accessibleName: modelData.name
                    Accessible.checkable: true
                    Accessible.checked: modelData.current === true
                    onClicked: page.s.runner.run(["wallpaper", "set", modelData.path], () => walls.refresh())

                    Rectangle {
                        anchors.fill: parent
                        radius: Style.r(16)
                        color: tile.modelData.tint || page.s.c.high
                        clip: true
                        Image {
                            anchors.fill: parent
                            anchors.margins: 3
                            source: tile.modelData.thumb ? "file://" + tile.modelData.thumb : ""
                            fillMode: Image.PreserveAspectCrop
                            asynchronous: true
                            sourceSize.width: 320
                            layer.enabled: true
                        }
                    }
                    Rectangle {
                        anchors.fill: parent
                        radius: Style.r(16)
                        color: "transparent"
                        border.width: 3
                        border.color: tile.modelData.current ? page.s.a.p : "transparent"
                    }
                    Rectangle {
                        anchors.left: parent.left
                        anchors.bottom: parent.bottom
                        anchors.margins: 8
                        width: Math.min(nameLabel.implicitWidth + 16, parent.width - 16)
                        height: nameLabel.implicitHeight + 4
                        radius: Style.r(8)
                        color: Qt.rgba(0, 0, 0, 0.45)
                        Label { id: nameLabel; anchors.centerIn: parent; width: parent.width - 16; text: tile.modelData.name; size: 11; color: "white" }   // i18n: no (color)
                    }
                    Rectangle {
                        anchors.fill: parent
                        radius: Style.r(16)
                        color: Qt.rgba(1, 1, 1, tile.hovered ? 0.08 : 0)
                    }
                }
            }
        }
    }

    Card {
        c: page.s.c
        title: Tr.t("settings-wallpaper-options")
        SwitchRow {
            s: page.s; key: "theme.auto"; fallback: false
            label: Tr.t("settings-wallpaper-colors"); desc: Tr.t("settings-wallpaper-colors-desc")
        }
        RowItem {
            c: page.s.c
            label: Tr.t("settings-wallpaper-tool"); desc: Tr.t("settings-wallpaper-tool-desc")
            ValueBox { c: page.s.c; a: page.s.a; text: Tr.t("settings-wallpaper-tool-foo") }
        }
        ValueRow {
            s: page.s; key: "wallpaper.transition"; fallback: "grow"
            label: Tr.t("settings-wallpaper-transition")
            options: [{ value: "grow", label: Tr.t("settings-wallpaper-transition-grow") },
                { value: "fade", label: Tr.t("settings-wallpaper-transition-fade") },
                { value: "none", label: Tr.t("settings-wallpaper-transition-none") }]
        }
    }

    FolderDialog {
        id: folderDialog
        title: Tr.t("settings-wallpaper-change-dir")
        currentFolder: page.dir !== "" ? "file://" + page.dir : ""
        onAccepted: {
            const path = decodeURIComponent(String(selectedFolder).replace(/^file:\/\//, ""));
            page.s.writer.set("wallpaper.dir", path);
            info.refresh();
            walls.refresh();
        }
    }
}
