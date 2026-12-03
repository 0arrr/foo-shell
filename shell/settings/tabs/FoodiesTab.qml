// Ajustes de los foodies: las mascotas animadas que muestran qué hace cada agente de IA (una por
// agente; los subagentes son crías). Dónde se ven: flotantes, parados sobre el dock en una esquina de
// la pantalla, o en la barra (mini-foodies y el panel de agentes), o los dos. Ver docs/agents.md.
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
    readonly property bool bar: writer.read("foodies.bar", true) === true
    // «Dónde se ven» es una sola elección hecha con dos claves que siguen existiendo (`foodies.dock` y
    // `foodies.bar`, también desde `foo config set`). Con las dos apagadas no se marca ninguna opción.
    readonly property string placement: dock && bar ? "both" : dock ? "floating" : bar ? "bar" : ""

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
    SettingChoice {
        palette_: root.palette_; writer: root.writer
        title: Tr.t("settings-foodies-placement"); hint: Tr.t("settings-foodies-placement-hint")
        options: [
            { value: "floating", label: Tr.t("settings-foodies-placement-floating") },
            { value: "bar", label: Tr.t("settings-foodies-placement-bar") },
            { value: "both", label: Tr.t("settings-foodies-placement-both") }
        ]
        current: root.placement
        dimmed: !root.enabled_
        onPicked: value => {
            root.writer.set("foodies.dock", value !== "bar");
            root.writer.set("foodies.bar", value !== "floating");
        }
    }

    SectionTitle { palette_: root.palette_; text: Tr.t("settings-foodies-section-floating") }
    SettingChoice {
        palette_: root.palette_; writer: root.writer; key: "foodies.corner"
        title: Tr.t("settings-foodies-corner")
        fallback: "bottom-right"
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
}
