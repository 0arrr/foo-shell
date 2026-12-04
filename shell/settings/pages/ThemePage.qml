// Página «Temas»: los 12 colores del diseño (con la vista previa), el modo, el tipo de esquema, las letras
// (la de la UI y la monoespaciada de terminal y código) y a qué otras aplicaciones se les pasan los
// colores. Cada color es un tema de foo (`foo theme list`); «Del fondo» es `theme.auto`.
import QtQuick
import "../m3"
import "../../"

Column {
    id: page
    required property var s
    width: parent ? parent.width : 0
    spacing: 20

    Query { id: themes; s: page.s; args: ["theme", "list"] }
    Query { id: walls; s: page.s; args: page.auto ? [] : ["wallpaper", "list", "--colors"] }
    // Las familias monoespaciadas instaladas (`foo theme mono-font list`).
    Query { id: monoQuery; s: page.s; args: ["theme", "mono-font", "list"] }

    readonly property bool auto: s.writer.read("theme.auto", false) === true
    readonly property string mode: s.writer.read("theme.mode", "dark")
    readonly property string style: s.writer.read("theme.style", "material")
    readonly property string name: String(s.writer.read("theme.name", "foo-green")).replace(/-light$/, "")
    // Los colores del diseño, en su orden, con el tema de foo de cada uno.
    readonly property var presets: [
        { id: "foo", label: Tr.t("settings-theme-violet") },
        { id: "foo-blue", label: Tr.t("settings-theme-blue") },
        { id: "foo-green", label: Tr.t("settings-theme-green") },
        { id: "foo-pink", label: Tr.t("settings-theme-pink") },
        { id: "foo-orange", label: Tr.t("settings-theme-orange") },
        { id: "foo-teal", label: Tr.t("settings-theme-teal") },
        { id: "wallpaper", label: Tr.t("settings-theme-wallpaper") },
        { id: "catppuccin-mocha", label: "Catppuccin" },     // i18n: no (nombre propio)
        { id: "tokyo-night", label: "Tokyo Night" },         // i18n: no (nombre propio)
        { id: "nord", label: "Nord" },                       // i18n: no (nombre propio)
        { id: "gruvbox", label: "Gruvbox" },                 // i18n: no (nombre propio)
        { id: "rose-pine", label: "Rosé Pine" }              // i18n: no (nombre propio)
    ]
    function swatch(id) {
        if (id === "wallpaper") {
            if (page.auto) return [page.s.a.p, page.s.a.pc, page.s.a.sc];
            const current = ((walls.value && walls.value.images) || []).find(w => w.current);
            const tint = current && current.tint ? current.tint : page.s.c.high;
            return [tint, Qt.darker(tint, 1.8), Qt.darker(tint, 2.6)];
        }
        const t = (themes.value || []).find(t => t.name === id);
        if (!t) return [page.s.c.high, page.s.c.high, page.s.c.high];
        const c = t.colors;
        return [c.accent, c.primary_container || c.accent, c.secondary_container || c.surface];
    }
    function pick(id) {
        if (id === "wallpaper") { page.s.runner.run(["theme", "auto", "on"], () => {}); return; }
        if (page.auto) page.s.runner.run(["theme", "auto", "off"], () => {});
        const light = page.mode === "light" && (themes.value || []).some(t => t.name === id + "-light");
        page.s.runner.run(["theme", "set", light ? id + "-light" : id], () => {});
    }
    readonly property var fonts: {
        const wanted = ["Roboto Flex", "Roboto", "Inter", "Noto Sans", "Cantarell", "Ubuntu", "DejaVu Sans"];
        const current = String(s.writer.read("theme.font", "Roboto Flex"));
        const list = wanted.filter(f => Fonts.installed.indexOf(f) >= 0 || f === current);
        if (list.indexOf(current) < 0) list.unshift(current);
        return list.map(f => ({ value: f, label: f }));
    }
    // La letra de las terminales y el código: «Sin elegir» (foo no opina) y las monoespaciadas instaladas.
    readonly property var monoFonts: {
        const current = String(s.writer.read("theme.mono_font", ""));
        const list = ((monoQuery.value && monoQuery.value.fonts) || []).slice();
        if (current !== "" && list.indexOf(current) < 0) list.unshift(current);
        return [{ value: "", label: Tr.t("settings-theme-mono-typeface-default") }]
            .concat(list.map(f => ({ value: f, label: f })));
    }

    Card {
        c: page.s.c
        padded: true
        spacing: 16
        Label { text: Tr.t("settings-theme-colors"); size: 16; weight: Font.Medium; color: page.s.c.onSurface }
        Grid {
            id: presetGrid
            width: parent.width
            columns: 6
            spacing: 10
            readonly property real cell: (width - 50) / 6
            Repeater {
                model: page.presets
                Control {
                    id: preset
                    required property var modelData
                    readonly property bool on: modelData.id === "wallpaper" ? page.auto : (!page.auto && page.name === modelData.id)
                    readonly property var colors: page.swatch(modelData.id)
                    c: page.s.c
                    radius: Style.r(20)
                    width: presetGrid.cell
                    height: presetColumn.implicitHeight + 29
                    accessibleName: modelData.label
                    Accessible.checkable: true
                    Accessible.checked: on
                    onClicked: page.pick(modelData.id)
                    Rectangle {
                        anchors.fill: parent
                        radius: Style.r(20)
                        color: preset.hovered ? Qt.lighter(page.s.c.low, 1.15) : page.s.c.low
                        border.width: 2
                        border.color: preset.on ? preset.colors[0] : "transparent"
                    }
                    Column {
                        id: presetColumn
                        anchors.centerIn: parent
                        spacing: 8
                        Row {
                            anchors.horizontalCenter: parent.horizontalCenter
                            spacing: 4
                            Repeater {
                                model: preset.colors
                                Rectangle { required property color modelData; width: 22; height: 22; radius: Style.r(11); color: modelData }
                            }
                        }
                        Label { anchors.horizontalCenter: parent.horizontalCenter; text: preset.modelData.label; size: 12; color: page.s.c.onSurface }
                    }
                }
            }
        }
        // La vista previa: con los colores del tema en uso.
        Rectangle {
            width: parent.width
            height: previewColumn.implicitHeight + 32
            radius: Style.r(20)
            color: page.s.c.low
            Column {
                id: previewColumn
                x: 16; y: 16
                width: parent.width - 32
                spacing: 12
                Label { text: Tr.t("settings-theme-preview"); size: 13; color: page.s.c.variant }
                Item {
                    width: parent.width
                    height: 40
                    Row {
                        id: previewButtons
                        spacing: 10
                        Rectangle {
                            width: b1.implicitWidth + 48; height: 40; radius: Style.r(20); color: page.s.a.p
                            Label { id: b1; anchors.centerIn: parent; text: Tr.t("settings-theme-preview-button"); size: 14; weight: Font.Medium; color: page.s.a.op }
                        }
                        Rectangle {
                            width: b2.implicitWidth + 48; height: 40; radius: Style.r(20); color: page.s.a.sc
                            Label { id: b2; anchors.centerIn: parent; text: Tr.t("settings-theme-preview-tonal"); size: 14; weight: Font.Medium; color: page.s.a.osc }
                        }
                        Rectangle {
                            anchors.verticalCenter: parent.verticalCenter
                            width: 52; height: 32; radius: Style.r(16); color: page.s.a.p
                            Rectangle { x: 24; anchors.verticalCenter: parent.verticalCenter; width: 24; height: 24; radius: Style.r(12); color: page.s.a.op }
                        }
                    }
                    Rectangle {
                        anchors.left: previewButtons.right
                        anchors.leftMargin: 10
                        anchors.right: parent.right
                        anchors.verticalCenter: parent.verticalCenter
                        height: 16; radius: Style.r(8); color: Style.pixel ? "transparent" : page.s.a.sc; clip: true
                        PixelBlocks { anchors.fill: parent; ratio: 0.6; on: page.s.a.p; off: page.s.a.sc }
                        Rectangle { visible: !Style.pixel; width: parent.width * 0.6; height: 16; radius: Style.r(8); color: page.s.a.p }
                    }
                }
                Row {
                    width: parent.width
                    spacing: 6
                    Repeater {
                        model: [page.s.a.p, page.s.a.pc, page.s.a.sc, page.s.c.tc, page.s.c.notch]
                        Rectangle { required property color modelData; width: (previewColumn.width - 24) / 5; height: 28; radius: Style.r(8); color: modelData }
                    }
                }
            }
        }
    }

    Card {
        c: page.s.c
        title: Tr.t("settings-theme-appearance")
        // El estilo de toda la UI (`theme.style`, docs/adr/0044-glass-and-pixel-styles.md): aparte de los
        // colores. En pixel art avisa si falta la letra de píxeles.
        SegRow {
            s: page.s
            label: Tr.t("settings-theme-style")
            desc: page.style === "pixel" && Fonts.installed.indexOf(Style.pixelFamily) < 0
                ? Tr.t("settings-theme-style-pixel-font-missing", { font: Style.pixelFamily })
                : Tr.t("settings-theme-style-desc")
            current: page.style
            options: [{ value: "material", label: Tr.t("settings-theme-style-material") },
                { value: "glass", label: Tr.t("settings-theme-style-glass") },
                { value: "pixel", label: Tr.t("settings-theme-style-pixel") }]
            onPicked: value => page.s.runner.run(["theme", "style", value], () => {})
        }
        SegRow {
            s: page.s
            label: Tr.t("settings-theme-mode-label")
            current: page.mode
            options: [{ value: "dark", label: Tr.t("settings-theme-mode-dark") },
                { value: "light", label: Tr.t("settings-theme-mode-light") },
                { value: "auto", label: Tr.t("settings-theme-mode-automatic") }]
            onPicked: value => page.s.runner.run(["theme", "mode", value], () => {})
        }
        ValueRow {
            s: page.s; key: "theme.scheme"; fallback: "tonal-spot"
            label: Tr.t("settings-theme-scheme-type"); desc: Tr.t("settings-theme-scheme-desc")
            options: [["tonal-spot", "settings-theme-scheme-tonal-spot"], ["content", "settings-theme-scheme-content"],
                ["expressive", "settings-theme-scheme-expressive"], ["fidelity", "settings-theme-scheme-fidelity"],
                ["fruit-salad", "settings-theme-scheme-fruit-salad"], ["monochrome", "settings-theme-scheme-monochrome"],
                ["neutral", "settings-theme-scheme-neutral"], ["rainbow", "settings-theme-scheme-rainbow"]]
                .map(o => ({ value: o[0], label: Tr.t(o[1]) }))
        }
        ValueRow {
            s: page.s; key: "theme.font"; fallback: "Roboto Flex"
            label: Tr.t("settings-theme-typeface")
            options: page.fonts
            onPicked: value => page.s.runner.run(["theme", "font", value], () => {})
        }
        ValueRow {
            s: page.s; key: "theme.mono_font"; fallback: ""
            label: Tr.t("settings-theme-mono-typeface"); desc: Tr.t("settings-theme-mono-typeface-desc")
            options: page.monoFonts
            onPicked: value => page.s.runner.run(["theme", "mono-font", value === "" ? "reset" : value], () => {})
        }
        SwitchRow {
            s: page.s; key: "theme.apps"; fallback: true
            label: Tr.t("settings-theme-apps"); desc: Tr.t("settings-theme-apps-desc")
        }
    }

    Card {
        c: page.s.c
        title: Tr.t("settings-theme-other-apps")
        SwitchRow { s: page.s; key: "theme.targets.gtk"; fallback: true; label: Tr.t("settings-theme-gtk"); desc: Tr.t("settings-theme-gtk-desc") }
        SwitchRow { s: page.s; key: "theme.targets.qt"; fallback: true; label: Tr.t("settings-theme-qt"); desc: Tr.t("settings-theme-qt-desc") }
        SwitchRow { s: page.s; key: "theme.targets.kitty"; fallback: true; label: Tr.t("settings-theme-kitty"); desc: Tr.t("settings-theme-kitty-desc") }
        SwitchRow { s: page.s; key: "theme.targets.foot"; fallback: false; label: Tr.t("settings-theme-foot") }
        SwitchRow { s: page.s; key: "theme.targets.nvim"; fallback: true; label: Tr.t("settings-theme-nvim"); desc: Tr.t("settings-theme-nvim-desc") }
        SwitchRow {
            s: page.s; key: "theme.targets.borders"; fallback: true
            label: Tr.t("settings-theme-borders", { compositor: page.s.compositorName })
            desc: Tr.t("settings-theme-borders-desc")
        }
    }
}
