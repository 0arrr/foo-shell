// Página «RGB» (no está en el diseño: va con las extra, `settings.extra_pages`). Muestra los componentes
// con luces que detecta `foo rgb` y, en los que se pueden controlar, el modo, el color y el brillo. Cada
// cambio es un `foo rgb set …`, que además lo guarda para el próximo arranque. Los que solo se detectan
// van aparte, con el motivo. Decisiones: docs/adr/0040-rgb-lighting.md.
import QtQuick
import "../m3"
import "../SettingsIcons.js" as Icons
import "../../"

Column {
    id: page
    required property var s
    width: parent ? parent.width : 0
    spacing: 20

    Query { id: rgb; s: page.s; args: ["rgb"] }
    readonly property var report: rgb.value || ({})
    readonly property var backend: report.backend || ({})
    readonly property var devices: report.devices || []
    readonly property var controllable: devices.filter(d => d.controllable)
    readonly property var detectedOnly: devices.filter(d => !d.controllable)
    readonly property bool searching: rgb.loading && rgb.value === null

    // Lo elegido en esta visita, por id: el CLI de OpenRGB no informa el color de ahora.
    property var chosen: ({})
    // Los pedidos van de a uno (OpenRGB sin servidor no aguanta dos a la vez) y, por componente, solo
    // importa el último: cada uno lleva todo lo elegido hasta ahí.
    property var queue: []
    property string busy: ""
    property string error: ""

    readonly property string toastText: error
    readonly property var toastActions: [{ label: Tr.t("settings-rgb-dismiss"), run: () => page.error = "" }]

    // Los colores rápidos: los primarios del círculo cromático y blanco.
    readonly property var swatches: ["FF0000", "FF7A00", "FFD600", "00E05A", "00C8FF", "2D5BFF", "A040FF", "FF3DB8", "FFFFFF"]

    function kindLabel(kind) { return Tr.t("settings-rgb-kind-" + kind); }
    function kindIcon(kind) { return Icons.get("rgb-" + kind) || Icons.get("rgb"); }
    function current(d, key, fallback) {
        const c = chosen[d.id];
        return c && c[key] !== undefined ? c[key] : fallback;
    }
    function modeOf(d) { return current(d, "mode", d.active_mode || ""); }
    // Si el modo elegido usa colores: sin modos (los del kernel), siempre.
    function takesColors(d) {
        const m = (d.modes || []).find(m => m.name === page.modeOf(d));
        return (d.modes || []).length === 0 || !m || m.colors;
    }
    function detail(d) {
        const leds = d.leds > 0 ? Tr.t("settings-rgb-leds", { count: d.leds }) : "";
        return d.source === "kernel" ? Tr.t("settings-rgb-source-kernel", { leds: leds })
            : Tr.t("settings-rgb-source-openrgb", { leds: leds, zones: (d.zones || []).length });
    }
    function blockedMeta(d) {
        return d.blocked === "backend-missing" ? Tr.t("settings-rgb-blocked-backend-missing", { kind: kindLabel(d.kind) })
            : Tr.t("settings-rgb-blocked-not-listed", { kind: kindLabel(d.kind) });
    }

    function set(d, change) {
        const next = Object.assign({}, chosen[d.id] || {}, change);
        chosen = Object.assign({}, chosen, { [d.id]: next });
        const args = ["rgb", "set", d.id];
        if (next.mode) args.push("--mode", next.mode);
        if (next.color) args.push("--color", next.color);
        if (next.brightness !== undefined) args.push("--brightness", String(next.brightness));
        queue = queue.filter(job => job.id !== d.id).concat([{ id: d.id, args: args }]);
        run();
    }
    function run() {
        if (busy !== "" || queue.length === 0) return;
        const job = queue[0];
        queue = queue.slice(1);
        busy = job.id;
        s.runner.run(job.args, (ok, text) => {
            busy = "";
            if (!ok) error = text || Tr.t("settings-rgb-failed");
            run();
        });
    }

    // ---- OpenRGB y la búsqueda ----
    Card {
        c: page.s.c
        title: Tr.t("settings-rgb-backend")
        ButtonRow {
            s: page.s
            visible: rgb.value !== null && page.backend.installed !== true
            filled: true
            label: Tr.t("settings-rgb-openrgb-missing")
            desc: Tr.t("settings-rgb-openrgb-missing-desc")
            button: Tr.t("settings-rgb-install")
            onPressed: page.s.runner.run(["package", "install", "openrgb", "--terminal"], () => {})
        }
        ButtonRow {
            s: page.s
            label: rgb.loading ? Tr.t("settings-rgb-searching") : Tr.t("settings-rgb-found", { count: page.devices.length })
            desc: page.backend.error ? Tr.t("settings-rgb-openrgb-failed", { error: page.backend.error })
                : Tr.t("settings-rgb-rescan-hint")
            button: Tr.t("settings-rgb-rescan")
            buttonEnabled: !rgb.loading
            onPressed: rgb.refresh()
        }
        RowItem {
            c: page.s.c
            visible: page.backend.installed === true && page.backend.i2c === false
            label: Tr.t("settings-rgb-i2c")
            desc: Tr.t("settings-rgb-i2c-desc")
        }
    }

    // ---- los que se controlan: uno por tarjeta ----
    Repeater {
        model: page.controllable
        Card {
            id: deviceCard
            required property var modelData
            readonly property var d: modelData
            c: page.s.c
            title: d.name
            RowItem {
                c: page.s.c
                label: page.kindLabel(deviceCard.d.kind)
                desc: page.detail(deviceCard.d)
                Label {
                    visible: page.busy === deviceCard.d.id
                    text: Tr.t("settings-rgb-applying")
                    size: 13
                    color: page.s.c.variant
                }
            }
            ValueRow {
                s: page.s
                visible: (deviceCard.d.modes || []).length > 0
                label: Tr.t("settings-rgb-mode")
                options: (deviceCard.d.modes || []).map(m => ({ value: m.name, label: m.name }))
                current: page.modeOf(deviceCard.d)
                text: current === "" ? Tr.t("settings-rgb-mode-unknown") : current
                onPicked: value => page.set(deviceCard.d, { mode: value })
            }
            RowItem {
                id: colorRow
                c: page.s.c
                visible: page.takesColors(deviceCard.d)
                label: Tr.t("settings-rgb-color")
                readonly property string color: page.current(deviceCard.d, "color", deviceCard.d.color || "")
                Row {
                    spacing: 6
                    Repeater {
                        model: page.swatches
                        Control {
                            id: swatch
                            required property string modelData
                            readonly property bool on: colorRow.color === modelData
                            c: page.s.c
                            radius: Style.r(16)
                            width: 32
                            height: 32
                            accessibleName: "#" + modelData
                            Accessible.checkable: true
                            Accessible.checked: on
                            onClicked: page.set(deviceCard.d, { color: modelData })
                            Rectangle {
                                anchors.centerIn: parent
                                width: swatch.on ? 32 : (swatch.hovered ? 28 : 24)
                                height: width
                                radius: Style.r(width / 2)
                                color: "#" + swatch.modelData
                                border.width: swatch.on ? 3 : 1
                                border.color: swatch.on ? page.s.a.p : page.s.c.outlineVariant
                                Behavior on width { NumberAnimation { duration: Motion.enabled ? Motion.cap(120) : 0 } }
                            }
                        }
                    }
                    // Uno a mano, `RRGGBB`.
                    Rectangle {
                        anchors.verticalCenter: parent.verticalCenter
                        width: 112
                        height: 36
                        radius: Style.r(4)
                        color: "transparent"
                        border.width: hex.activeFocus ? 2 : 1
                        border.color: hex.activeFocus ? page.s.a.p : page.s.c.outline
                        Rectangle {
                            x: 10
                            anchors.verticalCenter: parent.verticalCenter
                            width: 16; height: 16; radius: Style.r(8)
                            color: /^[0-9A-Fa-f]{6}$/.test(hex.text) ? "#" + hex.text : "transparent"
                            border.width: 1
                            border.color: page.s.c.outlineVariant
                        }
                        TextInput {
                            id: hex
                            anchors.fill: parent
                            anchors.leftMargin: 34
                            anchors.rightMargin: 8
                            verticalAlignment: TextInput.AlignVCenter
                            text: colorRow.color
                            maximumLength: 7
                            selectByMouse: true
                            color: page.s.c.onSurface
                            selectionColor: page.s.a.p
                            selectedTextColor: page.s.a.op
                            font.family: Fonts.family
                            font.pixelSize: 14
                            Accessible.name: Tr.t("settings-rgb-color-hex")
                            onAccepted: {
                                const value = text.trim().replace(/^#/, "").toUpperCase();
                                if (/^[0-9A-F]{6}$/.test(value)) page.set(deviceCard.d, { color: value });
                                else text = colorRow.color;
                                focus = false;
                            }
                            Keys.onEscapePressed: { text = colorRow.color; focus = false; }
                        }
                        Label {
                            anchors.left: parent.left
                            anchors.leftMargin: 34
                            anchors.verticalCenter: parent.verticalCenter
                            visible: hex.text === "" && !hex.activeFocus
                            text: Tr.t("settings-rgb-color-hex")
                            size: 14
                            color: page.s.c.variant
                        }
                    }
                }
            }
            StepperRow {
                s: page.s
                label: Tr.t("settings-rgb-brightness")
                min: 0
                max: 100
                step: 10
                value: page.current(deviceCard.d, "brightness", deviceCard.d.brightness !== null && deviceCard.d.brightness !== undefined ? deviceCard.d.brightness : 100)
                format: v => Tr.t("settings-unit-percent", { value: v })
                onChanged_: value => page.set(deviceCard.d, { brightness: value })
            }
        }
    }

    // ---- los que solo se detectan ----
    ListCard {
        s: page.s
        visible: page.detectedOnly.length > 0
        title: Tr.t("settings-rgb-detected-only")
        Repeater {
            model: page.detectedOnly
            ListItem {
                required property var modelData
                c: page.s.c; a: page.s.a
                icon: page.kindIcon(modelData.kind)
                name: modelData.name
                meta: page.blockedMeta(modelData)
            }
        }
    }

    Card {
        c: page.s.c
        padded: true
        visible: rgb.value !== null && !rgb.loading && page.devices.length === 0
        Label { text: Tr.t("settings-rgb-none"); size: 14; color: page.s.c.variant; width: parent.width; wrapMode: Text.Wrap }
    }

    Card {
        c: page.s.c
        padded: true
        visible: rgb.error !== "" && rgb.value === null
        Label { text: Tr.t("settings-rgb-failed-list", { error: rgb.error }); size: 14; color: page.s.c.variant; width: parent.width; wrapMode: Text.Wrap }
    }
}
