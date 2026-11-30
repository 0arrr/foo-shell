// Lanzador: una tarjeta centrada con un campo de búsqueda y la lista de resultados. Se abre y se
// cierra con `foo launcher toggle` (que `food` reenvía a la UI), con el botón de la barra o con la
// tecla que el compositor tenga asignada a ese comando.
//
// Tiene una pestaña por tipo de cosa (aplicaciones, ventanas, archivos, emojis y paquetes) y `>`
// ejecuta un comando desde cualquiera (`>>` dentro de un terminal). Escribir un prefijo (`w `,
// `f `, `e `, `p `) salta a su pestaña.
// Teclado: escribir busca; Tab y Shift+Tab cambian de pestaña; ↑ ↓ (o Ctrl+P y Ctrl+N) eligen,
// y en la cuadrícula de emojis también ← →; Enter activa; Esc cierra.
// La búsqueda, el ranking y qué hace cada resultado son de foo-apps (ver docs/launcher.md): cada
// resultado trae la acción de `foo` que lo activa. Esta ventana solo dibuja.
import QtQuick
import Quickshell
import Quickshell.Wayland
import "../"

PanelWindow {
    id: win

    required property var foo
    required property var palette_

    // Se muestra en el monitor enfocado (o en el primero si todavía no se sabe cuál es).
    readonly property bool onThisScreen: foo.focusedOutputName === "" || foo.focusedOutputName === screen.name
    readonly property bool shown: foo.launcherOpen && onThisScreen
    readonly property var results: foo.launcherItems
    property int current: 0
    readonly property var tabNames: [
        Tr.t("launcher-tab-apps"),
        Tr.t("launcher-tab-windows"),
        Tr.t("launcher-tab-files"),
        Tr.t("launcher-tab-emoji"),
        Tr.t("launcher-tab-packages")
    ]
    readonly property var placeholders: [
        Tr.t("launcher-search-apps"),
        Tr.t("launcher-search-windows"),
        Tr.t("launcher-search-files"),
        Tr.t("launcher-search-emoji"),
        Tr.t("launcher-search-packages")
    ]
    // Los emojis van en una cuadrícula (los resultados de `>` en esa pestaña siguen siendo una lista).
    readonly property int gridColumns: 8
    readonly property bool gridMode: results.length > 0 && results[0].kind === "emoji"

    // Cuánto se ve (0 a 1): entra y sale animado. La ventana sigue visible mientras sale.
    property real reveal: shown ? 1 : 0
    Behavior on reveal {
        NumberAnimation { duration: Motion.launcherMs; easing.type: win.shown ? Motion.easeIn : Motion.easeOut }
    }

    visible: shown || reveal > 0.001
    anchors { top: true; bottom: true; left: true; right: true }
    color: "transparent"
    exclusionMode: ExclusionMode.Ignore
    WlrLayershell.namespace: "foo-launcher"
    WlrLayershell.layer: WlrLayer.Overlay
    WlrLayershell.keyboardFocus: shown ? WlrKeyboardFocus.Exclusive : WlrKeyboardFocus.None

    function icon(item) {
        const fallback = item.kind === "folder" ? "folder"
            : (item.kind === "file" ? "text-x-generic"
            : (item.kind === "command" ? "utilities-terminal"
            : (item.kind === "package" ? "package-x-generic" : "application-x-executable")));
        const name = item.icon;
        if (!name) return Quickshell.iconPath(fallback);
        if (name.startsWith("/")) return "file://" + name;
        return Quickshell.iconPath(name, fallback);
    }

    // Etiqueta del tipo de resultado (las aplicaciones no llevan: es lo esperable).
    function kindLabel(kind) {
        return kind === "window" ? Tr.t("launcher-kind-window") : (kind === "file" ? Tr.t("launcher-kind-file")
            : (kind === "folder" ? Tr.t("launcher-kind-folder") : (kind === "command" ? Tr.t("launcher-kind-command") : "")));
    }

    // Cambia a la pestaña `index` (da la vuelta: la siguiente a la última es la primera) y busca de nuevo.
    function selectTab(index) {
        foo.launcherTab = ((index % tabNames.length) + tabNames.length) % tabNames.length;
        current = 0;
        debounce.restart();
        input.forceActiveFocus();
    }

    function activate(index) {
        if (index >= 0 && index < results.length) foo.runItem(results[index]);
    }

    // Al abrir: campo vacío y las aplicaciones más usadas.
    onShownChanged: {
        if (!shown) return;
        input.text = "";
        current = 0;
        foo.searchLauncher("");
        input.forceActiveFocus();
    }
    onResultsChanged: current = Math.min(current, Math.max(0, results.length - 1))

    // Mientras food arma el índice de archivos se vuelve a buscar cada tanto, así los resultados
    // aparecen solos cuando termina. El aviso ya viene traducido, así que no se compara su texto: se
    // reintenta mientras haya un aviso y ningún resultado, salvo en Paquetes (que consulta la red).
    Timer {
        interval: 1000
        repeat: true
        running: win.shown && win.foo.launcherNote !== "" && win.results.length === 0
            && win.foo.launcherTabs[win.foo.launcherTab] !== "packages"
        onTriggered: win.foo.searchLauncher(input.text)
    }

    // Fondo atenuado: un clic afuera de la tarjeta cierra el lanzador.
    Rectangle {
        // Derecha a izquierda: los anclajes y las filas de adentro se espejan solos (el
        // atributo no anda en la ventana, solo en Items).
        LayoutMirroring.enabled: Tr.rtl
        LayoutMirroring.childrenInherit: true
        anchors.fill: parent
        color: "#000000"
        opacity: 0.35 * win.reveal
        MouseArea {
            anchors.fill: parent
            enabled: win.shown
            onClicked: win.foo.closeLauncher()
        }
    }

    Rectangle {
        // Derecha a izquierda: los anclajes y las filas de adentro se espejan solos (el
        // atributo no anda en la ventana, solo en Items).
        LayoutMirroring.enabled: Tr.rtl
        LayoutMirroring.childrenInherit: true
        id: card
        anchors.horizontalCenter: parent.horizontalCenter
        y: Math.round(parent.height * 0.22)
        width: Math.min(620, parent.width - 40)
        height: column.implicitHeight + 24
        radius: 16
        color: win.palette_.base
        border.width: 1
        border.color: win.palette_.surface
        opacity: win.reveal
        transform: [
            Translate { y: (1 - win.reveal) * -Motion.slide * 1.5 },
            Scale {
                origin.x: card.width / 2
                origin.y: 0
                xScale: Motion.from + (1 - Motion.from) * win.reveal
                yScale: Motion.from + (1 - Motion.from) * win.reveal
            }
        ]
        // Que un clic en la tarjeta no llegue al fondo.
        MouseArea { anchors.fill: parent }

        Column {
            id: column
            x: 12
            y: 12
            width: parent.width - 24
            spacing: 10

            // Campo de búsqueda.
            Rectangle {
                width: parent.width
                height: 44
                radius: 10
                color: win.palette_.surface
                border.width: 1
                border.color: input.activeFocus ? win.palette_.accent : "transparent"

                Text {
                    id: lens
                    anchors { left: parent.left; leftMargin: 14; verticalCenter: parent.verticalCenter }
                    text: String.fromCodePoint(0xF0349)
                    color: win.palette_.accent
                    font { family: "Symbols Nerd Font"; pixelSize: 18 }
                }

                TextInput {
                    id: input
                    anchors { left: lens.right; leftMargin: 12; right: parent.right; rightMargin: 14; verticalCenter: parent.verticalCenter }
                    color: win.palette_.text
                    selectionColor: win.palette_.accent
                    selectedTextColor: win.palette_.base
                    font { family: Fonts.family; pixelSize: 16 }
                    focus: true
                    clip: true

                    // Un prefijo al principio (`w `, `f `, `p `) salta a su pestaña y se saca del campo.
                    // Si no, un poco de espera entre teclas para no pedir una búsqueda por letra.
                    onTextChanged: {
                        const prefix = /^([wfep]) (.*)$/.exec(text);
                        if (prefix) {
                            win.foo.launcherTab = { w: 1, f: 2, e: 3, p: 4 }[prefix[1]];
                            text = prefix[2];
                            return;
                        }
                        win.current = 0;
                        debounce.restart();
                    }
                    // Los paquetes consultan la red (el AUR): se espera más para no pedir de más.
                    Timer {
                        id: debounce
                        interval: win.foo.launcherTab === 4 ? 350 : 40
                        onTriggered: win.foo.searchLauncher(input.text)
                    }

                    Text {
                        visible: input.text === ""
                        text: win.placeholders[win.foo.launcherTab]
                        color: win.palette_.dim
                        font: input.font
                    }

                    onAccepted: win.activate(win.current)
                    Keys.onEscapePressed: win.foo.closeLauncher()
                    // En la cuadrícula de emojis ↑ ↓ saltan una fila y ← → un emoji; en la lista ←
                    // y → siguen moviendo el cursor del texto.
                    Keys.onDownPressed: win.current = Math.min(win.current + (win.gridMode ? win.gridColumns : 1), win.results.length - 1)
                    Keys.onUpPressed: win.current = Math.max(win.current - (win.gridMode ? win.gridColumns : 1), 0)
                    Keys.onLeftPressed: event => {
                        if (win.gridMode) win.current = Math.max(win.current - 1, 0);
                        else event.accepted = false;
                    }
                    Keys.onRightPressed: event => {
                        if (win.gridMode) win.current = Math.min(win.current + 1, win.results.length - 1);
                        else event.accepted = false;
                    }
                    Keys.onTabPressed: win.selectTab(win.foo.launcherTab + 1)
                    Keys.onBacktabPressed: win.selectTab(win.foo.launcherTab - 1)
                    Keys.onPressed: event => {
                        if (event.modifiers & Qt.ControlModifier) {
                            if (event.key === Qt.Key_N) { win.current = Math.min(win.current + 1, win.results.length - 1); event.accepted = true; }
                            else if (event.key === Qt.Key_P) { win.current = Math.max(win.current - 1, 0); event.accepted = true; }
                        }
                    }
                }
            }

            // Pestañas. Tab y Shift+Tab también las cambian.
            Item {
                width: parent.width
                height: 26

                Row {
                    spacing: 6
                    Repeater {
                        model: win.tabNames
                        delegate: Rectangle {
                            required property string modelData
                            required property int index
                            readonly property bool active: index === win.foo.launcherTab
                            height: 26
                            width: tabLabel.implicitWidth + 24
                            radius: 13
                            color: active ? win.palette_.accent : (tabArea.containsMouse ? win.palette_.surface : "transparent")

                            Text {
                                id: tabLabel
                                anchors.centerIn: parent
                                text: modelData
                                color: parent.active ? win.palette_.base : win.palette_.text
                                font { family: Fonts.family; pixelSize: 12; bold: parent.active }
                            }

                            MouseArea {
                                id: tabArea
                                anchors.fill: parent
                                hoverEnabled: true
                                cursorShape: Qt.PointingHandCursor
                                onClicked: win.selectTab(index)
                            }
                        }
                    }
                }

                Text {
                    anchors { right: parent.right; verticalCenter: parent.verticalCenter }
                    text: Tr.t("launcher-hints")
                    color: win.palette_.dim
                    font { family: Fonts.family; pixelSize: 10 }
                }
            }

            // Resultados.
            Column {
                width: parent.width
                spacing: 2

                // Emojis: cuadrícula con el nombre del seleccionado abajo.
                GridView {
                    id: emojiGrid
                    visible: win.gridMode
                    width: parent.width
                    height: visible ? Math.min(contentHeight, 6 * cellHeight) : 0
                    cellWidth: Math.floor(width / win.gridColumns)
                    cellHeight: 52
                    clip: true
                    model: win.gridMode ? win.results : []
                    currentIndex: win.current
                    onCurrentIndexChanged: positionViewAtIndex(currentIndex, GridView.Contain)

                    delegate: Item {
                        required property var modelData
                        required property int index
                        width: emojiGrid.cellWidth
                        height: emojiGrid.cellHeight

                        Rectangle {
                            anchors { fill: parent; margins: 2 }
                            radius: 10
                            color: index === win.current ? win.palette_.surface : "transparent"

                            Text {
                                anchors.centerIn: parent
                                text: modelData.title
                                font.pixelSize: 28
                            }

                            MouseArea {
                                anchors.fill: parent
                                hoverEnabled: true
                                cursorShape: Qt.PointingHandCursor
                                onEntered: win.current = index
                                onClicked: win.activate(index)
                            }
                        }
                    }
                }

                Text {
                    visible: win.gridMode && win.current < win.results.length
                    width: parent.width
                    elide: Text.ElideRight
                    text: win.gridMode && win.current < win.results.length
                        ? win.results[win.current].title + "  " + win.results[win.current].subtitle : ""
                    color: win.palette_.accent
                    font { family: Fonts.family; pixelSize: 12 }
                }

                Repeater {
                    model: win.gridMode ? [] : win.results
                    delegate: Rectangle {
                        required property var modelData
                        required property int index
                        width: parent.width
                        height: 52
                        radius: 10
                        color: index === win.current ? win.palette_.surface : "transparent"

                        Image {
                            id: appIcon
                            anchors { left: parent.left; leftMargin: 10; verticalCenter: parent.verticalCenter }
                            width: 32
                            height: 32
                            sourceSize: Qt.size(32, 32)
                            source: win.icon(modelData)
                            asynchronous: true
                            fillMode: Image.PreserveAspectFit
                        }

                        Column {
                            anchors {
                                left: appIcon.right; leftMargin: 12
                                right: kindTag.left; rightMargin: 12
                                verticalCenter: parent.verticalCenter
                            }
                            spacing: 1
                            Text {
                                width: parent.width
                                text: modelData.title
                                elide: Text.ElideRight
                                color: index === win.current ? win.palette_.accent : win.palette_.text
                                font { family: Fonts.family; pixelSize: 14; bold: index === win.current }
                            }
                            Text {
                                width: parent.width
                                visible: text !== ""
                                text: modelData.subtitle || ""
                                elide: Text.ElideRight
                                color: win.palette_.dim
                                font { family: Fonts.family; pixelSize: 11 }
                            }
                        }

                        // Qué tipo de resultado es (ventana, archivo...).
                        Text {
                            id: kindTag
                            anchors { right: parent.right; rightMargin: 12; verticalCenter: parent.verticalCenter }
                            text: modelData.tag || win.kindLabel(modelData.kind)
                            color: win.palette_.dim
                            font { family: Fonts.family; pixelSize: 11 }
                        }

                        MouseArea {
                            anchors.fill: parent
                            hoverEnabled: true
                            cursorShape: Qt.PointingHandCursor
                            onEntered: win.current = index
                            onClicked: win.activate(index)
                        }
                    }
                }

                // Aviso del buscador («Indexando archivos…», ya traducido por food) o, sin resultados,
                // que nada coincide.
                Text {
                    visible: text !== ""
                    width: parent.width
                    height: 40
                    verticalAlignment: Text.AlignVCenter
                    horizontalAlignment: Text.AlignHCenter
                    wrapMode: Text.WordWrap
                    text: win.foo.launcherNote !== "" ? win.foo.launcherNote
                        : (win.results.length === 0
                            ? (input.text === "" ? Tr.t("launcher-no-apps") : Tr.t("launcher-no-match", { query: input.text }))
                            : "")
                    color: win.palette_.dim
                    font { family: Fonts.family; pixelSize: 13 }
                }
            }
        }
    }
}
