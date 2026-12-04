// Página «Barra» del artboard «Configuración»: el diseño general, una vista previa en vivo, dónde va cada
// módulo (izquierda, notch o derecha; los de un grupo comparten cápsula) y el diseño de cada módulo.
// Lo que se cambia va a `bar.*` en la configuración y la barra (TopBar) lo toma al instante.
import QtQuick
import "../m3"
import "BarParts.js" as Parts
import "../../"

Column {
    id: page
    required property var s
    width: parent ? parent.width : 0
    spacing: 20

    // ---- la configuración ----
    readonly property bool island: s.writer.read("bar.island", false) === true
    readonly property bool solid: s.writer.read("bar.style", "modular") === "solid"
    readonly property var defaultCols: ({
        left: [["launcher"], ["workspaces"], ["media"]], center: [["clock", "weather"]],
        right: [["tray"], ["sysmon"], ["keyboard", "network", "bluetooth", "volume", "battery"], ["layout", "power"]]
    })
    readonly property var cols: {
        const m = s.writer.read("bar.modules", null);
        return m && m.left ? m : defaultCols;
    }
    readonly property var styles: Object.assign({ workspaces: "pills", clock: "classic", media: "classic", sysmon: "text",
        network: "both", volume: "both" }, s.writer.read("bar.styles", {}) || {})
    property string sel: "network"
    property string tab: "workspaces"

    readonly property var names: ({
        launcher: Tr.t("settings-bar-mod-launcher"), workspaces: Tr.t("settings-bar-mod-workspaces"),
        media: Tr.t("settings-bar-mod-media"), clock: Tr.t("settings-bar-mod-clock"),
        weather: Tr.t("settings-bar-mod-weather"), tray: Tr.t("settings-bar-mod-tray"),
        sysmon: Tr.t("settings-bar-mod-sysmon"), keyboard: Tr.t("settings-bar-mod-keyboard"),
        network: Tr.t("settings-bar-mod-network"), bluetooth: Tr.t("settings-bar-mod-bluetooth"),
        volume: Tr.t("settings-bar-mod-volume"), battery: Tr.t("settings-bar-mod-battery"),
        layout: Tr.t("settings-bar-mod-layout"), power: Tr.t("settings-bar-mod-power")
    })
    readonly property var moduleOrder: ["launcher", "workspaces", "media", "clock", "weather", "tray", "sysmon", "keyboard",
        "network", "bluetooth", "volume", "battery", "layout", "power"]

    // ---- los datos de verdad para la vista previa ----
    property date now: new Date()
    Timer { interval: 1000; running: true; repeat: true; onTriggered: page.now = new Date() }
    readonly property var live: {
        const sys = s.foo.system || {};
        const snap = s.foo.snapshot || {};
        const firstOutput = (snap.outputs || [])[0];
        const stats = s.stats;
        return {
            time: Qt.formatTime(now, "HH:mm"),
            date: Tr.locale.toString(now, "ddd d MMM").replace(/\./g, ""),
            dayMonth: Qt.formatDate(now, "dd/MM"),
            workspaces: (snap.workspaces || []).filter(w => !firstOutput || !w.output || w.output === firstOutput.name)
                .map(w => ({ idx: w.idx || w.id, active: w.active === true, occupied: w.windows > 0 })),
            media: s.media && s.media.available && s.media.current ? (s.media.current.title || "") : "",
            weather: sys.weather && sys.weather.available ? sys.weather : null,
            cpu: stats && stats.cpu ? stats.cpu.percent || 0 : 0,
            ram: stats && stats.memory ? stats.memory.percent || 0 : 0,
            temp: stats && stats.temperature !== undefined ? stats.temperature : null,
            keyboard: snap.keyboard ? snap.keyboard.short || "" : "",
            volume: sys.audio ? Math.round(sys.audio.volume || 0) : 0,
            network: sys.network && sys.network.active ? sys.network.active.name : "",
            battery: sys.battery && sys.battery.available ? Math.round(sys.battery.percent) : null
        };
    }
    function parts(mod, style) { return Parts.parts(mod, style || page.styles[mod], page.s.c, page.s.a, page.live, Tr.t); }
    function group(mods, inNotch) {
        return {
            inNotch: inNotch,
            bare: inNotch || page.solid || mods.every(m => ["launcher", "power", "layout"].indexOf(m) >= 0),
            parts: [].concat(...mods.map(m => page.parts(m)))
        };
    }

    // ---- mover módulos (como `edit()` del artboard) ----
    function findSel() {
        for (const k of ["left", "center", "right"]) {
            for (let gi = 0; gi < cols[k].length; gi++) {
                const mi = cols[k][gi].indexOf(sel);
                if (mi >= 0) return { k: k, gi: gi, mi: mi };
            }
        }
        return null;
    }
    function save(next) { page.s.writer.set("bar.modules", next); }
    function edit(op) {
        const f = findSel();
        if (!f) return;
        const next = JSON.parse(JSON.stringify(cols));
        const order = ["left", "center", "right"];
        const groups = next[f.k];
        const g = groups[f.gi];
        const m = sel;
        const take = () => { g.splice(f.mi, 1); if (!g.length) groups.splice(f.gi, 1); };
        if (op === "left" || op === "right") {
            const ni = order.indexOf(f.k) + (op === "left" ? -1 : 1);
            if (ni < 0 || ni > 2) return;
            take();
            next[order[ni]].push([m]);
        } else if (op === "up" || op === "down") {
            const up = op === "up";
            if (up && f.mi > 0) { g[f.mi] = g[f.mi - 1]; g[f.mi - 1] = m; }
            else if (!up && f.mi < g.length - 1) { g[f.mi] = g[f.mi + 1]; g[f.mi + 1] = m; }
            else {
                const solo = g.length === 1;
                if ((up && f.gi === 0) || (!up && f.gi === groups.length - 1 && solo)) return;
                take();
                const at = solo ? (up ? f.gi - 1 : f.gi + 1) : (up ? f.gi : f.gi + 1);
                groups.splice(Math.max(0, Math.min(groups.length, at)), 0, [m]);
            }
        } else if (op === "group") {
            if (g.length > 1) { g.splice(f.mi, 1); groups.splice(f.gi + 1, 0, [m]); }
            else if (f.gi > 0) { groups.splice(f.gi, 1); groups[f.gi - 1].push(m); }
        } else if (op === "remove") {
            take();
            save(next);
            sel = "";
            return;
        }
        save(next);
    }
    readonly property var found: findSel()
    readonly property var used: [].concat(...cols.left, ...cols.center, ...cols.right)
    readonly property var unused: moduleOrder.filter(m => used.indexOf(m) < 0)

    // ---- 1. Diseño general ----
    Card {
        c: page.s.c
        title: Tr.t("settings-bar-general")
        // Lo que el artboard no tiene (ADR 0037): prender o apagar la barra y en qué borde va.
        SwitchRow { s: page.s; key: "bar.enabled"; fallback: true; label: Tr.t("settings-bar-enabled"); desc: Tr.t("settings-bar-enabled-desc") }
        SegRow {
            s: page.s; key: "bar.position"; fallback: "top"
            label: Tr.t("settings-bar-position"); desc: Tr.t("settings-bar-position-desc")
            options: [
                { value: "top", label: Tr.t("settings-bar-position-top") }, { value: "bottom", label: Tr.t("settings-bar-position-bottom") },
                { value: "left", label: Tr.t("settings-bar-position-left") }, { value: "right", label: Tr.t("settings-bar-position-right") }
            ]
        }
        SegRow {
            s: page.s
            label: Tr.t("settings-bar-shape"); desc: Tr.t("settings-bar-shape-desc")
            current: page.island ? "island" : "split"
            options: [{ value: "split", label: Tr.t("settings-bar-shape-split") }, { value: "island", label: Tr.t("settings-bar-shape-island") }]
            onPicked: value => page.s.writer.set("bar.island", value === "island")
        }
        SegRow {
            s: page.s; key: "bar.style"; fallback: "modular"
            label: Tr.t("settings-bar-style"); desc: Tr.t("settings-bar-style-desc")
            options: [{ value: "modular", label: Tr.t("settings-bar-style-modular") }, { value: "solid", label: Tr.t("settings-bar-style-solid") }]
        }
        SwitchRow { s: page.s; key: "bar.notch"; fallback: true; label: Tr.t("settings-bar-notch"); desc: Tr.t("settings-bar-notch-desc") }
        SwitchRow { s: page.s; key: "bar.expand"; fallback: true; label: Tr.t("settings-bar-expand"); desc: Tr.t("settings-bar-expand-desc") }
        StepperRow {
            s: page.s; key: "bar.height"; fallback: 40; min: 28; max: 56; step: 2
            label: Tr.t("settings-bar-bar-height")
            format: v => Tr.t("settings-unit-px", { value: v })
        }
        ValueRow {
            s: page.s
            label: Tr.t("settings-bar-monitors"); desc: Tr.t("settings-bar-monitors-desc")
            readonly property var chosen: page.s.writer.read("bar.monitors", []) || []
            current: chosen.length === 0 ? "" : chosen[0]
            text: chosen.length === 0 ? Tr.t("settings-bar-monitors-all") : chosen.join(", ")
            options: [{ value: "", label: Tr.t("settings-bar-monitors-all") }].concat(
                ((page.s.foo.snapshot || {}).outputs || []).map(o => ({ value: o.name, label: o.name })))
            onPicked: value => page.s.writer.set("bar.monitors", value === "" ? [] : [value])
        }
    }

    // ---- 2. Vista previa ----
    Card {
        c: page.s.c
        padded: true
        Label { text: Tr.t("settings-bar-preview"); size: 16; weight: Font.Medium; color: page.s.c.onSurface }
        Rectangle {
            id: desk
            width: parent.width
            height: 96
            radius: Style.r(16)
            color: page.s.c.desk
            clip: true
            Rectangle {
                width: parent.width
                height: 36
                color: page.solid && !page.island ? page.s.c.card : "transparent"
            }
            Item {
                id: strip
                x: 6
                width: parent.width - 12
                height: 36
                // Izquierda
                Item {
                    id: leftSide
                    anchors.left: parent.left
                    anchors.right: notch.left
                    y: 5
                    height: 26
                    clip: true
                    Row {
                        spacing: 5
                        height: 26
                        Repeater {
                            model: page.island ? [] : page.cols.left
                            PreviewGroup { required property var modelData; readonly property var g: page.group(modelData, false); c: page.s.c; parts: g.parts; bare: g.bare }
                        }
                    }
                }
                // Notch
                Rectangle {
                    id: notch
                    anchors.horizontalCenter: parent.horizontalCenter
                    height: 32
                    width: notchRow.implicitWidth + 28
                    color: page.s.c.notch
                    bottomLeftRadius: Style.r(16)
                    bottomRightRadius: Style.r(16)
                    Ear { anchors.right: parent.left; color: page.s.c.notch; mirrored: false }
                    Ear { anchors.left: parent.right; color: page.s.c.notch; mirrored: true }
                    Row {
                        id: notchRow
                        anchors.centerIn: parent
                        height: 26
                        spacing: 10
                        Repeater {
                            model: page.island ? [].concat(page.cols.left, page.cols.center, page.cols.right) : page.cols.center
                            Row {
                                required property var modelData
                                height: 26
                                spacing: 6
                                Repeater {
                                    model: page.group(parent.modelData, true).parts
                                    PreviewPart { required property var modelData; part: modelData; inNotch: true }
                                }
                            }
                        }
                    }
                }
                // Derecha
                Item {
                    anchors.left: notch.right
                    anchors.right: parent.right
                    y: 5
                    height: 26
                    clip: true
                    Row {
                        anchors.right: parent.right
                        spacing: 5
                        height: 26
                        Repeater {
                            model: page.island ? [] : page.cols.right
                            PreviewGroup { required property var modelData; readonly property var g: page.group(modelData, false); c: page.s.c; parts: g.parts; bare: g.bare }
                        }
                    }
                }
            }
        }
    }

    // ---- 3. Ubicación de los módulos ----
    Card {
        c: page.s.c
        padded: true
        CardHeader { c: page.s.c; title: Tr.t("settings-bar-modules"); note: Tr.t("settings-bar-modules-hint") }
        Row {
            id: columnsRow
            width: parent.width
            spacing: 12
            // Como la grilla del diseño: las tres columnas con el alto de la más alta.
            readonly property real tallest: Math.max(190, ...Array.from(children).map(c => c.natural || 0))
            Repeater {
                model: [{ k: "left", title: Tr.t("settings-bar-left") },
                    { k: "center", title: page.island ? Tr.t("settings-bar-center-island") : Tr.t("settings-bar-center") },
                    { k: "right", title: Tr.t("settings-bar-right") }]
                Rectangle {
                    id: column
                    required property var modelData
                    readonly property real natural: groupsColumn.implicitHeight + 24
                    width: (columnsRow.width - 24) / 3
                    height: columnsRow.tallest
                    radius: Style.r(20)
                    color: page.s.c.low
                    Column {
                        id: groupsColumn
                        x: 12; y: 12
                        width: parent.width - 24
                        spacing: 8
                        Label { text: column.modelData.title; size: 13; weight: Font.DemiBold; color: page.s.c.variant; leftPadding: 4 }
                        Repeater {
                            model: page.cols[column.modelData.k]
                            Item {
                                id: groupBox
                                required property var modelData
                                width: groupsColumn.width
                                height: chipFlow.implicitHeight + 12
                                DashedRect { anchors.fill: parent; radius: Style.r(16); strokeColor: page.s.c.outlineVariant }
                                Flow {
                                    id: chipFlow
                                    x: 6; y: 6
                                    width: parent.width - 12
                                    spacing: 6
                                    Repeater {
                                        model: groupBox.modelData
                                        Chip {
                                            required property string modelData
                                            s: page.s
                                            text: page.names[modelData] || modelData
                                            selected: modelData === page.sel
                                            onClicked: page.sel = modelData
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
        Flow {
            width: parent.width
            spacing: 8
            Label {
                height: 36
                text: page.found ? Tr.t("settings-bar-selected", { module: page.names[page.sel] }) : Tr.t("settings-bar-pick-module")
                size: 13; color: page.s.c.variant; rightPadding: 4
            }
            Repeater {
                model: {
                    const f = page.found;
                    if (!f) return [];
                    const inGroup = page.cols[f.k][f.gi].length > 1;
                    return [
                        { label: Tr.t("settings-bar-tool-left"), op: "left", on: f.k !== "left" },
                        { label: Tr.t("settings-bar-tool-right"), op: "right", on: f.k !== "right" },
                        { label: Tr.t("settings-bar-tool-up"), op: "up", on: f.gi > 0 || f.mi > 0 },
                        { label: Tr.t("settings-bar-tool-down"), op: "down", on: f.gi < page.cols[f.k].length - 1 || f.mi < page.cols[f.k][f.gi].length - 1 },
                        { label: inGroup ? Tr.t("settings-bar-tool-split") : Tr.t("settings-bar-tool-join"), op: "group", on: inGroup || f.gi > 0 },
                        { label: Tr.t("settings-bar-tool-remove"), op: "remove", on: true }
                    ];
                }
                Button {
                    required property var modelData
                    c: page.s.c; a: page.s.a
                    small: true
                    hpad: 14
                    text: modelData.label
                    enabled_: modelData.on
                    bg: modelData.op === "remove" ? page.s.c.ec : page.s.a.sc
                    fg: modelData.op === "remove" ? page.s.c.oec : page.s.a.osc
                    onClicked: page.edit(modelData.op)
                }
            }
        }
        Flow {
            visible: page.unused.length > 0
            width: parent.width
            spacing: 8
            Label { height: 32; text: Tr.t("settings-bar-add"); size: 13; color: page.s.c.variant; rightPadding: 4 }
            Repeater {
                model: page.unused
                Chip {
                    required property string modelData
                    s: page.s
                    dashed: true
                    text: Tr.t("settings-bar-add-module", { module: page.names[modelData] })
                    onClicked: {
                        const next = JSON.parse(JSON.stringify(page.cols));
                        next.right.push([modelData]);
                        page.save(next);
                        page.sel = modelData;
                    }
                }
            }
        }
    }

    // ---- 4. Diseño de cada módulo ----
    Card {
        c: page.s.c
        padded: true
        readonly property var designs: ({
            workspaces: [["pills", "settings-bar-ws-pills", "settings-bar-ws-pills-desc"], ["numbers", "settings-bar-ws-numbers", "settings-bar-ws-numbers-desc"], ["dots", "settings-bar-ws-dots", "settings-bar-ws-dots-desc"]],
            clock: [["classic", "settings-bar-clock-classic", "settings-bar-clock-classic-desc"], ["stacked", "settings-bar-clock-stacked", "settings-bar-clock-stacked-desc"], ["time", "settings-bar-clock-time", "settings-bar-clock-time-desc"]],
            media: [["classic", "settings-bar-media-classic", "settings-bar-media-classic-desc"], ["compact", "settings-bar-media-compact", "settings-bar-media-compact-desc"], ["hidden", "settings-bar-media-hidden", "settings-bar-media-hidden-desc"]],
            sysmon: [["text", "settings-bar-sys-text", "settings-bar-sys-text-desc"], ["minimal", "settings-bar-sys-minimal", "settings-bar-sys-minimal-desc"], ["bars", "settings-bar-sys-bars", "settings-bar-sys-bars-desc"]],
            network: [["both", "settings-bar-net-both", "settings-bar-net-both-desc"], ["icon", "settings-bar-net-icon", "settings-bar-net-icon-desc"], ["text", "settings-bar-net-text", "settings-bar-net-text-desc"]],
            volume: [["both", "settings-bar-vol-both", "settings-bar-vol-both-desc"], ["icon", "settings-bar-vol-icon", "settings-bar-vol-icon-desc"], ["text", "settings-bar-vol-text", "settings-bar-vol-text-desc"]]
        })
        id: designCard
        Label { text: Tr.t("settings-bar-designs"); size: 16; weight: Font.Medium; color: page.s.c.onSurface }
        Flow {
            width: parent.width
            spacing: 8
            Accessible.role: Accessible.PageTabList
            Repeater {
                model: Object.keys(designCard.designs)
                Chip {
                    required property string modelData
                    s: page.s
                    outlined: true
                    hpad: 14
                    text: page.names[modelData]
                    selected: modelData === page.tab
                    onClicked: page.tab = modelData
                }
            }
        }
        Row {
            id: optionsRow
            width: parent.width
            spacing: 12
            Repeater {
                model: designCard.designs[page.tab]
                Control {
                    id: option
                    required property var modelData
                    readonly property bool on: page.styles[page.tab] === modelData[0]
                    c: page.s.c
                    radius: Style.r(20)
                    width: (optionsRow.width - 24) / 3
                    height: optionColumn.implicitHeight + 32
                    accessibleName: Tr.t(modelData[1])
                    Accessible.checkable: true
                    Accessible.checked: on
                    onClicked: {
                        const next = Object.assign({}, page.styles);
                        next[page.tab] = modelData[0];
                        page.s.writer.set("bar.styles", next);
                    }
                    Rectangle {
                        anchors.fill: parent
                        radius: Style.r(20)
                        color: option.hovered ? Qt.lighter(page.s.c.low, 1.15) : page.s.c.low
                        border.width: 2
                        border.color: option.on ? page.s.a.p : "transparent"
                    }
                    Column {
                        id: optionColumn
                        x: 16; y: 16
                        width: parent.width - 32
                        spacing: 12
                        Rectangle {
                            height: 30
                            radius: Style.r(15)
                            color: page.s.c.pill
                            width: optionParts.implicitWidth + 20
                            Row {
                                id: optionParts
                                anchors.centerIn: parent
                                height: 30
                                spacing: 6
                                Repeater {
                                    model: page.parts(page.tab, option.modelData[0] === "hidden" ? "compact" : option.modelData[0])
                                    PreviewPart { required property var modelData; part: modelData }
                                }
                            }
                        }
                        Label { text: Tr.t(option.modelData[1]); size: 14; weight: Font.Medium; color: page.s.c.onSurface }
                        Label { text: Tr.t(option.modelData[2]); size: 12; color: page.s.c.variant; width: parent.width; wrapMode: Text.WordWrap }
                    }
                }
            }
        }
    }
}
