// Hoja de pruebas de los íconos (IconPaths.js): todos, en el tamaño de la barra y en grande, con los
// colores del tema de foo. `tools/icon-sheet.sh <carpeta>` la guarda como icons-sheet.png (qml6
// offscreen, sin sesión).
import QtQuick
import "IconPaths.js" as Paths

Rectangle {
    id: sheet
    readonly property var theme: Theme {}
    width: 960
    height: grid.implicitHeight + 32
    color: theme.surfaceContainer

    // `--ICONS_OUT=<archivo>`: guarda la hoja y sale.
    readonly property string out: {
        const args = Qt.application.arguments;
        for (let i = 0; i < args.length; i++)
            if (args[i].indexOf("--ICONS_OUT=") === 0) return args[i].slice(12);
        return "";
    }
    Timer {
        interval: 300
        running: sheet.out !== ""
        onTriggered: sheet.grabToImage(result => {
            result.saveToFile(sheet.out);
            console.log("ICONS_DONE " + sheet.out);
            Qt.quit();
        })
    }

    Grid {
        id: grid
        x: 16; y: 16
        columns: 8
        spacing: 8
        Repeater {
            model: Paths.names()
            delegate: Rectangle {
                required property string modelData
                width: 110; height: 92
                radius: 16
                color: sheet.theme.surface
                Row {
                    anchors.horizontalCenter: parent.horizontalCenter
                    y: 14
                    spacing: 12
                    Icon { name: parent.parent.modelData; size: 18; color: sheet.theme.text; anchors.verticalCenter: parent.verticalCenter }
                    Icon { name: parent.parent.modelData; size: 32; color: sheet.theme.accent; anchors.verticalCenter: parent.verticalCenter }
                }
                Text {
                    anchors { bottom: parent.bottom; bottomMargin: 10; horizontalCenter: parent.horizontalCenter }
                    text: parent.modelData   // i18n: no (nombre del ícono)
                    color: sheet.theme.dim
                    font { family: Fonts.family; pixelSize: 11 }
                }
            }
        }
    }
}
