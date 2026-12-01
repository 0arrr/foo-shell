// Página «Bloqueo»: la pantalla de bloqueo, la inactividad (minutos; 0 es nunca) y la pantalla de inicio
// de sesión (el tema de SDDM de foo, `foo greeter`).
import QtQuick
import "../m3"
import "../../"

Column {
    id: page
    required property var s
    width: parent ? parent.width : 0
    spacing: 20

    Query { id: greeter; s: page.s; args: ["greeter"] }
    function minutes(v) { return v > 0 ? Tr.t("settings-unit-min", { value: v }) : Tr.t("settings-never"); }

    Card {
        c: page.s.c
        title: Tr.t("settings-lock-section")
        SwitchRow {
            s: page.s; key: "lock.theme"; fallback: true
            label: Tr.t("settings-lock-theme"); desc: Tr.t("settings-lock-theme-desc")
        }
        SwitchRow {
            s: page.s; key: "lock.blur"; fallback: true
            label: Tr.t("settings-lock-blur"); desc: Tr.t("settings-lock-blur-desc")
        }
        ButtonRow {
            s: page.s; filled: true
            label: Tr.t("settings-lock-test"); button: Tr.t("settings-lock-now")
            onPressed: page.s.runner.run(["power", "lock"], () => {})
        }
    }

    Card {
        c: page.s.c
        title: Tr.t("settings-idle-section")
        StepperRow {
            s: page.s; key: "idle.dim"; fallback: 4; min: 0; max: 60
            label: Tr.t("settings-idle-dim"); desc: Tr.t("settings-idle-dim-desc"); format: v => page.minutes(v)
        }
        StepperRow { s: page.s; key: "idle.lock"; fallback: 5; min: 0; max: 60; label: Tr.t("settings-idle-lock"); format: v => page.minutes(v) }
        StepperRow { s: page.s; key: "idle.off"; fallback: 10; min: 0; max: 60; label: Tr.t("settings-idle-off"); format: v => page.minutes(v) }
        StepperRow { s: page.s; key: "idle.suspend"; fallback: 30; min: 0; max: 60; label: Tr.t("settings-idle-suspend"); format: v => page.minutes(v) }
        SwitchRow { s: page.s; key: "lock.before_sleep"; fallback: true; label: Tr.t("settings-lock-before-sleep") }
        SwitchRow {
            s: page.s; key: "idle.media_inhibit"; fallback: true
            label: Tr.t("settings-idle-media"); desc: Tr.t("settings-idle-media-desc")
        }
    }

    Card {
        c: page.s.c
        title: Tr.t("settings-greeter-section")
        TextRow {
            s: page.s
            label: Tr.t("settings-greeter-name")
            desc: greeter.value && greeter.value.active ? Tr.t("settings-greeter-active") : Tr.t("settings-greeter-inactive")
            value: greeter.value && greeter.value.installed ? Tr.t("settings-greeter-installed") : Tr.t("settings-greeter-missing")
        }
        ButtonRow {
            s: page.s; neutral: true
            label: Tr.t("settings-greeter-test"); button: Tr.t("settings-greeter-test-button")
            buttonEnabled: greeter.value !== null && greeter.value.installed === true
            onPressed: page.s.runner.run(["greeter", "test"], () => {})
        }
        ButtonRow {
            s: page.s
            label: Tr.t("settings-greeter-sync"); desc: Tr.t("settings-greeter-sync-desc")
            button: Tr.t("settings-greeter-sync-button")
            buttonEnabled: greeter.value !== null && greeter.value.installed === true
            onPressed: page.s.runner.run(["greeter", "sync"], () => greeter.refresh())
        }
    }
}
