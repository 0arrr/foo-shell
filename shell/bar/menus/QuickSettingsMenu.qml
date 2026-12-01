// Ajustes rápidos: el volumen y el brillo con una barra que se arrastra, y las baldosas de Wi-Fi,
// Bluetooth y «no molestar». Todo pasa por `foo` y `food` (ver FooClient.qml y notifications/).
//
// Solo muestra lo que el equipo tiene: sin retroiluminación no hay barra de brillo, sin Wi-Fi no
// hay baldosa de Wi-Fi. Mientras está abierto, el OSD se calla (`foo.quickSettingsOpen`): no tiene
// sentido un cartel del volumen mientras se mueve la barra del volumen.
import QtQuick
import "../../"

MenuPopup {
    id: menu

    required property var foo
    property var notify: null    // las notificaciones (NotifyClient), para «no molestar»
    cardWidth: 340

    onOpenChanged: foo.quickSettingsOpen = open

    readonly property var system: foo.system
    readonly property var audio: system.audio
    readonly property var light: system.brightness || { available: false, percent: 0 }
    readonly property bool hasWifi: system.network.available && system.network.wifi_present
    readonly property bool hasBluetooth: system.bluetooth.available
    readonly property bool hasDnd: notify !== null && notify.available
    readonly property int tileWidth: Math.floor((cardWidth - 2 * pad - 8) / 2)

    function icon(name) { return name; }   // el nombre de un ícono (IconPaths.js)
    function volumeGlyph() {
        if (audio.muted || audio.volume === 0) return icon("volume-off");
        return icon(audio.volume < 34 ? "volume-low" : (audio.volume < 67 ? "volume-medium" : "volume-high"));
    }

    LevelSlider {
        visible: menu.audio.available
        palette_: menu.palette_
        glyph: menu.volumeGlyph()
        dimmed: menu.audio.muted
        value: Math.min(menu.audio.volume, 100)
        valueText: menu.audio.muted ? Tr.t("osd-muted") : menu.audio.volume + "%"
        onMoved: v => menu.foo.act(["volume", "set", String(v)])
        onGlyphClicked: menu.foo.toggleMute()
    }

    Text {
        visible: menu.audio.available && !!menu.audio.device
        width: parent.width
        leftPadding: 38
        elide: Text.ElideRight
        text: menu.audio.device || ""
        color: menu.palette_.dim
        font { family: Fonts.family; pixelSize: 11 }
    }

    LevelSlider {
        visible: menu.light.available
        palette_: menu.palette_
        glyph: menu.icon("brightness")
        minValue: 1
        value: menu.light.percent
        onMoved: v => menu.foo.act(["brightness", "set", String(v)])
    }

    // La ventana con todos los ajustes de foo.
    MenuRow {
        palette_: menu.palette_
        glyph: menu.icon("settings")
        label: Tr.t("bar-quick-all-settings")
        onClicked: { menu.foo.openSettings(""); menu.dismissed(); }
    }

    // Los monitores externos (DDC/CI), si `ddcutil` los ve.
    ExternalDisplays {
        palette_: menu.palette_
        active: menu.open
    }

    Grid {
        visible: menu.hasWifi || menu.hasBluetooth || menu.hasDnd
        columns: 2
        spacing: 8

        QuickTile {
            visible: menu.hasWifi
            width: menu.tileWidth
            palette_: menu.palette_
            glyph: menu.icon(menu.system.network.wifi_enabled ? "wifi" : "wifi-off")
            title: Tr.t("bar-wifi-name")
            subtitle: {
                const n = menu.system.network;
                if (!n.wifi_enabled) return Tr.t("bar-quick-off");
                return n.active && n.active.kind === "wifi" ? n.active.name : Tr.t("bar-quick-disconnected");
            }
            on: menu.system.network.wifi_enabled
            onClicked: menu.foo.toggleWifi()
        }

        QuickTile {
            visible: menu.hasBluetooth
            width: menu.tileWidth
            palette_: menu.palette_
            glyph: menu.icon(menu.system.bluetooth.powered ? "bluetooth" : "bluetooth-off")
            title: Tr.t("bar-bluetooth-name")
            subtitle: {
                const b = menu.system.bluetooth;
                if (!b.powered) return Tr.t("bar-quick-off");
                return b.connected.length > 0 ? b.connected[0].name : Tr.t("bar-quick-on");
            }
            on: menu.system.bluetooth.powered
            onClicked: menu.foo.toggleBluetooth()
        }

        QuickTile {
            visible: menu.hasDnd
            width: menu.tileWidth
            palette_: menu.palette_
            glyph: menu.icon(menu.notify && menu.notify.dnd ? "bell-off" : "bell")
            title: Tr.t("notifications-dnd")
            subtitle: menu.notify && menu.notify.dnd ? Tr.t("bar-quick-enabled") : Tr.t("bar-quick-disabled")
            on: menu.notify !== null && menu.notify.dnd
            onClicked: menu.notify.toggleDnd()
        }
    }

    Text {
        // Un equipo sin nada que ajustar (sin audio, sin brillo, sin radios): se dice en vez de
        // mostrar un panel vacío.
        visible: !menu.audio.available && !menu.light.available && !menu.hasWifi
            && !menu.hasBluetooth && !menu.hasDnd
        width: parent.width
        wrapMode: Text.WordWrap
        text: Tr.t("bar-quick-nothing")
        color: menu.palette_.dim
        font { family: Fonts.family; pixelSize: 12 }
    }
}
