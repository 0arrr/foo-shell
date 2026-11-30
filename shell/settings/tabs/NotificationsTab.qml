// Ajustes de las notificaciones.
import QtQuick
import "../controls"
import "../../"

Column {
    id: root
    required property var writer
    required property var palette_
    width: parent ? parent.width : 0

    readonly property bool sound: writer.read("notifications.sound", true) === true

    SectionTitle { palette_: root.palette_; text: Tr.t("settings-notifications-section-cards") }
    SettingChoice {
        palette_: root.palette_; writer: root.writer; key: "notifications.position"
        title: Tr.t("settings-notifications-position")
        options: [
            { value: "top-left", label: Tr.t("settings-notifications-position-top-left") }, { value: "top-right", label: Tr.t("settings-notifications-position-top-right") },
            { value: "bottom-left", label: Tr.t("settings-notifications-position-bottom-left") }, { value: "bottom-right", label: Tr.t("settings-notifications-position-bottom-right") }
        ]
    }
    SettingChoice {
        palette_: root.palette_; writer: root.writer; key: "notifications.monitors"
        title: Tr.t("settings-notifications-monitors")
        hint: Tr.t("settings-notifications-monitors-hint")
        options: [{ value: "focused", label: Tr.t("settings-notifications-monitors-focused") }, { value: "all", label: Tr.t("settings-notifications-monitors-all") }]
    }
    SettingToggle {
        palette_: root.palette_; writer: root.writer; key: "notifications.group"
        title: Tr.t("settings-notifications-group")
        hint: Tr.t("settings-notifications-group-hint")
        fallback: true
    }
    SettingSlider {
        palette_: root.palette_; writer: root.writer; key: "notifications.timeout"
        title: Tr.t("settings-notifications-timeout"); hint: Tr.t("settings-notifications-timeout-hint")
        from: 1; to: 120; unitId: "seconds"; fallback: 7
    }
    SettingSlider {
        palette_: root.palette_; writer: root.writer; key: "notifications.max_visible"
        title: Tr.t("settings-notifications-max-visible"); hint: Tr.t("settings-notifications-max-visible-hint")
        from: 1; to: 8; fallback: 4
    }

    SectionTitle { palette_: root.palette_; text: Tr.t("settings-notifications-section-history") }
    SettingSlider {
        palette_: root.palette_; writer: root.writer; key: "notifications.history"
        title: Tr.t("settings-notifications-history"); hint: Tr.t("settings-notifications-history-hint")
        from: 10; to: 500; step: 10; fallback: 100
    }
    SettingToggle {
        palette_: root.palette_; writer: root.writer; key: "notifications.sound"
        title: Tr.t("settings-notifications-sound")
        hint: Tr.t("settings-notifications-sound-hint")
        fallback: true
    }
    SettingSlider {
        palette_: root.palette_; writer: root.writer; key: "notifications.sound_volume"
        title: Tr.t("settings-notifications-sound-volume"); hint: Tr.t("settings-notifications-sound-volume-hint")
        from: 0; to: 100; step: 5; unitId: "percent"; fallback: 100
        dimmed: !root.sound
    }
    SettingText {
        palette_: root.palette_; writer: root.writer; key: "notifications.default_sound"
        title: Tr.t("settings-notifications-default-sound")
        hint: Tr.t("settings-notifications-default-sound-hint")
        placeholder: "message-new-instant"
        dimmed: !root.sound
    }
}
