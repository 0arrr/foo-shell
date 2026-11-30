// Ajustes del resto: el cartel de volumen y brillo, la bandeja, el calendario y los recursos.
import QtQuick
import "../controls"
import "../../"
import "../../i18n/catalogs.js" as Catalogs

Column {
    id: root
    required property var writer
    required property var palette_
    width: parent ? parent.width : 0

    readonly property bool osd: writer.read("osd.enabled", true) === true
    readonly property bool stats: writer.read("stats.enabled", true) === true

    SectionTitle { palette_: root.palette_; text: Tr.t("settings-system-section-language") }
    SettingChoice {
        palette_: root.palette_; writer: root.writer; key: "language"
        title: Tr.t("settings-system-language")
        hint: Tr.t("settings-system-language-hint")
        // «Del sistema» y los idiomas que hay, cada uno con su nombre en su propio idioma. El
        // pseudo-idioma de prueba (en-XA) no se ofrece: se pone con `foo config set language en-XA`
        // (si está puesto, sí se ve, para que se note cuál está elegido).
        options: [{ value: "auto", label: Tr.t("settings-system-language-auto") }].concat(
            Tr.languages.filter(l => l.code !== Catalogs.PSEUDO || root.writer.read("language", "auto") === l.code)
                .map(l => ({ value: l.code, label: l.name })))
    }

    SectionTitle { palette_: root.palette_; text: Tr.t("settings-system-section-osd") }
    SettingToggle {
        palette_: root.palette_; writer: root.writer; key: "osd.enabled"
        title: Tr.t("settings-system-osd"); fallback: true
    }
    SettingChoice {
        palette_: root.palette_; writer: root.writer; key: "osd.position"
        title: Tr.t("settings-system-osd-position")
        options: [{ value: "bottom", label: Tr.t("settings-system-osd-position-bottom") }, { value: "top", label: Tr.t("settings-system-osd-position-top") }]
        dimmed: !root.osd
    }
    SettingSlider {
        palette_: root.palette_; writer: root.writer; key: "osd.timeout"
        title: Tr.t("settings-system-osd-timeout"); hint: Tr.t("settings-system-osd-timeout-hint")
        from: 500; to: 5000; step: 100; unitId: "milliseconds"; fallback: 1500
        dimmed: !root.osd
    }

    SectionTitle { palette_: root.palette_; text: Tr.t("settings-system-section-tray") }
    SettingToggle {
        palette_: root.palette_; writer: root.writer; key: "tray.enabled"
        title: Tr.t("settings-system-tray")
        hint: Tr.t("settings-system-tray-hint")
        fallback: true
    }

    SectionTitle { palette_: root.palette_; text: Tr.t("settings-system-section-calendar") }
    SettingChoice {
        palette_: root.palette_; writer: root.writer; key: "calendar.week_start"
        title: Tr.t("settings-system-week-start")
        options: [{ value: "monday", label: Tr.t("settings-system-week-start-monday") }, { value: "sunday", label: Tr.t("settings-system-week-start-sunday") }]
    }
    SettingToggle {
        palette_: root.palette_; writer: root.writer; key: "calendar.week_numbers"
        title: Tr.t("settings-system-week-numbers")
    }
    SettingSlider {
        palette_: root.palette_; writer: root.writer; key: "calendar.remind_minutes"
        title: Tr.t("settings-system-remind")
        hint: Tr.t("settings-system-remind-hint")
        from: 0; to: 120; step: 5; unitId: "minutes"; fallback: 10
    }
    SettingText {
        palette_: root.palette_; writer: root.writer; key: "calendar.ics"
        title: Tr.t("settings-system-ics")
        hint: Tr.t("settings-system-ics-hint")
        placeholder: "~/.local/share/khal/calendars"
        fieldWidth: 300
        list: true
        stacked: true
    }

    SectionTitle { palette_: root.palette_; text: Tr.t("settings-system-section-stats") }
    SettingToggle {
        palette_: root.palette_; writer: root.writer; key: "stats.enabled"
        title: Tr.t("settings-system-stats")
        hint: Tr.t("settings-system-stats-hint")
        fallback: true
    }
    SettingSlider {
        palette_: root.palette_; writer: root.writer; key: "stats.warn"
        title: Tr.t("settings-system-stats-warn"); hint: Tr.t("settings-system-stats-warn-hint")
        from: 50; to: 100; step: 5; unitId: "percent"; fallback: 90
        dimmed: !root.stats
    }
}
