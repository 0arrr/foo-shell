// Página «Notificaciones»: No molestar, las críticas igual, el sonido, la posición, la duración y las
// aplicaciones que notificaron (para silenciarlas: `foo notify mute`).
import QtQuick
import "../m3"
import "../SettingsIcons.js" as Icons
import "../../"

Column {
    id: page
    required property var s
    width: parent ? parent.width : 0
    spacing: 20

    Query { id: dnd; s: page.s; args: ["notify", "dnd"] }
    Query { id: apps; s: page.s; args: ["notify", "apps"] }

    Card {
        c: page.s.c
        title: Tr.t("settings-notify-general")
        SwitchRow {
            s: page.s
            label: Tr.t("settings-notify-dnd"); desc: Tr.t("settings-notify-dnd-desc")
            checked: dnd.value !== null && dnd.value.dnd === true
            onToggled: value => page.s.runner.run(["notify", "dnd", value ? "on" : "off"], () => dnd.refresh())
        }
        SwitchRow {
            s: page.s; key: "notifications.critical_in_dnd"; fallback: true
            label: Tr.t("settings-notify-critical"); desc: Tr.t("settings-notify-critical-desc")
        }
        SwitchRow { s: page.s; key: "notifications.sound"; fallback: true; label: Tr.t("settings-notify-sound") }
        SegRow {
            s: page.s; key: "notifications.position"; fallback: "top-right"
            label: Tr.t("settings-notify-position")
            options: [{ value: "top-left", label: Tr.t("settings-notify-top-left") },
                { value: "top-center", label: Tr.t("settings-notify-top-center") },
                { value: "top-right", label: Tr.t("settings-notify-top-right") }]
        }
        StepperRow {
            s: page.s; key: "notifications.timeout"; fallback: 5; min: 2; max: 15; step: 1
            label: Tr.t("settings-notify-timeout")
            format: v => Tr.t("settings-unit-s", { value: v })
        }
    }

    ListCard {
        s: page.s
        visible: (apps.value || []).length > 0
        title: Tr.t("settings-notify-apps")
        Repeater {
            model: apps.value || []
            ListItem {
                required property var modelData
                c: page.s.c; a: page.s.a
                icon: Icons.get("notifications")
                name: modelData.app
                meta: modelData.muted ? Tr.t("settings-notify-app-muted") : Tr.t("settings-notify-app-count", { count: modelData.count || 0 })
                button: modelData.muted ? Tr.t("settings-notify-unmute") : Tr.t("settings-notify-mute")
                onPressed: page.s.runner.run(["notify", modelData.muted ? "unmute" : "mute", modelData.app], () => apps.refresh())
            }
        }
    }
}
