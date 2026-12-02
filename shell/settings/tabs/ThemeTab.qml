// Ajustes del tema: un tema con nombre, o colores sacados del fondo de pantalla, y colores sueltos.
import QtQuick
import Quickshell
import Quickshell.Io
import "../controls"
import "../../"

Column {
    id: root
    required property var writer
    required property var palette_
    width: parent ? parent.width : 0

    readonly property bool auto: writer.read("theme.auto", false) === true
    readonly property string current: String(writer.read("theme.name", "foo-green"))
    // Los temas disponibles, de `foo theme list --json`.
    property var themes: []
    readonly property var resolved: writer.foo.theme && writer.foo.theme.colors ? writer.foo.theme.colors : ({})

    Process {
        id: lister
        command: [root.writer.fuBin, "theme", "list", "--json"]
        running: true
        stdout: StdioCollector {
            onStreamFinished: {
                try { root.themes = JSON.parse(text); } catch (e) { root.themes = []; }
            }
        }
    }

    // Familias para elegir sin escribir: las sans-serif comunes que estén instaladas (Roboto Flex, la
    // del diseño, primero) y después las monoespaciadas de `fc-list`.
    readonly property var preferredFonts: ["Roboto Flex", "Roboto", "Inter", "Noto Sans", "Adwaita Sans", "Cantarell", "Ubuntu", "Fira Sans"]   // i18n: no (familias)
    property var monoFonts: []
    readonly property var fonts: preferredFonts.filter(f => Fonts.installed.indexOf(f) !== -1).concat(monoFonts).slice(0, 18)
    Process {
        command: ["fc-list", ":spacing=mono", "family"]
        running: true
        stdout: StdioCollector {
            onStreamFinished: {
                const seen = {};
                for (const line of text.split("\n")) {
                    const family = line.split(",")[0].trim();
                    if (family !== "" && !family.endsWith("Propo") && !family.endsWith("Mono Propo")) seen[family] = true;
                }
                root.monoFonts = Object.keys(seen).sort((a, b) => a.localeCompare(b)).slice(0, 10);
            }
        }
    }

    SectionTitle { palette_: root.palette_; text: Tr.t("settings-theme-section-theme") }
    Flow {
        width: parent.width
        spacing: 10
        bottomPadding: 6
        opacity: root.auto ? 0.4 : 1
        Repeater {
            model: root.themes
            delegate: Rectangle {
                id: card
                required property var modelData
                readonly property bool selected: !root.auto && root.current === modelData.name
                width: 168
                height: 66
                radius: 12
                color: modelData.colors.base
                border.width: selected ? 2 : 1
                border.color: selected ? root.palette_.accent : root.palette_.surface

                Text {
                    x: 12; y: 10
                    text: card.modelData.name
                    color: card.modelData.colors.text
                    font { family: Fonts.family; pixelSize: 12; bold: true }
                }
                Row {
                    x: 12
                    y: 38
                    spacing: 5
                    Repeater {
                        model: ["surface", "accent", "text", "dim", "danger"]
                        delegate: Rectangle {
                            required property string modelData
                            width: 20; height: 14; radius: 7
                            color: card.modelData.colors[modelData]
                        }
                    }
                }
                MouseArea {
                    anchors.fill: parent
                    cursorShape: Qt.PointingHandCursor
                    onClicked: root.writer.run(["theme", "set", card.modelData.name])
                }
            }
        }
    }
    Text {
        visible: root.auto
        width: parent.width
        wrapMode: Text.WordWrap
        text: Tr.t("settings-theme-auto-on-hint")
        color: root.palette_.dim
        font { family: Fonts.family; pixelSize: 11 }
    }

    SectionTitle { palette_: root.palette_; text: Tr.t("settings-theme-section-wallpaper-colors") }
    SettingToggle {
        palette_: root.palette_; writer: root.writer; key: "theme.auto"
        title: Tr.t("settings-theme-auto")
        hint: Tr.t("settings-theme-auto-hint")
    }
    SettingChoice {
        palette_: root.palette_; writer: root.writer; key: "theme.mode"
        title: Tr.t("settings-theme-mode")
        options: [{ value: "dark", label: Tr.t("settings-theme-mode-dark") }, { value: "light", label: Tr.t("settings-theme-mode-light") }, { value: "auto", label: Tr.t("settings-theme-mode-auto") }]
        dimmed: !root.auto
    }
    SettingChoice {
        palette_: root.palette_; writer: root.writer; key: "theme.scheme"
        title: Tr.t("settings-theme-scheme")
        hint: Tr.t("settings-theme-scheme-hint")
        options: ["tonal-spot", "vibrant", "expressive", "fidelity", "content", "fruit-salad", "rainbow", "neutral", "monochrome"].map(s => ({ value: s, label: s }))
        dimmed: !root.auto
    }

    SectionTitle { palette_: root.palette_; text: Tr.t("settings-theme-section-windows") }
    SettingSlider {
        palette_: root.palette_; writer: root.writer; key: "theme.radius"
        title: Tr.t("settings-theme-radius")
        hint: Tr.t("settings-theme-radius-hint")
        from: 0; to: 32; unitId: "pixels"; fallback: 12
        live: false
    }

    SectionTitle { palette_: root.palette_; text: Tr.t("settings-theme-section-typography") }
    SettingText {
        palette_: root.palette_; writer: root.writer; key: "theme.font"
        title: Tr.t("settings-theme-font")
        hint: Tr.t("settings-theme-font-hint")
        placeholder: "Roboto Flex"
    }
    Flow {
        width: parent.width
        spacing: 6
        bottomPadding: 6
        Repeater {
            model: root.fonts
            delegate: Rectangle {
                id: fontChip
                required property string modelData
                readonly property bool selected: String(root.writer.read("theme.font", "Roboto Flex")) === modelData
                width: fontLabel.implicitWidth + 22
                height: 28
                radius: 14
                color: selected ? root.palette_.accent : "transparent"
                border.width: selected ? 0 : 1
                border.color: root.palette_.surface
                Text {
                    id: fontLabel
                    anchors.centerIn: parent
                    text: fontChip.modelData
                    color: fontChip.selected ? root.palette_.base : root.palette_.text
                    font { family: fontChip.modelData; pixelSize: 12 }
                }
                MouseArea {
                    anchors.fill: parent
                    cursorShape: Qt.PointingHandCursor
                    onClicked: root.writer.set("theme.font", fontChip.modelData)
                }
            }
        }
    }

    SectionTitle { palette_: root.palette_; text: Tr.t("settings-theme-section-colors") }
    Text {
        width: parent.width
        wrapMode: Text.WordWrap
        bottomPadding: 6
        text: Tr.t("settings-theme-colors-help")
        color: root.palette_.dim
        font { family: Fonts.family; pixelSize: 11 }
    }
    Repeater {
        model: [
            { key: "base", title: Tr.t("settings-theme-color-base") }, { key: "surface", title: Tr.t("settings-theme-color-surface") },
            { key: "accent", title: Tr.t("settings-theme-color-accent") }, { key: "text", title: Tr.t("settings-theme-color-text") },
            { key: "dim", title: Tr.t("settings-theme-color-dim") }, { key: "danger", title: Tr.t("settings-theme-color-danger") }
        ]
        delegate: SettingColor {
            required property var modelData
            palette_: root.palette_; writer: root.writer
            key: "theme." + modelData.key
            title: modelData.title
            shownColor: root.resolved[modelData.key] || "#000000"
        }
    }
    Item { width: 1; height: 8 }
    ActionButton {
        palette_: root.palette_
        label: Tr.t("settings-theme-reset")
        onClicked: root.writer.run(["theme", "reset"])
    }
}
