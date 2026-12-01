// Página «Energía»: el perfil de energía (power-profiles-daemon, `foo power profile`) y el menú de
// energía (la cuenta regresiva y qué acciones piden confirmación).
import QtQuick
import "../m3"
import "../../"

Column {
    id: page
    required property var s
    width: parent ? parent.width : 0
    spacing: 20

    Query { id: profile; s: page.s; args: ["power", "profile"] }

    Card {
        c: page.s.c
        title: Tr.t("settings-power-profile-section")
        SegRow {
            s: page.s
            label: Tr.t("settings-power-profile"); desc: Tr.t("settings-power-profile-desc")
            opacity: profile.value && profile.value.available ? 1 : 0.38
            enabled: profile.value !== null && profile.value.available === true
            current: profile.value ? profile.value.current : ""
            options: [{ value: "power-saver", label: Tr.t("settings-power-profile-saver") },
                { value: "balanced", label: Tr.t("settings-power-profile-balanced") },
                { value: "performance", label: Tr.t("settings-power-profile-performance") }]
            onPicked: value => page.s.runner.run(["power", "profile", "set", value], () => profile.refresh())
        }
    }

    Card {
        c: page.s.c
        title: Tr.t("settings-power-menu-section")
        StepperRow {
            s: page.s; key: "power.countdown"; fallback: 10; min: 3; max: 30; step: 1
            label: Tr.t("settings-power-countdown")
            format: v => Tr.t("settings-unit-s", { value: v })
        }
        SwitchRow { s: page.s; key: "power.confirm.hibernate"; fallback: true; label: Tr.t("settings-power-confirm-hibernate") }
        SwitchRow { s: page.s; key: "power.confirm.logout"; fallback: true; label: Tr.t("settings-power-confirm-logout") }
        SwitchRow { s: page.s; key: "power.confirm.reboot"; fallback: true; label: Tr.t("settings-power-confirm-reboot") }
        SwitchRow { s: page.s; key: "power.confirm.poweroff"; fallback: true; label: Tr.t("settings-power-confirm-poweroff") }
    }
}
