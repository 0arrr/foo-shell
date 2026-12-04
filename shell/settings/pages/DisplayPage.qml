// Página «Pantalla»: los monitores dibujados como están (tocá uno para elegirlo, arrastralo para
// acomodarlo), los ajustes del elegido y la luz nocturna. Cada cambio de monitor deja el aviso «¿Mantener
// esta configuración?»: si no se contesta en 15 s, `foo display revert` lo deshace.
import QtQuick
import "../m3"
import "../../"

Column {
    id: page
    required property var s
    width: parent ? parent.width : 0
    spacing: 20

    Query { id: display; s: page.s; args: ["display"] }
    readonly property var outputs: (display.value && display.value.outputs) || []
    readonly property var night: (display.value && display.value.night) || ({})
    property int selected: 0
    readonly property var mon: outputs.length > 0 ? outputs[Math.min(selected, outputs.length - 1)] : null

    // El aviso para mantener o revertir (SettingsContent lo dibuja abajo).
    property int countdown: 0
    readonly property string toastText: countdown > 0 ? Tr.t("settings-display-keep", { seconds: countdown }) : ""
    readonly property var toastActions: [
        { label: Tr.t("settings-display-revert"), run: () => page.revert() },
        { label: Tr.t("settings-display-keep-button"), run: () => page.keep() }
    ]
    Timer {
        interval: 1000; repeat: true; running: page.countdown > 0
        onTriggered: { page.countdown -= 1; if (page.countdown === 0) page.revert(); }
    }
    function revert() {
        page.countdown = 0;
        page.s.runner.run(["display", "revert"], () => display.refresh());
    }
    function keep() {
        page.countdown = 0;
        page.s.runner.run(["display", "keep"], () => {});
    }
    // `foo display revert` deshace solo el último cambio: uno nuevo con el aviso abierto confirma el anterior.
    function set(name, args) {
        if (page.countdown > 0) page.keep();
        page.s.runner.run(["display", "set", name].concat(args), ok => {
            display.refresh();
            if (ok) page.countdown = 15;
        });
    }
    function apply(args) { set(page.mon.name, args); }
    // El modo en uso (resolución física).
    function current(o) { return (o.modes || []).find(m => m.current) || { width: o.width, height: o.height, refresh: o.refresh }; }

    // El tamaño en coordenadas del compositor (`foo display` ya lo da así; apagada, el del modo).
    function logical(o) {
        if (o.width > 0 && o.height > 0) return { w: o.width, h: o.height };
        const m = current(o);
        return { w: m.width || 1920, h: m.height || 1080 };
    }

    Card {
        c: page.s.c
        padded: true
        CardHeader { c: page.s.c; title: Tr.t("settings-display-layout"); note: Tr.t("settings-display-layout-hint") }
        Rectangle {
            id: box
            width: parent.width
            height: 230
            radius: Style.r(16)
            color: page.s.c.low
            // Escala y corrimiento para que entren todos, centrados, con 20 px de separación entre vecinos.
            readonly property var layout: {
                const list = page.outputs.map(o => Object.assign({ name: o.name, x: o.x || 0, y: o.y || 0 }, page.logical(o)));
                if (list.length === 0) return { scale: 0.1, items: [] };
                const gapX = o => 20 * list.filter(p => p.x + p.w <= o.x).length;
                const gapY = o => 20 * list.filter(p => p.y + p.h <= o.y).length;
                const minX = Math.min(...list.map(o => o.x)), minY = Math.min(...list.map(o => o.y));
                const maxX = Math.max(...list.map(o => o.x + o.w)), maxY = Math.max(...list.map(o => o.y + o.h));
                const extraX = Math.max(...list.map(o => gapX(o))), extraY = Math.max(...list.map(o => gapY(o)));
                const scale = Math.min(0.1, (box.width - 40 - extraX) / (maxX - minX), (box.height - 40 - extraY) / (maxY - minY));
                const totalW = (maxX - minX) * scale + extraX, totalH = (maxY - minY) * scale + extraY;
                // Como en el diseño: pegados a la izquierda (20 px) y centrados en el alto.
                const offX = 20, offY = (box.height - totalH) / 2;
                return { scale: scale, minX: minX, minY: minY, items: list.map(o => ({
                    x: offX + (o.x - minX) * scale + gapX(o), y: offY + (o.y - minY) * scale + gapY(o),
                    w: o.w * scale, h: o.h * scale })) };
            }
            Repeater {
                model: page.outputs
                Control {
                    id: monitor
                    required property var modelData
                    required property int index
                    readonly property var geo: box.layout.items[index] || { x: 0, y: 0, w: 0, h: 0 }
                    readonly property bool on: modelData.enabled !== false
                    readonly property bool chosen: index === page.selected
                    c: page.s.c
                    radius: Style.r(12)
                    x: dragArea.drag.active ? x : geo.x
                    y: dragArea.drag.active ? y : geo.y
                    width: geo.w
                    height: geo.h
                    accessibleName: modelData.name
                    Accessible.checkable: true
                    Accessible.checked: chosen
                    onClicked: page.selected = index
                    Rectangle {
                        anchors.fill: parent
                        radius: Style.r(12)
                        color: !monitor.on ? page.s.c.low : (monitor.chosen ? page.s.a.pc : page.s.c.high)
                        border.width: 2
                        border.color: monitor.chosen ? page.s.a.p : page.s.c.outlineVariant
                    }
                    Column {
                        anchors.centerIn: parent
                        spacing: 2
                        readonly property color fg: monitor.chosen ? page.s.a.opc : page.s.c.onSurface
                        Label { anchors.horizontalCenter: parent.horizontalCenter; text: monitor.modelData.name; size: 15; weight: Font.DemiBold; color: parent.fg }
                        Label {
                            anchors.horizontalCenter: parent.horizontalCenter
                            text: monitor.on ? Tr.t("settings-display-mode-short", { width: page.current(monitor.modelData).width, height: page.current(monitor.modelData).height, hz: Math.round(monitor.modelData.refresh) }) : Tr.t("settings-display-off")
                            size: 12; color: parent.fg; opacity: 0.85
                        }
                    }
                    // Arrastrar: al soltar, la posición nueva en coordenadas del compositor.
                    MouseArea {
                        id: dragArea
                        anchors.fill: parent
                        cursorShape: drag.active ? Qt.ClosedHandCursor : Qt.PointingHandCursor
                        drag.target: monitor
                        drag.threshold: 6
                        onClicked: page.selected = monitor.index
                        onReleased: {
                            if (!drag.active && !(Math.abs(monitor.x - monitor.geo.x) > 2 || Math.abs(monitor.y - monitor.geo.y) > 2)) return;
                            const l = box.layout;
                            const nx = Math.round(l.minX + (monitor.x - (monitor.geo.x - (monitor.modelData.x - l.minX) * l.scale)) / l.scale);
                            const ny = Math.round(l.minY + (monitor.y - (monitor.geo.y - (monitor.modelData.y - l.minY) * l.scale)) / l.scale);
                            page.selected = monitor.index;
                            page.set(monitor.modelData.name, ["position", String(nx), String(ny)]);
                        }
                    }
                }
            }
        }
    }

    Card {
        visible: page.mon !== null
        c: page.s.c
        title: page.mon ? Tr.t("settings-display-monitor-title", { name: page.mon.name, role: page.mon.primary ? Tr.t("settings-display-primary") : Tr.t("settings-display-secondary") }) : ""
        SwitchRow {
            s: page.s
            label: Tr.t("settings-display-enabled")
            checked: page.mon !== null && page.mon.enabled !== false
            onToggled: value => page.apply(["enabled", value ? "on" : "off"])
        }
        ValueRow {
            s: page.s
            label: Tr.t("settings-display-resolution")
            readonly property var sizes: page.mon ? (page.mon.modes || []).map(m => m.width + "x" + m.height).filter((v, i, all) => all.indexOf(v) === i) : []
            current: page.mon ? page.current(page.mon).width + "x" + page.current(page.mon).height : ""
            options: sizes.map(v => ({ value: v, label: v.replace("x", " × ") }))
            text: String(current).replace("x", " × ")
            onPicked: value => {
                const modes = page.mon.modes.filter(m => m.width + "x" + m.height === value).sort((a, b) => b.refresh - a.refresh);
                if (modes.length > 0) page.apply(["mode", value + "@" + modes[0].refresh]);
            }
        }
        ValueRow {
            s: page.s
            label: Tr.t("settings-display-refresh")
            current: page.mon ? Math.round(page.mon.refresh * 1000) / 1000 : 0
            options: page.mon ? (page.mon.modes || []).filter(m => m.width === page.current(page.mon).width && m.height === page.current(page.mon).height)
                .map(m => ({ value: Math.round(m.refresh * 1000) / 1000, label: Tr.t("settings-display-hz", { hz: Math.round(m.refresh) }) })) : []
            text: page.mon ? Tr.t("settings-display-hz", { hz: Math.round(page.mon.refresh) }) : ""
            onPicked: value => page.apply(["mode", page.current(page.mon).width + "x" + page.current(page.mon).height + "@" + value])
        }
        SegRow {
            s: page.s
            label: Tr.t("settings-display-scale")
            current: page.mon ? Math.round((page.mon.scale || 1) * 100) : 100
            options: [100, 125, 150, 200].map(v => ({ value: v, label: Tr.t("settings-unit-pct", { value: v }) }))
            onPicked: value => page.apply(["scale", String(value / 100)])
        }
        ValueRow {
            s: page.s
            label: Tr.t("settings-display-rotation")
            current: page.mon ? String(page.mon.transform || "normal") : "normal"
            options: [{ value: "normal", label: Tr.t("settings-display-rotation-normal") }, { value: "90", label: "90°" },
                { value: "180", label: "180°" }, { value: "270", label: "270°" },   // i18n: no (grados)
                { value: "flipped", label: Tr.t("settings-display-rotation-flipped") },
                { value: "flipped-90", label: Tr.t("settings-display-rotation-flipped-deg", { deg: 90 }) },
                { value: "flipped-180", label: Tr.t("settings-display-rotation-flipped-deg", { deg: 180 }) },
                { value: "flipped-270", label: Tr.t("settings-display-rotation-flipped-deg", { deg: 270 }) }]
            onPicked: value => page.apply(["transform", value])
        }
    }

    Card {
        c: page.s.c
        title: Tr.t("settings-night-section")
        SwitchRow {
            s: page.s
            label: Tr.t("settings-night"); desc: page.night.available === false ? Tr.t("settings-night-missing") : Tr.t("settings-night-desc")
            enabled: page.night.available !== false
            checked: page.night.enabled === true
            onToggled: value => page.s.runner.run(["night", value ? "on" : "off"], () => display.refresh())
        }
        StepperRow {
            s: page.s; min: 2500; max: 6500; step: 250; inverted: true
            label: Tr.t("settings-night-temperature")
            // Se ve al instante y se manda al terminar (cada cambio reinicia el programa de la luz).
            property real shown: -1
            value: shown >= 0 ? shown : (Number(page.night.temperature) || 4500)
            format: v => Tr.t("settings-unit-k", { value: v })
            onChanged_: v => { shown = v; tempTimer.restart(); }
            Timer {
                id: tempTimer
                interval: 500
                onTriggered: page.s.runner.run(["night", "temp", String(parent.shown)], () => { parent.shown = -1; display.refresh(); })
            }
        }
        SwitchRow {
            s: page.s
            label: Tr.t("settings-night-auto"); desc: Tr.t("settings-night-auto-desc")
            checked: page.night.auto === true
            onToggled: value => page.s.runner.run(["night", "auto", value ? "on" : "off"], () => display.refresh())
        }
    }
}
