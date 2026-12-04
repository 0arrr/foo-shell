// El contenido de la ventana de ajustes, copiado del artboard «Configuración» (1280×800): a la izquierda
// la navegación (272, surfaceContainerLow) con las 14 páginas del diseño y, a la derecha, la página
// elegida con su título, sus tarjetas y el aviso de abajo. Solo dibuja: lee la configuración con
// `writer.read`, la cambia con `writer.set` y todo lo demás lo pide a `foo … --json` con `runner`
// (docs/settings.md, docs/adr/0009-identical-to-design.md). No usa Quickshell: así la hoja de pruebas
// (settings-sheet.qml) lo dibuja sin sesión.
import QtQuick
import "m3"
import "pages"
// Las páginas extra se cargan por ruta (extraPage), pero este import tiene que estar: Quickshell solo
// arma el qmldir de las carpetas a las que llega por un `import`, y sin él las de `tabs/` no encuentran
// sus tipos (`../controls`, los de su carpeta) y salen vacías («SettingToggle is not a type»).
import "tabs"
import "SettingsIcons.js" as Icons
import "../"

Rectangle {
    id: root

    required property var foo          // FooClient (config, system, snapshot, act, openSettings…)
    required property var colors       // Theme.colors
    required property var writer       // read(key, fallback), set(key, value), run(args, key)
    required property var runner       // json(args, callback(data, error)), run(args, callback(ok, text))
    property string page: "bar"
    property var stats: null           // StatsClient (la vista previa de la barra)
    property var media: null           // MediaClient (la vista previa de la barra)
    property string home: ""           // para mostrar las carpetas con «~»
    readonly property string compositorName: {
        const name = (foo.snapshot && foo.snapshot.compositor) || "";
        return name === "niri" ? "niri" : (name === "hyprland" ? "Hyprland" : name);   // i18n: no (nombres propios)
    }

    // Los colores con los nombres del diseño (`c` y `a` del artboard).
    readonly property var c: ({
        bg: colors.base, low: colors.surfaceContainerLow, card: colors.surfaceContainer,
        pill: colors.surfaceContainerHigh, high: colors.surfaceContainerHighest,
        desk: Qt.tint(colors.base, Qt.alpha(colors.primary, 0.03)),
        onSurface: colors.onSurface, variant: colors.onSurfaceVariant, outline: colors.outline,
        outlineVariant: colors.outlineVariant, tc: colors.tertiaryContainer, otc: colors.onTertiaryContainer,
        notch: colors.surfaceContainerLowest, onNotch: colors.onSurface,
        inverse: colors.inverseSurface, onInverse: colors.inverseOnSurface,
        ec: colors.errorContainer, oec: colors.onErrorContainer, secondary: colors.secondary
    })
    readonly property var a: ({
        p: colors.primary, op: colors.onPrimary, pc: colors.primaryContainer, opc: colors.onPrimaryContainer,
        sc: colors.secondaryContainer, osc: colors.onSecondaryContainer, inv: colors.inversePrimary
    })

    // Lo que está en el diseño, en su orden; después de `network` y de `launcher` va un separador.
    readonly property var designPages: [
        "bar", "display", "theme", "wallpaper", "dock", "network", "bluetooth", "sound", "notifications",
        "launcher", "power", "lock", "keys", "about"
    ]
    // Lo que el diseño no tiene: solo con `settings.extra_pages`.
    readonly property bool extras: writer.read("settings.extra_pages", false) === true
    readonly property var extraPages: ["foodies", "animations", "system", "rgb"]
    readonly property var pages: extras ? designPages.concat(extraPages) : designPages

    function title(id) {
        switch (id) {
        case "bar": return Tr.t("settings-page-bar");
        case "display": return Tr.t("settings-page-display");
        case "theme": return Tr.t("settings-page-theme");
        case "wallpaper": return Tr.t("settings-page-wallpaper");
        case "dock": return Tr.t("settings-page-dock");
        case "network": return Tr.t("settings-page-network");
        case "bluetooth": return Tr.t("settings-page-bluetooth");
        case "sound": return Tr.t("settings-page-sound");
        case "notifications": return Tr.t("settings-page-notifications");
        case "launcher": return Tr.t("settings-page-launcher");
        case "power": return Tr.t("settings-page-power");
        case "lock": return Tr.t("settings-page-lock");
        case "keys": return Tr.t("settings-page-keys");
        case "about": return Tr.t("settings-page-about");
        case "foodies": return Tr.t("settings-tab-foodies");
        case "animations": return Tr.t("settings-tab-animations");
        case "system": return Tr.t("settings-tab-system");
        case "rgb": return Tr.t("settings-tab-rgb");
        }
        return id;
    }
    function subtitle(id) {
        switch (id) {
        case "bar": return Tr.t("settings-page-bar-subtitle");
        case "display": return Tr.t("settings-page-display-subtitle");
        case "theme": return Tr.t("settings-page-theme-subtitle");
        case "wallpaper": return Tr.t("settings-page-wallpaper-subtitle");
        case "dock": return Tr.t("settings-page-dock-subtitle");
        case "network": return Tr.t("settings-page-network-subtitle");
        case "bluetooth": return Tr.t("settings-page-bluetooth-subtitle");
        case "sound": return Tr.t("settings-page-sound-subtitle");
        case "notifications": return Tr.t("settings-page-notifications-subtitle");
        case "launcher": return Tr.t("settings-page-launcher-subtitle");
        case "power": return Tr.t("settings-page-power-subtitle");
        case "lock": return Tr.t("settings-page-lock-subtitle");
        case "keys": return Tr.t("settings-page-keys-subtitle");
        case "about": return Tr.t("settings-page-about-subtitle");
        case "rgb": return Tr.t("settings-page-rgb-subtitle");
        }
        return "";
    }

    color: c.bg
    Accessible.role: Accessible.Window
    Accessible.name: Tr.t("settings-title")

    // Como en el diseño (una columna flex que no entra en 800 px), los botones se achican lo que haga
    // falta para que la navegación entre en el alto de la ventana, hasta 36 px.
    readonly property int dividers: pages.filter(p => p === "network" || p === "launcher" || p === extraPages[0]).length
    readonly property real navItemHeight: {
        const natural = 62 + 2 + pages.length * 48 + (pages.length - 1) * 2 + dividers * 19;
        const overflow = natural - (height - 40);
        return overflow <= 0 ? 48 : Math.max(36, 48 - overflow * 48 / (pages.length * 48 + dividers));
    }

    // ---- navegación ----
    Rectangle {
        id: nav
        width: 272
        height: parent.height
        color: root.c.low
        Accessible.role: Accessible.PageTabList
        Accessible.name: Tr.t("settings-sections")

        Flickable {
            anchors.fill: parent
            contentHeight: navColumn.implicitHeight + 40
            boundsBehavior: Flickable.StopAtBounds
            clip: true

            Column {
                id: navColumn
                x: 12
                y: 20
                width: parent.width - 24
                spacing: 2

                Item {
                    width: parent.width
                    height: 62
                    Rectangle {
                        id: brandIcon
                        x: 16; y: 4
                        width: 40; height: 40; radius: Style.r(14)
                        color: root.a.pc
                        PathIcon { anchors.centerIn: parent; path: Icons.GEAR; size: 22; color: root.a.opc }
                    }
                    Label {
                        anchors.left: brandIcon.right
                        anchors.leftMargin: 12
                        anchors.verticalCenter: brandIcon.verticalCenter
                        text: Tr.t("settings-title")
                        size: 22
                        weight: Font.Medium
                        color: root.c.onSurface
                    }
                }

                Repeater {
                    model: root.pages
                    Column {
                        id: navEntry
                        required property string modelData
                        width: navColumn.width
                        spacing: 2
                        readonly property bool divider: modelData === "network" || modelData === "launcher"
                            || modelData === root.extraPages[0]

                        Item {
                            visible: navEntry.divider
                            width: parent.width
                            height: 17
                            Rectangle { x: 16; y: 8; width: parent.width - 32; height: 1; color: root.c.outlineVariant }
                        }
                        Control {
                            id: navItem
                            readonly property bool current: root.page === navEntry.modelData
                            c: root.c
                            radius: Style.r(24)
                            width: parent.width
                            height: root.navItemHeight
                            accessibleName: root.title(navEntry.modelData)
                            Accessible.role: Accessible.PageTab
                            Accessible.selected: current
                            onClicked: root.page = navEntry.modelData

                            Rectangle {
                                anchors.fill: parent
                                radius: Style.r(24)
                                // Pixel art (artboard SettingsPixel): la elegida en `primary` lleno, con borde.
                                color: Style.pixel
                                    ? (navItem.current ? root.a.p : (navItem.hovered ? root.a.sc : "transparent"))
                                    : (navItem.current ? (navItem.hovered ? Qt.lighter(root.a.sc, 1.15) : root.a.sc) : "transparent")
                                border.width: Style.pixel && navItem.current ? Style.edgeWidth : 0
                                border.color: root.c.outline
                                Behavior on color { ColorAnimation { duration: Motion.enabled ? Motion.cap(160) : 0 } }
                            }
                            Row {
                                anchors.left: parent.left
                                anchors.leftMargin: 16
                                anchors.verticalCenter: parent.verticalCenter
                                spacing: 14
                                readonly property color fg: navItem.current ? (Style.pixel ? root.a.op : root.a.osc) : root.c.onSurface
                                PathIcon {
                                    anchors.verticalCenter: parent.verticalCenter
                                    path: Icons.get(navEntry.modelData)
                                    size: 20
                                    color: navItem.hovered ? Qt.lighter(parent.fg, 1.15) : parent.fg
                                }
                                Label {
                                    anchors.verticalCenter: parent.verticalCenter
                                    text: root.title(navEntry.modelData)
                                    size: 14
                                    weight: navItem.current ? Font.DemiBold : Font.Medium
                                    color: navItem.hovered ? Qt.lighter(parent.fg, 1.15) : parent.fg
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    // ---- la página ----
    Flickable {
        id: main
        anchors.left: nav.right
        anchors.right: parent.right
        anchors.top: parent.top
        anchors.bottom: parent.bottom
        contentHeight: pageColumn.implicitHeight + 28 + 40
        boundsBehavior: Flickable.StopAtBounds
        clip: true

        Column {
            id: pageColumn
            x: 40
            y: 28
            width: main.width - 80
            spacing: 20
            // Al cambiar de página, la nueva entra con un fundido corto y sube unos píxeles
            // (`animations.tabs`).
            transform: Translate { id: pageShift }

            Item {
                width: parent.width
                height: heading.implicitHeight
                Column {
                    id: heading
                    spacing: 4
                    Label {
                        text: root.title(root.page)
                        size: 32
                        height: 40
                        topPadding: 4
                        color: root.c.onSurface
                        Accessible.role: Accessible.Heading
                        Accessible.ignored: false
                    }
                    Label { text: root.subtitle(root.page); size: 14; color: root.c.variant; visible: text !== "" }
                }
                Label {
                    anchors.right: parent.right
                    anchors.bottom: parent.bottom
                    visible: root.page === "bar" || root.page === "theme"
                    text: Tr.t("settings-applies-instantly")
                    size: 12
                    color: root.c.variant
                }
            }

            Loader {
                id: pageLoader
                width: parent.width
                sourceComponent: {
                    switch (root.page) {
                    case "bar": return barPage;
                    case "display": return displayPage;
                    case "theme": return themePage;
                    case "wallpaper": return wallpaperPage;
                    case "dock": return dockPage;
                    case "network": return networkPage;
                    case "bluetooth": return bluetoothPage;
                    case "sound": return soundPage;
                    case "notifications": return notificationsPage;
                    case "launcher": return launcherPage;
                    case "power": return powerPage;
                    case "lock": return lockPage;
                    case "keys": return keysPage;
                    case "about": return aboutPage;
                    // RGB es extra pero va como las del diseño: necesita `runner` (foo rgb).
                    case "rgb": return rgbPage;
                    }
                    return root.extraFiles[root.page] ? extraPage : barPage;
                }
            }
        }
    }

    onPageChanged: if (Motion.tabsMs > 0) pageFade.restart()
    ParallelAnimation {
        id: pageFade
        NumberAnimation { target: pageColumn; property: "opacity"; from: 0; to: 1; duration: Motion.tabsMs; easing.type: Motion.easeIn; easing.bezierCurve: Motion.curve }
        NumberAnimation { target: pageShift; property: "y"; from: Motion.slide; to: 0; duration: Motion.tabsMs; easing.type: Motion.easeIn; easing.bezierCurve: Motion.curve }
    }

    // El aviso de abajo (el de «¿Mantener esta configuración?» de la pantalla), pegado al borde.
    Toast {
        id: toast
        c: root.c
        a: root.a
        visible: pageLoader.item && pageLoader.item.toastText !== undefined && pageLoader.item.toastText !== ""
        text: visible ? pageLoader.item.toastText : ""
        actions: visible ? pageLoader.item.toastActions : []
        anchors.horizontalCenter: main.horizontalCenter
        anchors.bottom: parent.bottom
        anchors.bottomMargin: 40
    }

    Component { id: barPage; BarPage { s: root } }
    Component { id: displayPage; DisplayPage { s: root } }
    Component { id: themePage; ThemePage { s: root } }
    Component { id: wallpaperPage; WallpaperPage { s: root } }
    Component { id: dockPage; DockPage { s: root } }
    Component { id: networkPage; NetworkPage { s: root } }
    Component { id: bluetoothPage; BluetoothPage { s: root } }
    Component { id: soundPage; SoundPage { s: root } }
    Component { id: notificationsPage; NotificationsPage { s: root } }
    Component { id: launcherPage; LauncherPage { s: root } }
    Component { id: powerPage; PowerPage { s: root } }
    Component { id: lockPage; LockPage { s: root } }
    Component { id: keysPage; KeysPage { s: root } }
    Component { id: aboutPage; AboutPage { s: root } }
    Component { id: rgbPage; RgbPage { s: root } }
    // Las páginas extra, en una tarjeta (solo con settings.extra_pages). Se cargan por ruta: usan
    // Quickshell y así la hoja de pruebas no las necesita.
    readonly property var extraFiles: ({
        foodies: "tabs/FoodiesTab.qml", animations: "tabs/AnimationsTab.qml", system: "tabs/SystemTab.qml"
    })
    Component {
        id: extraPage
        Card {
            c: root.c
            padded: true
            Loader {
                id: extraLoader
                width: parent.width
                function load() { setSource(root.extraFiles[root.page], { writer: root.writer, palette_: root.colors }) }
                Component.onCompleted: load()
            }
            // De una página extra a otra, el Loader de la página no cambia de componente (es extraPage
            // las dos veces) y no se vuelve a crear: sin esto quedaba el título nuevo con la página vieja.
            Connections {
                target: root
                function onPageChanged() { if (root.extraFiles[root.page]) extraLoader.load() }
            }
        }
    }
}
