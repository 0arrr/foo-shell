// Ajustes de los foodies: las mascotas animadas que muestran qué hace cada agente de IA (una por
// agente; los subagentes son crías). Dónde se ven: parados sobre el dock en una esquina de la pantalla
// y en la barra (mini-foodies y el panel de agentes). Ver docs/agents.md.
import QtQuick
import "../controls"
import "../../"

Column {
    id: root
    required property var writer
    required property var palette_
    width: parent ? parent.width : 0

    readonly property bool enabled_: writer.read("foodies.enabled", true) === true
    readonly property bool dock: writer.read("foodies.dock", true) === true

    SectionTitle { palette_: root.palette_; text: Tr.t("settings-foodies-section-foodies") }
    SettingToggle {
        palette_: root.palette_; writer: root.writer; key: "foodies.enabled"
        title: Tr.t("settings-foodies-enabled"); hint: Tr.t("settings-foodies-enabled-hint")
        fallback: true
    }
    SettingToggle {
        palette_: root.palette_; writer: root.writer; key: "foodies.connect_agents"
        title: Tr.t("settings-foodies-connect-agents"); hint: Tr.t("settings-foodies-connect-agents-hint")
        fallback: true
    }

    SectionTitle { palette_: root.palette_; text: Tr.t("settings-foodies-section-dock") }
    SettingToggle {
        palette_: root.palette_; writer: root.writer; key: "foodies.dock"
        title: Tr.t("settings-foodies-dock"); hint: Tr.t("settings-foodies-dock-hint")
        fallback: true
        dimmed: !root.enabled_
    }
    SettingChoice {
        palette_: root.palette_; writer: root.writer; key: "foodies.corner"
        title: Tr.t("settings-foodies-corner")
        options: [
            { value: "top-left", label: Tr.t("settings-foodies-corner-top-left") }, { value: "top-right", label: Tr.t("settings-foodies-corner-top-right") },
            { value: "bottom-left", label: Tr.t("settings-foodies-corner-bottom-left") }, { value: "bottom-right", label: Tr.t("settings-foodies-corner-bottom-right") }
        ]
        dimmed: !root.enabled_ || !root.dock
    }
    SettingSlider {
        palette_: root.palette_; writer: root.writer; key: "foodies.size"
        title: Tr.t("settings-foodies-size"); hint: Tr.t("settings-foodies-size-hint")
        from: 48; to: 160; step: 8; unitId: "pixels"; fallback: 96
        dimmed: !root.enabled_ || !root.dock
    }

    SectionTitle { palette_: root.palette_; text: Tr.t("settings-foodies-section-bar") }
    SettingToggle {
        palette_: root.palette_; writer: root.writer; key: "foodies.bar"
        title: Tr.t("settings-foodies-bar"); hint: Tr.t("settings-foodies-bar-hint")
        fallback: true
        dimmed: !root.enabled_
    }
}
