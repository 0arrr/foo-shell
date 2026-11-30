// La ventana de ajustes de foo: una barra lateral con las secciones y, a la derecha, los ajustes de la
// elegida. Todo lo que cambia pasa por `foo` (config set, theme, wallpaper, bar...), así que lo
// mismo se puede hacer desde la terminal. Se abre con `foo settings [pestaña]` o desde los ajustes
// rápidos, y se cierra con Esc o con la ✕ de la ventana. docs/settings.md.
import QtQuick
import Quickshell
import "tabs"
import "controls"
import "SearchIndex.js" as SearchIndex
import "../"
// Para buscar también en los demás idiomas (Tr solo da el elegido).
import "../i18n/catalogs.js" as Catalogs

FloatingWindow {
    id: win

    required property var foo
    required property var palette_

    title: Tr.t("settings-window-title")
    color: palette_.base
    minimumSize: Qt.size(860, 560)
    implicitWidth: 1040
    implicitHeight: 700
    visible: true

    // Si el compositor cierra la ventana, el estado también se cierra.
    onVisibleChanged: if (!visible) foo.closeSettings()

    ConfigWriter { id: configWriter; foo: win.foo }

    readonly property var tabs: [
        { id: "bar", title: Tr.t("settings-tab-bar"), glyph: 0xF0A3F, page: barTab },
        { id: "theme", title: Tr.t("settings-tab-theme"), glyph: 0xF03D8, page: themeTab },
        { id: "wallpaper", title: Tr.t("settings-tab-wallpaper"), glyph: 0xF0976, page: wallpaperTab },
        { id: "launcher", title: Tr.t("settings-tab-launcher"), glyph: 0xF0349, page: launcherTab },
        { id: "notifications", title: Tr.t("settings-tab-notifications"), glyph: 0xF009C, page: notificationsTab },
        { id: "foodies", title: Tr.t("settings-tab-foodies"), glyph: 0xF01F6, page: foodiesTab },
        { id: "system", title: Tr.t("settings-tab-system"), glyph: 0xF0493, page: systemTab },
        { id: "animations", title: Tr.t("settings-tab-animations"), glyph: 0xF0A9F, page: animationsTab }
    ]
    property string current: foo.settingsTab !== "" && tabs.some(t => t.id === foo.settingsTab) ? foo.settingsTab : "bar"
    Connections {
        target: win.foo
        function onSettingsTabRequestChanged() {
            if (win.foo.settingsTab !== "" && win.tabs.some(t => t.id === win.foo.settingsTab)) win.current = win.foo.settingsTab;
        }
    }
    readonly property var currentTab: tabs.find(t => t.id === current) || tabs[0]

    // --- Búsqueda de ajustes ---
    property string query: ""
    // Se busca en el idioma en uso y en los demás (sin el pseudo-idioma de prueba).
    readonly property var results: SearchIndex.search(query, id => Tr.t(id), id => Tr.languages
        .filter(l => l.code !== Tr.lang && l.code !== Catalogs.PSEUDO)
        .map(l => Catalogs.format(l.code, id, {})).join(" "))
    property int resultIndex: 0
    // El ajuste al que hay que llegar cuando termine de cargarse la pestaña.
    property string pendingTitle: ""
    onResultsChanged: resultIndex = 0

    function goTo(entry) {
        current = entry.tab;
        pendingTitle = Tr.t(entry.title);
        searchInput.text = "";
        // El foco vuelve a la ventana (así «/» sirve de nuevo para buscar otra cosa).
        searchInput.focus = false;
        keyRoot.forceActiveFocus();
        goTimer.restart();
    }

    // La fila con ese nombre dentro de lo que cargó la pestaña.
    function findRow(item, title) {
        if (!item) return null;
        if (item.title === title && item.flash !== undefined) return item;
        const kids = item.children || [];
        for (let i = 0; i < kids.length; i++) {
            const found = findRow(kids[i], title);
            if (found) return found;
        }
        return null;
    }

    // Da tiempo a que cargue la pestaña, se desplaza hasta la fila y la resalta.
    Timer {
        id: goTimer
        interval: 120
        onTriggered: {
            const row = win.findRow(page.item, win.pendingTitle);
            win.pendingTitle = "";
            if (!row) return;
            const y = row.mapToItem(scroller.contentItem, 0, 0).y;
            scroller.contentY = Math.max(0, Math.min(scroller.contentHeight - scroller.height, y - 40));
            row.flash = true;
        }
    }

    Component { id: barTab; BarTab { writer: configWriter; palette_: win.palette_ } }
    Component { id: themeTab; ThemeTab { writer: configWriter; palette_: win.palette_ } }
    Component { id: wallpaperTab; WallpaperTab { writer: configWriter; palette_: win.palette_ } }
    Component { id: launcherTab; LauncherTab { writer: configWriter; palette_: win.palette_ } }
    Component { id: notificationsTab; NotificationsTab { writer: configWriter; palette_: win.palette_ } }
    Component { id: foodiesTab; FoodiesTab { writer: configWriter; palette_: win.palette_ } }
    Component { id: animationsTab; AnimationsTab { writer: configWriter; palette_: win.palette_ } }
    Component { id: systemTab; SystemTab { writer: configWriter; palette_: win.palette_ } }

    Item {
        id: keyRoot
        anchors.fill: parent
        focus: true
        // Derecha a izquierda (árabe, hebreo...): todo lo anclado se espeja.
        LayoutMirroring.enabled: Tr.rtl
        LayoutMirroring.childrenInherit: true
        Keys.onEscapePressed: win.foo.closeSettings()
        // «/» (o Ctrl+F) lleva a la búsqueda.
        Keys.onPressed: event => {
            if ((event.key === Qt.Key_Slash && !searchInput.activeFocus)
                || (event.key === Qt.Key_F && (event.modifiers & Qt.ControlModifier))) {
                searchInput.forceActiveFocus();
                event.accepted = true;
            }
        }

        // Barra lateral.
        Rectangle {
            id: sidebar
            width: 210
            height: parent.height
            color: Qt.darker(win.palette_.base, 1.0)
            Rectangle {
                anchors { right: parent.right; top: parent.top; bottom: parent.bottom }
                width: 1
                color: win.palette_.surface
            }

            Column {
                anchors { fill: parent; margins: 14 }
                spacing: 4

                Text {
                    text: Tr.t("settings-sidebar-title")
                    bottomPadding: 8
                    topPadding: 4
                    color: win.palette_.text
                    font { family: Fonts.family; pixelSize: 18; bold: true }
                }

                // Buscar un ajuste por nombre.
                Rectangle {
                    width: parent.width
                    height: 32
                    radius: 16
                    color: win.palette_.surface
                    border.width: searchInput.activeFocus ? 1 : 0
                    border.color: win.palette_.accent
                    TextInput {
                        id: searchInput
                        anchors { fill: parent; leftMargin: 14; rightMargin: 14 }
                        verticalAlignment: TextInput.AlignVCenter
                        clip: true
                        selectByMouse: true
                        color: win.palette_.text
                        selectionColor: win.palette_.accent
                        selectedTextColor: win.palette_.base
                        font { family: Fonts.family; pixelSize: 12 }
                        onTextChanged: win.query = text
                        Keys.onPressed: event => {
                            if (event.key === Qt.Key_Escape) {
                                if (text !== "") text = "";
                                else win.foo.closeSettings();
                                event.accepted = true;
                            } else if (event.key === Qt.Key_Down) {
                                win.resultIndex = Math.min(win.results.length - 1, win.resultIndex + 1);
                                event.accepted = true;
                            } else if (event.key === Qt.Key_Up) {
                                win.resultIndex = Math.max(0, win.resultIndex - 1);
                                event.accepted = true;
                            } else if ((event.key === Qt.Key_Return || event.key === Qt.Key_Enter) && win.results.length > 0) {
                                win.goTo(win.results[win.resultIndex]);
                                event.accepted = true;
                            }
                        }
                    }
                    Text {
                        anchors { fill: parent; leftMargin: 14 }
                        verticalAlignment: Text.AlignVCenter
                        visible: searchInput.text === "" && !searchInput.activeFocus
                        text: Tr.t("settings-search-placeholder")
                        color: win.palette_.dim
                        font { family: Fonts.family; pixelSize: 12 }
                    }
                }
                Item { width: 1; height: 6 }

                // Los resultados (reemplazan a las secciones mientras se escribe).
                Repeater {
                    model: win.query.trim() !== "" ? win.results.slice(0, 9) : []
                    delegate: Rectangle {
                        id: hit
                        required property var modelData
                        required property int index
                        width: parent.width
                        height: 44
                        radius: 10
                        color: index === win.resultIndex ? win.palette_.surface : "transparent"
                        Column {
                            anchors { verticalCenter: parent.verticalCenter; left: parent.left; right: parent.right; leftMargin: 10; rightMargin: 8 }
                            Text {
                                width: parent.width
                                text: Tr.t(hit.modelData.title)
                                elide: Text.ElideRight
                                color: win.palette_.text
                                font { family: Fonts.family; pixelSize: 12; bold: true }
                            }
                            Text {
                                width: parent.width
                                text: Tr.t("settings-search-result-place", { tab: Tr.t(SearchIndex.tabTitle(hit.modelData.tab)), section: Tr.t(hit.modelData.section) })
                                elide: Text.ElideRight
                                color: win.palette_.dim
                                font { family: Fonts.family; pixelSize: 10 }
                            }
                        }
                        MouseArea {
                            anchors.fill: parent
                            hoverEnabled: true
                            cursorShape: Qt.PointingHandCursor
                            onEntered: win.resultIndex = hit.index
                            onClicked: win.goTo(hit.modelData)
                        }
                    }
                }
                Text {
                    visible: win.query.trim() !== "" && win.results.length === 0
                    width: parent.width
                    wrapMode: Text.WordWrap
                    text: Tr.t("settings-search-no-results")
                    color: win.palette_.dim
                    font { family: Fonts.family; pixelSize: 11 }
                }

                Repeater {
                    model: win.query.trim() === "" ? win.tabs : []
                    delegate: Rectangle {
                        id: entry
                        required property var modelData
                        readonly property bool selected: win.current === modelData.id
                        width: parent.width
                        height: 38
                        radius: 10
                        color: selected ? win.palette_.accent : (area.containsMouse ? win.palette_.surface : "transparent")

                        Row {
                            anchors { verticalCenter: parent.verticalCenter; left: parent.left; leftMargin: 12 }
                            spacing: 10
                            Text {
                                anchors.verticalCenter: parent.verticalCenter
                                width: 22
                                horizontalAlignment: Text.AlignHCenter
                                text: String.fromCodePoint(entry.modelData.glyph)
                                color: entry.selected ? win.palette_.base : win.palette_.accent
                                font { family: "Symbols Nerd Font"; pixelSize: 16 }
                            }
                            Text {
                                anchors.verticalCenter: parent.verticalCenter
                                text: entry.modelData.title
                                color: entry.selected ? win.palette_.base : win.palette_.text
                                font { family: Fonts.family; pixelSize: 13; bold: entry.selected }
                            }
                        }
                        MouseArea {
                            id: area
                            anchors.fill: parent
                            hoverEnabled: true
                            cursorShape: Qt.PointingHandCursor
                            onClicked: win.current = entry.modelData.id
                        }
                    }
                }
            }
        }

        // Contenido.
        Item {
            anchors { left: sidebar.right; right: parent.right; top: parent.top; bottom: parent.bottom }

            Text {
                id: heading
                anchors { left: parent.left; top: parent.top; leftMargin: 32; topMargin: 22 }
                text: win.currentTab.title
                color: win.palette_.text
                font { family: Fonts.family; pixelSize: 22; bold: true }
            }

            Flickable {
                id: scroller
                anchors { left: parent.left; right: parent.right; top: heading.bottom; bottom: footer.top; topMargin: 8; leftMargin: 32; rightMargin: 32 }
                clip: true
                contentWidth: width
                contentHeight: page.item ? page.item.implicitHeight : 0
                boundsBehavior: Flickable.StopAtBounds

                Loader {
                    id: page
                    width: scroller.width
                    sourceComponent: win.currentTab.page
                }
                // Al cambiar de pestaña se vuelve arriba.
                Connections {
                    target: win
                    function onCurrentChanged() { scroller.contentY = 0; }
                }
                // La barra de desplazamiento.
                Rectangle {
                    visible: scroller.contentHeight > scroller.height
                    x: scroller.width + 14
                    width: 4
                    radius: 2
                    color: win.palette_.surface
                    y: scroller.height * (scroller.contentY / Math.max(1, scroller.contentHeight))
                    height: Math.max(24, scroller.height * scroller.height / Math.max(1, scroller.contentHeight))
                }
            }

            // Pie: el último error de `foo`, si hubo.
            Rectangle {
                id: footer
                anchors { left: parent.left; right: parent.right; bottom: parent.bottom }
                height: 36
                color: "transparent"
                Rectangle {
                    anchors { left: parent.left; right: parent.right; top: parent.top }
                    height: 1
                    color: win.palette_.surface
                }
                Text {
                    anchors { fill: parent; leftMargin: 32; rightMargin: 32 }
                    verticalAlignment: Text.AlignVCenter
                    elide: Text.ElideRight
                    text: configWriter.error !== "" ? configWriter.error : Tr.t("settings-footer-hint")
                    color: configWriter.error !== "" ? win.palette_.danger : win.palette_.dim
                    font { family: Fonts.family; pixelSize: 11 }
                }
            }
        }
    }
}
