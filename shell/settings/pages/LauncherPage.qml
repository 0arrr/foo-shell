// Página «Launcher» del artboard «Configuración»: la pestaña con la que se abre, cuántos resultados,
// qué hacer con un emoji, la terminal para instalar paquetes, y de dónde se buscan paquetes.
import QtQuick
import "../m3"
import "../../"

Column {
    id: page
    required property var s
    width: parent ? parent.width : 0
    spacing: 20

    Query { id: terminals; s: page.s; args: ["launcher", "terminals"] }

    Card {
        c: page.s.c
        title: Tr.t("settings-launcher-general")
        SegRow {
            s: page.s; key: "launcher.tab"; fallback: "apps"
            label: Tr.t("settings-launcher-tab")
            options: [{ value: "apps", label: Tr.t("settings-launcher-tab-apps") },
                { value: "emoji", label: Tr.t("settings-launcher-tab-emoji") },
                { value: "packages", label: Tr.t("settings-launcher-tab-packages") }]
        }
        ValueRow {
            s: page.s; key: "launcher.results"; fallback: 8
            label: Tr.t("settings-launcher-max-results")
            options: [8, 15, 30, 60].map(n => ({ value: n, label: String(n) }))
        }
        SegRow {
            s: page.s; key: "launcher.emoji"; fallback: "copy"
            label: Tr.t("settings-launcher-emoji")
            options: [{ value: "copy", label: Tr.t("settings-launcher-emoji-copy") },
                { value: "type", label: Tr.t("settings-launcher-emoji-type") }]
        }
        ValueRow {
            s: page.s; key: "launcher.terminal"; fallback: ""
            label: Tr.t("settings-launcher-terminal"); desc: Tr.t("settings-launcher-terminal-desc")
            options: [{ value: "", label: Tr.t("settings-launcher-terminal-auto") }].concat(
                (terminals.value || []).filter(t => t.installed).map(t => ({ value: t.id, label: t.name || t.id })))
        }
    }

    Card {
        c: page.s.c
        title: Tr.t("settings-launcher-packages")
        SwitchRow {
            s: page.s; key: "launcher.packages.aur"; fallback: true
            label: Tr.t("settings-launcher-aur"); desc: Tr.t("settings-launcher-aur-desc")
        }
        SwitchRow { s: page.s; key: "launcher.packages.flatpak"; fallback: true; label: Tr.t("settings-launcher-flatpak") }
        ValueRow {
            s: page.s; key: "launcher.packages.min_chars"; fallback: 2
            label: Tr.t("settings-launcher-min-chars")
            options: [1, 2, 3, 4, 5].map(n => ({ value: n, label: String(n) }))
        }
    }
}
