// La ventana de ajustes de foo: el artboard «Configuración» (1280×800). El contenido es
// SettingsContent.qml; acá van la ventana, el que corre `foo` y el que escribe la configuración. Se abre
// con `foo settings [página]` o desde los paneles de la barra, y se cierra con Esc. docs/settings.md.
import QtQuick
import Quickshell
import Quickshell.Wayland
import "../"

FloatingWindow {
    id: win

    required property var foo
    required property var palette_
    property var stats: null
    property var media: null

    title: Tr.t("settings-window-title")
    color: palette_.base
    minimumSize: Qt.size(960, 600)
    implicitWidth: 1280
    implicitHeight: 800
    visible: true

    // En vidrio (`theme.style`), niri desenfoca lo que queda detrás de toda la ventana.
    BackgroundEffect.blurRegion: Region { item: Style.glass ? content : null }

    // Si el compositor cierra la ventana, el estado también se cierra.
    onVisibleChanged: if (!visible) foo.closeSettings()

    ConfigWriter { id: configWriter; foo: win.foo }
    FooRunner { id: runner }

    SettingsContent {
        id: content
        anchors.fill: parent
        focus: true
        foo: win.foo
        colors: win.palette_
        writer: configWriter
        runner: runner
        stats: win.stats
        media: win.media
        home: Quickshell.env("HOME") || ""
        page: content.pages.indexOf(win.foo.settingsTab) >= 0 ? win.foo.settingsTab : "bar"
        Keys.onEscapePressed: win.foo.closeSettings()
        Connections {
            target: win.foo
            function onSettingsTabRequestChanged() {
                if (content.pages.indexOf(win.foo.settingsTab) >= 0) content.page = win.foo.settingsTab;
            }
        }
    }
}
