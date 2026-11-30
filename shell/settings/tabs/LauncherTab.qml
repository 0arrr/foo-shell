// Ajustes del lanzador de aplicaciones.
import QtQuick
import "../controls"
import "../../"

Column {
    id: root
    required property var writer
    required property var palette_
    width: parent ? parent.width : 0

    readonly property bool files: writer.read("launcher.files.enabled", true) === true

    SectionTitle { palette_: root.palette_; text: Tr.t("settings-launcher-section-launcher") }
    SettingText {
        palette_: root.palette_; writer: root.writer; key: "launcher.terminal"
        title: Tr.t("settings-launcher-terminal")
        hint: Tr.t("settings-launcher-terminal-hint")
        placeholder: "kitty"
    }
    SettingSlider {
        palette_: root.palette_; writer: root.writer; key: "launcher.results"
        title: Tr.t("settings-launcher-results"); hint: Tr.t("settings-launcher-results-hint")
        from: 3; to: 15; fallback: 8
    }

    SectionTitle { palette_: root.palette_; text: Tr.t("settings-launcher-section-files") }
    SettingToggle {
        palette_: root.palette_; writer: root.writer; key: "launcher.files.enabled"
        title: Tr.t("settings-launcher-files")
        hint: Tr.t("settings-launcher-files-hint")
        fallback: true
    }
    SettingText {
        palette_: root.palette_; writer: root.writer; key: "launcher.files.roots"
        title: Tr.t("settings-launcher-files-roots")
        hint: Tr.t("settings-launcher-files-roots-hint")
        placeholder: Tr.t("settings-launcher-files-roots-placeholder")
        fieldWidth: 300
        list: true
        dimmed: !root.files
    }
}
