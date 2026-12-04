// Ajustes de las animaciones: el interruptor general, la velocidad y cuál se anima.
import QtQuick
import "../controls"
import "../../"

Column {
    id: root
    required property var writer
    required property var palette_
    width: parent ? parent.width : 0

    readonly property bool all: writer.read("animations.enabled", true) === true

    SectionTitle { palette_: root.palette_; text: Tr.t("settings-animations-section-general") }
    SettingToggle {
        palette_: root.palette_; writer: root.writer; key: "animations.enabled"
        title: Tr.t("settings-animations-enabled")
        hint: Tr.t("settings-animations-enabled-hint")
        fallback: true
    }
    SettingSlider {
        palette_: root.palette_; writer: root.writer; key: "animations.speed"
        title: Tr.t("settings-animations-speed")
        hint: Tr.t("settings-animations-speed-hint")
        from: 50; to: 200; step: 10; unitId: "percent"; fallback: 100
        dimmed: !root.all
    }

    SectionTitle { palette_: root.palette_; text: Tr.t("settings-animations-section-animated") }
    SettingToggle {
        palette_: root.palette_; writer: root.writer; key: "animations.menus"; fallback: true; dimmed: !root.all
        title: Tr.t("settings-animations-menus")
        hint: Tr.t("settings-animations-menus-hint")
    }
    SettingToggle {
        palette_: root.palette_; writer: root.writer; key: "animations.launcher"; fallback: true; dimmed: !root.all
        title: Tr.t("settings-animations-launcher")
        hint: Tr.t("settings-animations-launcher-hint")
        demoLabel: Tr.t("settings-animations-try")
        demo: ["launcher", "open"]
    }
    SettingToggle {
        palette_: root.palette_; writer: root.writer; key: "animations.wallpaper_picker"; fallback: true; dimmed: !root.all
        title: Tr.t("settings-animations-wallpaper-picker")
        hint: Tr.t("settings-animations-wallpaper-picker-hint")
        demoLabel: Tr.t("settings-animations-try")
        demo: ["wallpaper", "picker", "open"]
    }
    SettingToggle {
        palette_: root.palette_; writer: root.writer; key: "animations.notifications"; fallback: true; dimmed: !root.all
        title: Tr.t("settings-animations-notifications")
        hint: Tr.t("settings-animations-notifications-hint")
        demoLabel: Tr.t("settings-animations-try")
        demo: ["notify", "send", Tr.t("settings-animations-notifications-demo-title"), Tr.t("settings-animations-notifications-demo-body"), "--app", "foo"]
    }
    SettingToggle {
        palette_: root.palette_; writer: root.writer; key: "animations.polkit"; fallback: true; dimmed: !root.all
        title: Tr.t("settings-animations-polkit")
        hint: Tr.t("settings-animations-polkit-hint")
    }
    SettingToggle {
        palette_: root.palette_; writer: root.writer; key: "animations.welcome"; fallback: true; dimmed: !root.all
        title: Tr.t("settings-animations-welcome")
        hint: Tr.t("settings-animations-welcome-hint")
        demoLabel: Tr.t("settings-animations-try")
        demo: ["welcome", "open"]
    }
    SettingToggle {
        palette_: root.palette_; writer: root.writer; key: "animations.tabs"; fallback: true; dimmed: !root.all
        title: Tr.t("settings-animations-tabs")
        hint: Tr.t("settings-animations-tabs-hint")
    }
    SettingToggle {
        palette_: root.palette_; writer: root.writer; key: "animations.lists"; fallback: true; dimmed: !root.all
        title: Tr.t("settings-animations-lists")
        hint: Tr.t("settings-animations-lists-hint")
    }
    SettingToggle {
        palette_: root.palette_; writer: root.writer; key: "animations.bar"; fallback: true; dimmed: !root.all
        title: Tr.t("settings-animations-bar")
        hint: Tr.t("settings-animations-bar-hint")
    }
    SettingToggle {
        palette_: root.palette_; writer: root.writer; key: "animations.theme"; fallback: true; dimmed: !root.all
        title: Tr.t("settings-animations-theme")
        hint: Tr.t("settings-animations-theme-hint")
    }
    SettingChoice {
        palette_: root.palette_; writer: root.writer; key: "animations.workspace"; fallback: "explode"; dimmed: !root.all
        title: Tr.t("settings-animations-workspace")
        hint: Tr.t("settings-animations-workspace-hint")
        options: [
            { value: "slide", label: Tr.t("settings-animations-workspace-slide") },
            { value: "pop", label: Tr.t("settings-animations-workspace-pop") },
            { value: "explode", label: Tr.t("settings-animations-workspace-explode") },
            { value: "off", label: Tr.t("settings-animations-workspace-off") }
        ]
    }
}
