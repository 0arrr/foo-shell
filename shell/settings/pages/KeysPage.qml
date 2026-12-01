// Página «Atajos»: los atajos de foo que tiene el compositor (`foo keys`), en tres tarjetas.
import QtQuick
import "../m3"
import "../../"

Column {
    id: page
    required property var s
    width: parent ? parent.width : 0
    spacing: 20

    Query { id: keys; s: page.s; args: ["keys"] }
    readonly property var groups: [
        { id: "modules", title: Tr.t("settings-keys-modules") },
        { id: "screenshots", title: Tr.t("settings-keys-screenshots") },
        { id: "media", title: Tr.t("settings-keys-media") }
    ]

    Repeater {
        model: page.groups
        Card {
            id: group
            required property var modelData
            readonly property var items: (keys.value || []).filter(k => k.group === modelData.id)
            visible: items.length > 0
            c: page.s.c
            title: modelData.title
            width: page.width
            Repeater {
                model: group.items
                RowItem {
                    required property var modelData
                    c: page.s.c
                    label: modelData.label
                    ValueBox { c: page.s.c; a: page.s.a; text: modelData.combo }
                }
            }
        }
    }
}
