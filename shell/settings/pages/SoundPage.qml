// Página «Sonido»: el volumen de salida y del micrófono, el dispositivo de salida y el volumen de cada
// aplicación (`foo audio --json`; los volúmenes generales vienen de food, `foo.system.audio`).
import QtQuick
import "../m3"
import "../SettingsIcons.js" as Icons
import "../../"

Column {
    id: page
    required property var s
    width: parent ? parent.width : 0
    spacing: 20

    readonly property var audio: (s.foo.system && s.foo.system.audio) || ({})
    readonly property var mic: audio.mic || ({})
    Query { id: devices; s: page.s; args: ["audio"]; every: 3000 }
    readonly property var outputs: (devices.value && devices.value.outputs) || []
    readonly property var apps: (devices.value && devices.value.apps) || []

    Card {
        c: page.s.c
        title: Tr.t("settings-sound-volume")
        StepperRow {
            s: page.s; min: 0; max: 100; step: 5
            label: Tr.t("settings-sound-output")
            value: Number(page.audio.volume) || 0
            format: v => Tr.t("settings-unit-pct", { value: v })
            onChanged_: v => page.s.runner.run(["volume", "set", String(v)], () => {})
        }
        StepperRow {
            s: page.s; min: 0; max: 100; step: 5
            visible: page.mic.available !== false
            label: Tr.t("settings-sound-mic")
            value: Number(page.mic.volume) || 0
            format: v => Tr.t("settings-unit-pct", { value: v })
            onChanged_: v => page.s.runner.run(["mic", "set", String(v)], () => {})
        }
    }

    ListCard {
        s: page.s
        visible: page.outputs.length > 0
        title: Tr.t("settings-sound-outputs")
        Repeater {
            model: page.outputs
            ListItem {
                required property var modelData
                c: page.s.c; a: page.s.a
                icon: Icons.get("sound")
                active: modelData.default === true
                name: modelData.description || modelData.name
                meta: modelData.default ? Tr.t("settings-sound-default") : ""
                button: modelData.default ? Tr.t("settings-sound-in-use") : Tr.t("settings-sound-use")
                onPressed: if (!modelData.default) page.s.runner.run(["audio", "default", String(modelData.id)], () => devices.refresh())
            }
        }
    }

    ListCard {
        s: page.s
        visible: page.apps.length > 0
        title: Tr.t("settings-sound-apps")
        Repeater {
            model: page.apps
            ListItem {
                required property var modelData
                c: page.s.c; a: page.s.a
                icon: Icons.get("sound")
                name: modelData.name
                meta: modelData.muted ? Tr.t("settings-sound-muted") : (modelData.media || Tr.t("settings-sound-playing"))
                bar: (Number(modelData.volume) || 0) / 100
                button: modelData.muted ? Tr.t("settings-sound-unmute") : Tr.t("settings-sound-mute")
                onPressed: page.s.runner.run(["audio", "app", String(modelData.id), "toggle-mute"], () => devices.refresh())
                onBarDragged: f => page.s.runner.run(["audio", "app", String(modelData.id), "volume", String(Math.round(f * 100))], () => devices.refresh())
            }
        }
    }
}
