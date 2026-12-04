// El visor de fondos de pantalla: una tarjeta centrada con las imágenes de la carpeta de fondos en
// miniaturas, un campo para filtrar por nombre y «Al azar». Se abre y se cierra con
// `foo wallpaper picker` (que `food` reenvía a la UI), con la tecla que el compositor le asigne o
// desde los ajustes (Fondo).
//
// Un clic en una miniatura pone ese fondo y cierra el visor; con el teclado: ← ↑ ↓ → eligen, Enter
// pone el fondo y cierra, Ctrl+Enter lo pone sin cerrar (para ir probando), Ctrl+R elige uno al azar
// y Esc cierra. Escribir filtra por nombre. Solo dibuja: la lista sale de `foo wallpaper list` y el
// cambio lo hace `foo wallpaper set` (docs/wallpaper.md).
import QtQuick
import Quickshell
import Quickshell.Io
import Quickshell.Wayland
import "../"

PanelWindow {
    id: win

    required property var foo
    required property var palette_

    // Se muestra en el monitor enfocado (o en el primero si todavía no se sabe cuál es).
    readonly property bool onThisScreen: foo.focusedOutputName === "" || foo.focusedOutputName === screen.name
    readonly property bool shown: foo.wallpaperPickerOpen && onThisScreen

    // Cuánto se ve (0 a 1): entra y sale animado. La ventana sigue visible mientras sale.
    property real reveal: shown ? 1 : 0
    Behavior on reveal {
        NumberAnimation { duration: Motion.pickerMs; easing.type: win.shown ? Motion.easeIn : Motion.easeOut; easing.bezierCurve: Motion.curve }
    }

    visible: shown || reveal > 0.001
    anchors { top: true; bottom: true; left: true; right: true }
    color: "transparent"
    exclusionMode: ExclusionMode.Ignore
    WlrLayershell.namespace: "foo-wallpaper-picker"
    WlrLayershell.layer: WlrLayer.Overlay
    WlrLayershell.keyboardFocus: shown ? WlrKeyboardFocus.Exclusive : WlrKeyboardFocus.None

    // Fondo atenuado: un clic afuera de la tarjeta cierra el visor.
    Rectangle {
        // Derecha a izquierda: los anclajes y las filas de adentro se espejan solos (el
        // atributo no anda en la ventana, solo en Items).
        LayoutMirroring.enabled: Tr.rtl
        LayoutMirroring.childrenInherit: true
        anchors.fill: parent
        color: "#000000"
        opacity: 0.45 * win.reveal
        MouseArea {
            anchors.fill: parent
            enabled: win.shown
            onClicked: win.foo.closeWallpaperPicker()
        }
    }

    // Todo el contenido existe solo mientras el visor está abierto (y solo en un monitor): así no se
    // cargan las miniaturas de más.
    // En vidrio (`theme.style`), niri desenfoca lo que queda detrás de la tarjeta.
    BackgroundEffect.blurRegion: Region {
        item: Style.glass && win.reveal >= 1 && pickerLoader.item ? pickerLoader.item.blurPanel : null
        radius: Style.r(18)
    }

    Loader {
        id: pickerLoader
        // Derecha a izquierda: los anclajes y las filas de adentro se espejan solos (el
        // atributo no anda en la ventana, solo en Items).
        LayoutMirroring.enabled: Tr.rtl
        LayoutMirroring.childrenInherit: true
        anchors.fill: parent
        active: win.visible
        opacity: win.reveal
        transform: Translate { y: (1 - win.reveal) * -Motion.slide * 1.5 }
        sourceComponent: content
    }

    Component {
        id: content

        Item {
            id: root
            // La tarjeta, para el desenfoque del vidrio.
            readonly property Item blurPanel: card

            readonly property var palette_: win.palette_
            // El fondo que muestra este monitor: el propio, o el de todos.
            readonly property var wall: win.foo.config.wallpaper || ({})
            readonly property string currentPath: (wall.monitors && wall.monitors[win.screen.name]) || wall.image || ""
            // Poner el fondo solo en este monitor (y no en todos).
            property bool onlyThis: false
            // Solo los favoritos (`wallpaper.favorites`).
            property bool onlyFavorites: false
            // Solo un grupo de color (`red`, `blue`...; vacío: todos). Los colores llegan después de la
            // lista (ffmpeg los saca la primera vez), así que la fila aparece cuando están.
            property string tint: ""
            readonly property var tintNames: ({
                red: Tr.t("wallpaper-tint-red"), orange: Tr.t("wallpaper-tint-orange"), yellow: Tr.t("wallpaper-tint-yellow"),
                green: Tr.t("wallpaper-tint-green"), cyan: Tr.t("wallpaper-tint-cyan"), blue: Tr.t("wallpaper-tint-blue"),
                purple: Tr.t("wallpaper-tint-purple"), pink: Tr.t("wallpaper-tint-pink"), dark: Tr.t("wallpaper-tint-dark"),
                light: Tr.t("wallpaper-tint-light"), gray: Tr.t("wallpaper-tint-gray")
            })
            readonly property var tintSwatch: ({
                red: "#d64541", orange: "#e8873a", yellow: "#e6c53c", green: "#4cae5c", cyan: "#3cb7c4",
                blue: "#4a7fd1", purple: "#9a5cc2", pink: "#e06fa8", dark: "#15181b", light: "#ecebe6", gray: "#8a8d90"
            })
            // Los grupos que hay en la carpeta, en el orden de arriba.
            readonly property var tintsPresent: Object.keys(tintNames).filter(t => all.some(i => i.tint === t))
            function isFavorite(path) { return (wall.favorites || []).indexOf(path) !== -1; }
            function toggleFavorite(index) {
                if (index < 0 || index >= items.length) return;
                const path = items[index].path;
                win.foo.act(["wallpaper", isFavorite(path) ? "unfavorite" : "favorite", path]);
            }
            property var all: []
            property string folder: ""
            property bool loaded: false
            property string query: ""
            readonly property var items: {
                const q = query.trim().toLowerCase();
                const named = q === "" ? all : all.filter(i => i.name.toLowerCase().indexOf(q) !== -1);
                const favs = onlyFavorites ? named.filter(i => isFavorite(i.path)) : named;
                return tint === "" ? favs : favs.filter(i => i.tint === tint);
            }
            // La miniatura elegida con el teclado.
            property int selected: 0
            // Ya se movió la selección (con el teclado o el mouse): la inicial no se vuelve a acomodar.
            property bool moved: false

            readonly property int cardWidth: Math.min(1180, width - 80)
            readonly property int cardHeight: Math.min(760, height - 80)
            readonly property int innerWidth: cardWidth - 48
            readonly property int columns: Math.max(2, Math.floor(innerWidth / 250))
            readonly property real cellWidth: Math.floor(innerWidth / columns)
            readonly property real cellHeight: Math.round(cellWidth * 0.62)

            function apply(index, keepOpen) {
                if (index < 0 || index >= items.length) return;
                win.foo.act(["wallpaper", "set", items[index].path].concat(onlyThis ? ["--monitor", win.screen.name] : []));
                if (!keepOpen) win.foo.closeWallpaperPicker();
            }

            function move(delta) {
                if (items.length === 0) return;
                moved = true;
                selected = Math.max(0, Math.min(items.length - 1, selected + delta));
                grid.positionViewAtIndex(selected, GridView.Contain);
            }

            function random() {
                if (items.length === 0) return;
                moved = true;
                selected = Math.floor(Math.random() * items.length);
                grid.positionViewAtIndex(selected, GridView.Center);
            }

            // Al llegar la lista: la actual queda elegida y a la vista.
            function select_current() {
                const at = items.findIndex(i => i.path === currentPath);
                selected = at >= 0 ? at : 0;
                grid.positionViewAtIndex(selected, GridView.Center);
            }

            onItemsChanged: selected = Math.min(selected, Math.max(0, items.length - 1))
            // Si el fondo actual se actualiza después de abrir (el aviso de food puede llegar un
            // instante tarde) y todavía no se tocó nada, la elegida es la nueva actual.
            onCurrentPathChanged: if (!moved && loaded) select_current()
            // Filtrar vuelve a la primera (lo que se espera con Enter).
            onQueryChanged: { selected = 0; moved = true; }

            // Dónde estaba el puntero la última vez que se movió de verdad: cuando la lista se
            // desplaza bajo un puntero quieto, Qt avisa igual que «entró» a otra miniatura y eso no
            // tiene que cambiar la elegida con el teclado.
            property real pointerX: -1
            property real pointerY: -1

            Process {
                id: lister
                command: [win.foo.fooBin, "wallpaper", "list", "--json"]
                running: true
                stdout: StdioCollector {
                    onStreamFinished: {
                        try {
                            const data = JSON.parse(text);
                            root.folder = data.dir || "";
                            root.all = data.images || [];
                        } catch (e) {
                            root.all = [];
                        }
                        root.loaded = true;
                        root.select_current();
                    }
                }
            }

            // Los colores de cada imagen (segundo pedido, más lento la primera vez).
            Process {
                id: tinter
                command: [win.foo.fooBin, "wallpaper", "list", "--json", "--colors"]
                running: root.loaded && root.all.length > 0 && root.all.length <= 600
                stdout: StdioCollector {
                    onStreamFinished: {
                        try {
                            const tints = {};
                            for (const i of JSON.parse(text).images || []) if (i.tint) tints[i.path] = i.tint;
                            root.all = root.all.map(i => Object.assign({}, i, { tint: tints[i.path] || "" }));
                        } catch (e) {
                            // Sin colores (falta ffmpeg): solo no se ve la fila.
                        }
                    }
                }
            }

            Rectangle {
                id: card
                // El borde y la sombra del estilo (`theme.style`, Style.qml).
                StyleEdge { c: root.palette_ }
                StyleShadow { c: root.palette_; fill: root.palette_.base }
                anchors.centerIn: parent
                width: root.cardWidth
                height: root.cardHeight
                radius: Style.r(18)
                color: Style.pixel ? "transparent" : (root.palette_.base)
                border.width: Style.pixel ? 0 : 1
                border.color: root.palette_.surface

                // Cabecera: título, filtro y «Al azar».
                Item {
                    id: header
                    anchors { left: parent.left; right: parent.right; top: parent.top; margins: 24 }
                    height: 44

                    Text {
                        id: title
                        anchors.verticalCenter: parent.verticalCenter
                        text: Tr.t("wallpaper-title")
                        color: root.palette_.text
                        font { family: Fonts.family; pixelSize: 18; bold: true }
                    }
                    Text {
                        anchors { left: title.right; leftMargin: 12; verticalCenter: parent.verticalCenter }
                        visible: root.loaded && root.all.length > 0
                        text: root.items.length === root.all.length ? Tr.t("wallpaper-count", { count: root.all.length })
                            : Tr.t("wallpaper-count-filtered", { shown: root.items.length, count: root.all.length })
                        color: root.palette_.dim
                        font { family: Fonts.family; pixelSize: 12 }
                    }

                    // Solo en este monitor: con varios, cada uno puede tener su fondo.
                    Rectangle {
                        id: scope
                        anchors { right: random.left; rightMargin: 12; verticalCenter: parent.verticalCenter }
                        width: scopeLabel.implicitWidth + 28
                        height: 32
                        radius: Style.r(16)
                        color: root.onlyThis ? root.palette_.accent : (scopeArea.containsMouse ? root.palette_.surface : "transparent")
                        border.width: root.onlyThis ? 0 : 1
                        border.color: root.palette_.surface
                        Text {
                            id: scopeLabel
                            anchors.centerIn: parent
                            text: Tr.t("wallpaper-only-monitor", { monitor: win.screen.name })
                            color: root.onlyThis ? root.palette_.base : root.palette_.text
                            font { family: Fonts.family; pixelSize: 12; bold: root.onlyThis }
                        }
                        MouseArea {
                            id: scopeArea
                            anchors.fill: parent
                            hoverEnabled: true
                            cursorShape: Qt.PointingHandCursor
                            onClicked: root.onlyThis = !root.onlyThis
                        }
                    }

                    Rectangle {
                        id: random
                        anchors { right: parent.right; verticalCenter: parent.verticalCenter }
                        width: randomLabel.implicitWidth + 28
                        height: 32
                        radius: Style.r(16)
                        color: randomArea.containsMouse ? root.palette_.accent : root.palette_.surface
                        Text {
                            id: randomLabel
                            anchors.centerIn: parent
                            text: Tr.t("wallpaper-random")
                            color: randomArea.containsMouse ? root.palette_.base : root.palette_.text
                            font { family: Fonts.family; pixelSize: 12; bold: true }
                        }
                        MouseArea {
                            id: randomArea
                            anchors.fill: parent
                            hoverEnabled: true
                            cursorShape: Qt.PointingHandCursor
                            onClicked: { root.random(); root.apply(root.selected, true); }
                        }
                    }

                    // Solo los favoritos.
                    Rectangle {
                        id: favs
                        anchors { right: scope.left; rightMargin: 12; verticalCenter: parent.verticalCenter }
                        width: favsLabel.implicitWidth + 28
                        height: 32
                        radius: Style.r(16)
                        color: root.onlyFavorites ? root.palette_.accent : (favsArea.containsMouse ? root.palette_.surface : "transparent")
                        border.width: root.onlyFavorites ? 0 : 1
                        border.color: root.palette_.surface
                        Text {
                            id: favsLabel
                            anchors.centerIn: parent
                            text: Tr.t("wallpaper-favorites")
                            color: root.onlyFavorites ? root.palette_.base : root.palette_.text
                            font { family: Fonts.family; pixelSize: 12; bold: root.onlyFavorites }
                        }
                        MouseArea {
                            id: favsArea
                            anchors.fill: parent
                            hoverEnabled: true
                            cursorShape: Qt.PointingHandCursor
                            onClicked: root.onlyFavorites = !root.onlyFavorites
                        }
                    }

                    Rectangle {
                        anchors { right: favs.left; rightMargin: 12; verticalCenter: parent.verticalCenter }
                        width: Math.min(300, header.width - title.implicitWidth - random.width - scope.width - favs.width - 180)
                        height: 32
                        radius: Style.r(16)
                        color: root.palette_.surface
                        border.width: input.activeFocus ? 1 : 0
                        border.color: root.palette_.accent

                        TextInput {
                            id: input
                            anchors { fill: parent; leftMargin: 14; rightMargin: 14 }
                            verticalAlignment: TextInput.AlignVCenter
                            clip: true
                            focus: true
                            color: root.palette_.text
                            selectionColor: root.palette_.accent
                            selectedTextColor: root.palette_.base
                            font { family: Fonts.family; pixelSize: 13 }
                            onTextChanged: root.query = text
                            Component.onCompleted: forceActiveFocus()

                            Keys.onPressed: event => {
                                const ctrl = (event.modifiers & Qt.ControlModifier) !== 0;
                                if (event.key === Qt.Key_Escape) {
                                    win.foo.closeWallpaperPicker();
                                } else if (event.key === Qt.Key_Return || event.key === Qt.Key_Enter) {
                                    root.apply(root.selected, ctrl);
                                } else if (event.key === Qt.Key_R && ctrl) {
                                    root.random();
                                } else if (event.key === Qt.Key_F && ctrl) {
                                    root.toggleFavorite(root.selected);
                                } else if (event.key === Qt.Key_Left) {
                                    root.move(-1);
                                } else if (event.key === Qt.Key_Right) {
                                    root.move(1);
                                } else if (event.key === Qt.Key_Up) {
                                    root.move(-root.columns);
                                } else if (event.key === Qt.Key_Down) {
                                    root.move(root.columns);
                                } else if (event.key === Qt.Key_PageUp) {
                                    root.move(-root.columns * 3);
                                } else if (event.key === Qt.Key_PageDown) {
                                    root.move(root.columns * 3);
                                } else {
                                    return;
                                }
                                event.accepted = true;
                            }
                        }
                        Text {
                            anchors { fill: parent; leftMargin: 14 }
                            verticalAlignment: Text.AlignVCenter
                            visible: input.text === ""
                            text: Tr.t("wallpaper-filter-placeholder")
                            color: root.palette_.dim
                            font { family: Fonts.family; pixelSize: 13 }
                        }
                    }
                }

                // Filtro por color: un círculo por cada grupo que hay en la carpeta.
                Row {
                    id: tints
                    visible: root.tintsPresent.length > 0
                    anchors { left: parent.left; top: header.bottom; leftMargin: 24; topMargin: 10 }
                    height: visible ? 24 : 0
                    spacing: 8
                    Text {
                        anchors.verticalCenter: parent.verticalCenter
                        text: Tr.t("wallpaper-color")
                        color: root.palette_.dim
                        font { family: Fonts.family; pixelSize: 11 }
                    }
                    Repeater {
                        model: root.tintsPresent
                        delegate: Rectangle {
                            required property string modelData
                            width: 22; height: 22; radius: Style.r(11)
                            anchors.verticalCenter: parent.verticalCenter
                            color: root.tintSwatch[modelData]
                            border.width: root.tint === modelData ? 3 : 1
                            border.color: root.tint === modelData ? root.palette_.accent : root.palette_.surface
                            MouseArea {
                                anchors.fill: parent
                                hoverEnabled: true
                                cursorShape: Qt.PointingHandCursor
                                onClicked: root.tint = root.tint === parent.modelData ? "" : parent.modelData
                            }
                        }
                    }
                    Text {
                        visible: root.tint !== ""
                        anchors.verticalCenter: parent.verticalCenter
                        text: root.tintNames[root.tint] || ""
                        color: root.palette_.accent
                        font { family: Fonts.family; pixelSize: 11; bold: true }
                    }
                }

                // Las miniaturas.
                GridView {
                    id: grid
                    anchors { left: parent.left; right: parent.right; top: tints.visible ? tints.bottom : header.bottom; bottom: footer.top; leftMargin: 24; rightMargin: 24; topMargin: 12 }
                    clip: true
                    cellWidth: root.cellWidth
                    cellHeight: root.cellHeight
                    model: root.items
                    boundsBehavior: Flickable.StopAtBounds
                    cacheBuffer: root.cellHeight * 4

                    delegate: Item {
                        id: cell
                        required property var modelData
                        required property int index
                        readonly property bool isCurrent: modelData.path === root.currentPath
                        readonly property bool isSelected: index === root.selected
                        readonly property bool favorite: root.isFavorite(modelData.path)
                        width: grid.cellWidth
                        height: grid.cellHeight

                        Rectangle {
                            id: tile
                            anchors { fill: parent; margins: 6 }
                            radius: Style.r(12)
                            color: root.palette_.surface
                            clip: true
                            border.width: cell.isCurrent ? 3 : (cell.isSelected || area.containsMouse ? 2 : 0)
                            border.color: cell.isCurrent ? root.palette_.accent : root.palette_.text

                            Image {
                                anchors.fill: parent
                                anchors.margins: tile.border.width
                                asynchronous: true
                                fillMode: Image.PreserveAspectCrop
                                // Se decodifica ya achicada: son imágenes grandes y hay muchas. De un video
                                // se usa su portada (un cuadro sacado con ffmpeg), si la hay.
                                sourceSize: Qt.size(520, 320)
                                source: cell.modelData.kind === "video"
                                    ? (cell.modelData.thumb ? "file://" + cell.modelData.thumb : "")
                                    : "file://" + cell.modelData.path
                            }
                            // Los GIF y los videos se distinguen con una marca.
                            Rectangle {
                                visible: cell.modelData.kind === "video" || cell.modelData.kind === "animated"
                                anchors { left: parent.left; top: parent.top; margins: 8 }
                                width: kindLabel.implicitWidth + 14
                                height: 22
                                radius: Style.r(11)
                                color: "#cc000000"
                                Text {
                                    id: kindLabel
                                    anchors.centerIn: parent
                                    text: cell.modelData.kind === "video" ? Tr.t("wallpaper-badge-video") : "GIF"
                                    color: "#f2f2f2"
                                    font { family: Fonts.family; pixelSize: 10; bold: true }
                                }
                            }

                            // El nombre, sobre un degradado para que se lea con cualquier imagen.
                            Rectangle {
                                anchors { left: parent.left; right: parent.right; bottom: parent.bottom }
                                height: 34
                                gradient: Gradient {
                                    GradientStop { position: 0; color: "transparent" }
                                    GradientStop { position: 1; color: "#cc000000" }
                                }
                                Text {
                                    anchors { left: parent.left; right: parent.right; bottom: parent.bottom; margins: 8 }
                                    text: cell.modelData.name
                                    elide: Text.ElideMiddle
                                    color: "#f2f2f2"
                                    font { family: Fonts.family; pixelSize: 11 }
                                }
                            }

                            // La estrella de favorito: llena si lo es, y se ve al pasar el puntero.
                            Text {
                                visible: cell.favorite || area.containsMouse || cell.isSelected
                                anchors { right: parent.right; bottom: parent.bottom; margins: 8 }
                                text: cell.favorite ? "★" : "☆"
                                color: cell.favorite ? "#ffd666" : "#f2f2f2"
                                font { family: Fonts.family; pixelSize: 18 }
                                MouseArea {
                                    anchors { fill: parent; margins: -6 }
                                    cursorShape: Qt.PointingHandCursor
                                    onClicked: root.toggleFavorite(cell.index)
                                }
                            }

                            // La que está puesta ahora.
                            Rectangle {
                                visible: cell.isCurrent
                                anchors { right: parent.right; top: parent.top; margins: 8 }
                                width: badge.implicitWidth + 14
                                height: 22
                                radius: Style.r(11)
                                color: root.palette_.accent
                                Text {
                                    id: badge
                                    anchors.centerIn: parent
                                    text: Tr.t("wallpaper-current")
                                    color: root.palette_.base
                                    font { family: Fonts.family; pixelSize: 11; bold: true }
                                }
                            }
                        }

                        MouseArea {
                            id: area
                            anchors.fill: parent
                            hoverEnabled: true
                            cursorShape: Qt.PointingHandCursor
                            onPositionChanged: mouse => {
                                const p = area.mapToItem(root, mouse.x, mouse.y);
                                if (Math.abs(p.x - root.pointerX) + Math.abs(p.y - root.pointerY) < 1) return;
                                root.pointerX = p.x;
                                root.pointerY = p.y;
                                root.moved = true;
                                root.selected = cell.index;
                            }
                            onClicked: root.apply(cell.index, false)
                        }
                    }

                    // La barra de desplazamiento.
                    Rectangle {
                        visible: grid.contentHeight > grid.height
                        x: grid.width - 6
                        width: 4
                        radius: Style.r(2)
                        color: root.palette_.surface
                        y: grid.height * (grid.contentY / Math.max(1, grid.contentHeight))
                        height: Math.max(30, grid.height * grid.height / Math.max(1, grid.contentHeight))
                    }
                }

                // Cuando no hay nada que mostrar.
                Text {
                    anchors.centerIn: grid
                    visible: root.loaded && root.items.length === 0
                    width: grid.width - 80
                    horizontalAlignment: Text.AlignHCenter
                    wrapMode: Text.WordWrap
                    lineHeight: 1.3
                    text: root.all.length === 0
                        ? (root.folder !== "" ? Tr.t("wallpaper-empty-folder", { folder: root.folder }) : Tr.t("wallpaper-empty"))
                            + "\n" + Tr.t("wallpaper-empty-hint")
                        : (root.tint !== "" && root.query.trim() === "" && !root.onlyFavorites
                            ? Tr.t("wallpaper-no-tint-match")
                            : root.onlyFavorites && root.query.trim() === ""
                            ? Tr.t("wallpaper-no-favorites")
                            : Tr.t("wallpaper-no-name-match"))
                    color: root.palette_.dim
                    font { family: Fonts.family; pixelSize: 13 }
                }

                // Pie: las teclas.
                Item {
                    id: footer
                    anchors { left: parent.left; right: parent.right; bottom: parent.bottom }
                    height: 40
                    Rectangle {
                        anchors { left: parent.left; right: parent.right; top: parent.top; leftMargin: 24; rightMargin: 24 }
                        height: 1
                        color: root.palette_.surface
                    }
                    Text {
                        anchors { fill: parent; leftMargin: 24; rightMargin: 24; topMargin: 4 }
                        verticalAlignment: Text.AlignVCenter
                        elide: Text.ElideRight
                        text: root.onlyThis ? Tr.t("wallpaper-hints-only-monitor", { monitor: win.screen.name }) : Tr.t("wallpaper-hints")
                        color: root.palette_.dim
                        font { family: Fonts.family; pixelSize: 11 }
                    }
                }
            }
        }
    }
}
