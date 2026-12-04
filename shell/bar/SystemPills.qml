// Pastillas de red, Wi-Fi, Bluetooth, volumen y batería.
//
// Horizontal: en fila, con texto si hay lugar. Vertical: en columna, solo íconos.
// Solo se muestran los módulos disponibles (falta la herramienta o el servicio → no aparecen).
// Clic en el volumen: silencia o quita el silencio; rueda: sube o baja 5. Clic en Wi-Fi o en
// Bluetooth: abre un menú para elegir red o dispositivo (y encender o apagar).
import QtQuick
import QtQuick.Effects
import Quickshell
import "menus"
import "../"

Item {
    id: root

    required property var foo
    property var wanted: null        // si se da, solo estas pastillas (lista de ids); si no, todas
    property var stats: null         // el uso de CPU y memoria (StatsClient); sin él no hay pastillas
    property var media: null         // los reproductores de música (MediaClient); sin él no hay pastilla
    property var notify: null        // las notificaciones (NotifyClient); sin él no hay campana
    required property var palette_   // colores de la barra: base, accent, surface, text, dim, danger
    required property string edge    // borde de la barra: bottom, top, left o right
    property bool vertical: false
    property bool compact: false     // sin texto (salvo el porcentaje del volumen)

    implicitWidth: vertical ? column.implicitWidth : row.implicitWidth
    implicitHeight: vertical ? column.implicitHeight : row.implicitHeight

    readonly property var system: foo.system
    // Orden: red, Wi-Fi, Bluetooth, volumen, batería. "network" es la conexión por cable (o el aviso de
    // que no hay red); el Wi-Fi tiene su pastilla aparte, que es la que se enciende y apaga.
    readonly property var kinds: {
        const k = [], n = system.network;
        // La campana va primero: siempre está en el mismo lugar aunque aparezcan otros módulos.
        if (notify && notify.available) k.push("notifications");
        if (media && media.available) k.push("media");
        if (stats && stats.available) { k.push("cpu"); k.push("memory"); }
        if (n.available) {
            if ((n.active && n.active.kind === "ethernet") || (!n.active && !n.wifi_present))
                k.push("network");
            if (n.wifi_present) k.push("wifi");
        }
        if (system.bluetooth.available) k.push("bluetooth");
        if (system.audio.available) k.push("volume");
        if (system.battery.available) k.push("battery");
        // Los ajustes rápidos van al final, y solo si hay algo más para ajustar.
        if (k.length > 0) k.push("settings");
        // Con `wanted`, solo esas (cada módulo de la barra pide la suya).
        return wanted ? k.filter(kind => wanted.indexOf(kind) !== -1) : k;
    }

    // Íconos de trazo (Icon.qml, IconPaths.js).
    function icon(name) { return name; }   // el nombre de un ícono (IconPaths.js)

    // Ícono de batería según el nivel (de a 10 %), con la variante de carga.
    function batteryIcon(percent, charging) {
        const level = Math.min(10, Math.floor(percent / 10));
        const discharge = ["battery-empty", "battery-low", "battery-low", "battery-low", "battery-medium", "battery-medium", "battery-medium", "battery-high", "battery-high", "battery-high", "battery-full"];
        const charge = ["battery-charging", "battery-charging", "battery-charging", "battery-charging", "battery-charging", "battery-charging", "battery-charging", "battery-charging", "battery-charging", "battery-charging", "battery-charging"];
        return icon((charging ? charge : discharge)[level]);
    }

    // «2 h 05 min» o «45 min».
    function duration(minutes) {
        return minutes >= 60
            ? Tr.t("bar-duration-hours", { hours: Math.floor(minutes / 60), minutes: String(minutes % 60).padStart(2, "0") })
            : Tr.t("bar-duration-minutes", { minutes: minutes });
    }

    function describe(kind) {
        const c = palette_;
        if (kind === "media") {
            // La nota cuando suena; la pausa (apagada) cuando no. El texto es qué suena.
            const p = media.current;
            if (!p) return { glyph: icon("music"), text: "", bg: c.surface, fg: c.dim };
            const playing = p.state === "playing";
            const by = p.artist ? " – " + p.artist : "";
            // Con carátula, la pastilla la lleva de fondo (oscurecida para que el texto se lea).
            const hasArt = p.art_url !== "";
            return {
                glyph: icon(playing ? "music" : "pause"),
                text: (p.title || p.name) + by,
                art: p.art_url,
                dim: playing ? 0.25 : 0.45,
                bg: hasArt ? c.surface : (playing ? c.accent : c.surface),
                fg: hasArt ? c.text : (playing ? c.base : c.dim)
            };
        }
        if (kind === "cpu" || kind === "memory") {
            // El porcentaje, y en alerta (color de peligro) desde `stats.warn`.
            const percent = kind === "cpu" ? stats.cpu.percent : stats.memory.percent;
            const hot = percent >= stats.warn;
            return {
                glyph: icon(kind === "cpu" ? "cpu" : "memory"),
                text: percent + "%",
                bg: hot ? c.danger : c.surface,
                fg: hot ? c.base : c.text
            };
        }
        if (kind === "settings") return { glyph: icon("sliders"), text: "", bg: c.surface, fg: c.text };
        if (kind === "notifications") {
            // Campana tachada con «no molestar»; llena y con la cantidad si hay notificaciones.
            const n = notify, text = n.count > 0 ? String(n.count) : "";
            if (n.dnd) return { glyph: icon("bell-off"), text: text, bg: c.surface, fg: c.dim };
            if (n.count > 0) return { glyph: icon("bell-dot"), text: text, bg: c.accent, fg: c.base };
            return { glyph: icon("bell"), text: "", bg: c.surface, fg: c.dim };
        }
        if (kind === "battery") {
            const b = system.battery, charging = b.state === "charging";
            const low = b.state === "discharging" && b.percent <= 15;
            // El tiempo restante solo entra si hay lugar.
            const withTime = !compact && b.minutes;
            return {
                glyph: batteryIcon(b.percent, charging),
                text: withTime ? Tr.t("bar-battery-with-time", { percent: b.percent, time: duration(b.minutes) })
                               : b.percent + "%",
                bg: charging || low ? (low ? c.danger : c.accent) : c.surface,
                fg: charging || low ? c.base : (b.state === "discharging" ? c.text : c.accent)
            };
        }
        if (kind === "network") {
            const n = system.network;
            if (!n.active) return { glyph: icon("wifi-off"), text: Tr.t("bar-network-none"), bg: c.surface, fg: c.danger };
            return {
                glyph: icon("ethernet"),
                text: Tr.t("bar-network-ethernet"),
                bg: c.surface,
                fg: n.connectivity === "full" ? c.accent : c.danger
            };
        }
        if (kind === "wifi") {
            const n = system.network, link = n.active && n.active.kind === "wifi" ? n.active : null;
            if (!n.wifi_enabled) return { glyph: icon("wifi-off"), text: "", bg: c.surface, fg: c.dim };
            if (!link) return { glyph: icon("wifi"), text: Tr.t("bar-wifi-name"), bg: c.surface, fg: c.dim };
            return {
                glyph: icon("wifi"),
                text: link.name,
                bg: c.surface,
                fg: n.connectivity === "full" ? c.accent : c.danger
            };
        }
        if (kind === "bluetooth") {
            const b = system.bluetooth;
            if (!b.powered) return { glyph: icon("bluetooth-off"), text: "", bg: c.surface, fg: c.dim };
            if (b.connected.length === 0)
                return { glyph: icon("bluetooth"), text: "", bg: c.surface, fg: c.text };
            const d = b.connected[0];
            return {
                glyph: icon("bluetooth"),
                text: d.name + (d.battery !== null && d.battery !== undefined ? " " + d.battery + "%" : ""),
                bg: c.accent,
                fg: c.base
            };
        }
        const a = system.audio;
        if (a.muted || a.volume === 0)
            return { glyph: icon("volume-off"), text: a.muted ? "" : "0%", bg: c.surface, fg: c.dim };
        return {
            glyph: icon(a.volume < 34 ? "volume-low" : (a.volume < 67 ? "volume-medium" : "volume-high")),
            text: a.volume + "%",
            bg: c.accent,
            fg: c.base
        };
    }

    component Pill: Rectangle {
        id: pill
        required property string kind
        readonly property var info: root.describe(kind)
        readonly property bool showText: info.text !== ""
            && !root.vertical && (kind === "volume" || kind === "battery" || kind === "notifications" || !root.compact)

        implicitHeight: 24
        implicitWidth: content.implicitWidth + (showText ? 20 : 14)
        width: root.vertical ? 24 : implicitWidth
        radius: Style.r(12)
        color: info.bg

        // La carátula de fondo, recortada con las esquinas de la pastilla.
        readonly property bool hasArt: info.art !== undefined && info.art !== ""
        Item {
            id: artLayer
            anchors.fill: parent
            visible: pill.hasArt && artSource.status === Image.Ready
            layer.enabled: true
            layer.effect: MultiEffect {
                maskEnabled: true
                maskSource: artMask
                maskThresholdMin: 0.5
                maskSpreadAtMin: 1.0
            }
            Image {
                id: artSource
                anchors.fill: parent
                source: pill.hasArt ? pill.info.art : ""
                fillMode: Image.PreserveAspectCrop
                asynchronous: true
                sourceSize: Qt.size(240, 240)
            }
            // Oscurece la carátula para que el texto se lea.
            Rectangle {
                anchors.fill: parent
                color: "black"
                opacity: pill.info.dim || 0.5
            }
        }
        Item {
            id: artMask
            anchors.fill: parent
            visible: false
            layer.enabled: true
            layer.smooth: true
            Rectangle {
                anchors.fill: parent
                radius: pill.radius
                color: "black"
            }
        }

        Row {
            id: content
            anchors.centerIn: parent
            spacing: 5
            Icon {
                anchors.verticalCenter: parent.verticalCenter
                name: pill.info.glyph
                color: pill.info.fg
                size: 14
            }
            Text {
                anchors.verticalCenter: parent.verticalCenter
                visible: pill.showText
                text: pill.info.text
                color: pill.info.fg
                elide: Text.ElideRight
                width: Math.min(implicitWidth, 150)
                font { family: Fonts.family; pixelSize: 12; bold: true }
            }
        }

        property bool menuOpen: false

        // Los menús se crean solo para la pastilla que los usa.
        LazyLoader {
            active: pill.kind === "wifi"
            WifiMenu {
                anchorItem: pill
                edge: root.edge
                palette_: root.palette_
                foo: root.foo
                open: pill.menuOpen
                onDismissed: pill.menuOpen = false
            }
        }
        LazyLoader {
            active: pill.kind === "cpu" || pill.kind === "memory"
            StatsMenu {
                anchorItem: pill
                edge: root.edge
                palette_: root.palette_
                stats: root.stats
                open: pill.menuOpen
                onDismissed: pill.menuOpen = false
            }
        }
        LazyLoader {
            active: pill.kind === "media"
            MediaMenu {
                anchorItem: pill
                edge: root.edge
                palette_: root.palette_
                media: root.media
                open: pill.menuOpen
                onDismissed: pill.menuOpen = false
            }
        }
        LazyLoader {
            active: pill.kind === "settings"
            QuickSettingsMenu {
                anchorItem: pill
                edge: root.edge
                palette_: root.palette_
                foo: root.foo
                notify: root.notify
                open: pill.menuOpen
                onDismissed: pill.menuOpen = false
            }
        }
        LazyLoader {
            active: pill.kind === "notifications"
            NotificationMenu {
                anchorItem: pill
                edge: root.edge
                palette_: root.palette_
                notify: root.notify
                open: pill.menuOpen
                onDismissed: pill.menuOpen = false
            }
        }
        LazyLoader {
            active: pill.kind === "bluetooth"
            BluetoothMenu {
                anchorItem: pill
                edge: root.edge
                palette_: root.palette_
                foo: root.foo
                open: pill.menuOpen
                onDismissed: pill.menuOpen = false
            }
        }

        MouseArea {
            anchors.fill: parent
            enabled: pill.kind !== "network"
            cursorShape: enabled ? Qt.PointingHandCursor : Qt.ArrowCursor
            onClicked: {
                if (pill.kind === "volume") root.foo.toggleMute();
                else pill.menuOpen = !pill.menuOpen;
            }
            onWheel: wheel => {
                if (pill.kind === "volume") root.foo.changeVolume(wheel.angleDelta.y > 0 ? 5 : -5);
            }
        }
    }

    Row {
        id: row
        visible: !root.vertical
        spacing: 6
        Repeater {
            model: root.vertical ? [] : root.kinds
            delegate: Pill {
                required property string modelData
                kind: modelData
            }
        }
    }

    Column {
        id: column
        visible: root.vertical
        spacing: 6
        Repeater {
            model: root.vertical ? root.kinds : []
            delegate: Pill {
                required property string modelData
                kind: modelData
            }
        }
    }
}
