// Página «Acerca de»: el equipo y el sistema (`foo system info`). Lo que no se pudo leer no se muestra.
import QtQuick
import "../m3"
import "../../"

Column {
    id: page
    required property var s
    width: parent ? parent.width : 0
    spacing: 20

    Query { id: info; s: page.s; args: ["system", "info"] }
    readonly property var d: info.value || ({})

    function gigabytes(bytes) { return Tr.t("settings-unit-gb", { value: Math.round(bytes / 1073741824) }); }
    function uptime(seconds) {
        const h = Math.floor(seconds / 3600), m = Math.floor(seconds % 3600 / 60);
        return h > 0 ? Tr.t("settings-about-uptime-hm", { hours: h, minutes: m }) : Tr.t("settings-about-uptime-m", { minutes: m });
    }
    readonly property var hardware: [
        { label: Tr.t("settings-about-cpu"), value: d.cpu },
        { label: Tr.t("settings-about-gpu"), value: (d.gpus || []).map(g => g.vram_bytes ? g.name + " · " + gigabytes(g.vram_bytes) : g.name).join(", ") },
        { label: Tr.t("settings-about-memory"), value: d.memory_text },
        { label: Tr.t("settings-about-board"), value: d.board }
    ].filter(r => r.value)
    readonly property var system: [
        { label: Tr.t("settings-about-distro"), value: d.distro },
        { label: Tr.t("settings-about-kernel"), value: d.kernel },
        { label: Tr.t("settings-about-compositor"), value: d.compositor },
        { label: Tr.t("settings-about-uptime"), value: d.uptime_seconds !== undefined && d.uptime_seconds !== null ? uptime(d.uptime_seconds) : "" }
    ].filter(r => r.value)

    Repeater {
        model: [{ title: Tr.t("settings-about-hardware"), rows: page.hardware }, { title: Tr.t("settings-about-system"), rows: page.system }]
        Card {
            id: card
            required property var modelData
            visible: modelData.rows.length > 0
            c: page.s.c
            title: modelData.title
            width: page.width
            Repeater {
                model: card.modelData.rows
                TextRow { required property var modelData; s: page.s; label: modelData.label; value: modelData.value }
            }
        }
    }
}
