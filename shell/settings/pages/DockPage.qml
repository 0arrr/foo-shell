// Página «Dock»: mostrarlo, ocultarlo solo, reservar espacio, las apps abiertas, el tamaño de los
// íconos y las aplicaciones fijadas (`dock.pinned`, con su nombre de `foo apps`).
import QtQuick
import "../m3"
import "../SettingsIcons.js" as Icons
import "../../"

Column {
    id: page
    required property var s
    width: parent ? parent.width : 0
    spacing: 20

    readonly property var pinned: s.writer.read("dock.pinned", []) || []
    Query { id: apps; s: page.s; args: page.pinned.length > 0 ? ["apps", "--limit", "1000"] : [] }
    function appName(id) {
        const app = (apps.value || []).find(a => a.id === id);
        return app ? app.name : id.replace(/\.desktop$/, "");
    }

    Card {
        c: page.s.c
        title: Tr.t("settings-dock-general")
        SwitchRow { s: page.s; key: "dock.enabled"; fallback: true; label: Tr.t("settings-dock-enabled") }
        SwitchRow {
            s: page.s; key: "dock.autohide"; fallback: false
            label: Tr.t("settings-dock-autohide"); desc: Tr.t("settings-dock-autohide-desc")
        }
        SwitchRow {
            s: page.s; key: "dock.exclusive"; fallback: false
            label: Tr.t("settings-dock-exclusive"); desc: Tr.t("settings-dock-exclusive-desc")
        }
        SwitchRow { s: page.s; key: "dock.running"; fallback: true; label: Tr.t("settings-dock-running") }
        StepperRow {
            s: page.s; key: "dock.size"; fallback: 48; min: 32; max: 72; step: 4
            label: Tr.t("settings-dock-size")
            format: v => Tr.t("settings-unit-px", { value: v })
        }
    }

    ListCard {
        s: page.s
        visible: page.pinned.length > 0
        title: Tr.t("settings-dock-pinned")
        Repeater {
            model: page.pinned
            ListItem {
                required property string modelData
                c: page.s.c; a: page.s.a
                icon: Icons.get("launcher")
                name: page.appName(modelData)
                meta: modelData
                button: Tr.t("settings-dock-unpin")
                onPressed: page.s.writer.set("dock.pinned", page.pinned.filter(p => p !== modelData))
            }
        }
    }
}
