// El editor del orden de la barra: cuatro columnas (inicio, centro, fin y ocultos) con un chip por
// módulo. Se arrastra un chip a otra columna o a otra posición y, al soltarlo, se manda
// `foo bar move <módulo> <parte> <posición>` (lo mismo que se puede hacer desde la terminal).
//
// Mientras se arrastra, el chip original queda apagado en su lugar, una copia sigue al puntero y una
// raya marca dónde va a caer. Soltar fuera de las columnas no cambia nada.
//
// También se maneja con el teclado: un clic (o Tab) selecciona un módulo; ← y → lo pasan a la parte
// anterior o siguiente (inicio, centro, fin y ocultos), ↑ y ↓ lo suben o bajan dentro de su parte, y
// Supr lo oculta. Esc suelta la selección.
import QtQuick
import "../"

Item {
    id: root

    required property var writer
    required property var palette_

    // La lista de módulos: tiene que ser la misma que `BAR_MODULES` de foo-config (una prueba de
    // Rust lo comprueba). `label` es el nombre corto que se ve en el chip.
    readonly property var modules: [
        { id: "launcher", label: Tr.t("settings-bar-module-launcher") },
        { id: "workspaces", label: Tr.t("settings-bar-module-workspaces") },
        { id: "title", label: Tr.t("settings-bar-module-title") },
        { id: "clock", label: Tr.t("settings-bar-module-clock") },
        { id: "foodies", label: Tr.t("settings-bar-module-foodies") },
        { id: "tray", label: Tr.t("settings-bar-module-tray") },
        { id: "notifications", label: Tr.t("settings-bar-module-notifications") },
        { id: "media", label: Tr.t("settings-bar-module-media") },
        { id: "cpu", label: Tr.t("settings-bar-module-cpu") },
        { id: "memory", label: Tr.t("settings-bar-module-memory") },
        { id: "network", label: Tr.t("settings-bar-module-network") },
        { id: "wifi", label: Tr.t("settings-bar-module-wifi") },
        { id: "bluetooth", label: Tr.t("settings-bar-module-bluetooth") },
        { id: "volume", label: Tr.t("settings-bar-module-volume") },
        { id: "battery", label: Tr.t("settings-bar-module-battery") },
        { id: "settings", label: Tr.t("settings-bar-module-settings") },
        { id: "status", label: Tr.t("settings-bar-module-status") }
    ]
    readonly property var sections: [
        { key: "start", title: Tr.t("settings-bar-layout-start"), hint: Tr.t("settings-bar-layout-start-hint") },
        { key: "center", title: Tr.t("settings-bar-layout-center"), hint: "" },
        { key: "end", title: Tr.t("settings-bar-layout-end"), hint: Tr.t("settings-bar-layout-end-hint") },
        { key: "hidden", title: Tr.t("settings-bar-layout-hidden"), hint: Tr.t("settings-bar-layout-hidden-hint") }
    ]

    readonly property int chipHeight: 30
    readonly property int gap: 6
    readonly property int headerHeight: 44
    readonly property int columnGap: 10

    // Lo que dice la configuración, o lo que se acaba de soltar y todavía no llegó de vuelta.
    property var optimistic: null
    readonly property var config: writer.read("bar.layout", ({ start: [], center: [], end: [] }))
    readonly property var lists: {
        const base = optimistic || { start: config.start || [], center: config.center || [], end: config.end || [] };
        const used = [].concat(base.start, base.center, base.end);
        return {
            start: base.start,
            center: base.center,
            end: base.end,
            hidden: modules.map(m => m.id).filter(id => used.indexOf(id) === -1)
        };
    }

    function labelOf(id) {
        const found = modules.find(m => m.id === id);
        return found ? found.label : id;
    }

    // --- Arrastre ---
    property string dragId: ""
    property string dragOrigin: ""
    property bool dragging: false
    property point dragPoint: Qt.point(0, 0)
    // Dónde caería ahora: { section, index } (index entre los demás chips, sin contar el arrastrado).
    property var target: null
    property var colItems: ({})
    property var repeaters: ({})

    function register(key, column, repeater) {
        colItems[key] = column;
        repeaters[key] = repeater;
    }

    // Los chips de una columna sin el que se arrastra.
    function others(key) {
        const rep = repeaters[key];
        const out = [];
        if (!rep) return out;
        for (let i = 0; i < rep.count; i++) {
            const item = rep.itemAt(i);
            if (item && item.moduleId !== dragId) out.push(item);
        }
        return out;
    }

    function targetAt(point) {
        for (const s of sections) {
            const col = colItems[s.key];
            if (!col) continue;
            const p = col.mapFromItem(root, point.x, point.y);
            if (p.x < 0 || p.x > col.width || p.y < 0 || p.y > col.height) continue;
            let index = 0;
            for (const item of others(s.key)) {
                if (point.y > item.mapToItem(root, 0, item.height / 2).y) index++;
                else break;
            }
            return { section: s.key, index: index };
        }
        return null;
    }

    // La y (en el editor) de la raya que marca dónde cae el chip.
    function markerY(t) {
        const list = others(t.section);
        if (list.length === 0) {
            return colItems[t.section].mapToItem(root, 0, headerHeight).y;
        }
        if (t.index === 0) return list[0].mapToItem(root, 0, 0).y - gap / 2 - 1;
        const prev = list[Math.min(t.index, list.length) - 1];
        return prev.mapToItem(root, 0, prev.height).y + gap / 2 - 1;
    }

    function beginDrag(id, section) {
        dragId = id;
        dragOrigin = section;
        dragging = true;
    }

    function moveDrag(point) {
        dragPoint = point;
        target = targetAt(point);
    }

    // Manda el movimiento (`foo bar move`) y lo muestra al instante; `food` lo confirma enseguida con
    // la configuración. `index` es entre los demás módulos de la parte de destino (desde 0).
    function commitMove(id, section, index) {
        const next = { start: lists.start.slice(), center: lists.center.slice(), end: lists.end.slice() };
        for (const key of ["start", "center", "end"]) next[key] = next[key].filter(m => m !== id);
        if (section !== "hidden") next[section].splice(Math.min(index, next[section].length), 0, id);
        optimistic = next;
        writer.run(["bar", "move", id, section, String(index + 1)]);
    }

    function endDrag() {
        const t = target;
        const id = dragId;
        const origin = dragOrigin;
        dragging = false;
        dragId = "";
        target = null;
        if (!t || id === "") return;
        // Soltarlo donde estaba no cambia nada.
        const originIndex = lists[origin].indexOf(id);
        if (t.section === origin && t.index === originIndex) return;
        commitMove(id, t.section, t.index);
    }

    // --- Teclado ---
    property string selectedId: ""
    readonly property var sectionOrder: ["start", "center", "end", "hidden"]

    function sectionOf(id) {
        for (const key of sectionOrder) if (lists[key].indexOf(id) !== -1) return key;
        return "hidden";
    }

    // dx: pasa a otra parte; dy: sube o baja dentro de la suya.
    function moveSelected(dx, dy) {
        if (selectedId === "") {
            // Sin selección, una flecha elige el primero (de inicio, o el primero que haya).
            const first = sectionOrder.map(k => lists[k][0]).find(m => m !== undefined);
            if (first) selectedId = first;
            return;
        }
        const id = selectedId;
        const section = sectionOf(id);
        const list = lists[section];
        const at = list.indexOf(id);
        if (dy !== 0) {
            const to = Math.max(0, Math.min(list.length - 1, at + dy));
            if (to !== at) commitMove(id, section, to);
        } else if (dx !== 0) {
            const toSection = sectionOrder[Math.max(0, Math.min(sectionOrder.length - 1, sectionOrder.indexOf(section) + dx))];
            if (toSection !== section) commitMove(id, toSection, Math.min(at, lists[toSection].length));
        }
    }

    activeFocusOnTab: true
    Keys.onPressed: event => {
        let handled = true;
        if (event.key === Qt.Key_Left) moveSelected(-1, 0);
        else if (event.key === Qt.Key_Right) moveSelected(1, 0);
        else if (event.key === Qt.Key_Up) moveSelected(0, -1);
        else if (event.key === Qt.Key_Down) moveSelected(0, 1);
        else if ((event.key === Qt.Key_Delete || event.key === Qt.Key_Backspace) && selectedId !== "") {
            if (sectionOf(selectedId) !== "hidden") commitMove(selectedId, "hidden", 0);
        } else if (event.key === Qt.Key_Escape && selectedId !== "") selectedId = "";
        else handled = false;
        event.accepted = handled;
    }

    Connections {
        target: root.writer.foo
        function onConfigChanged() { root.optimistic = null; }
    }

    readonly property int maxChips: Math.max(4, lists.start.length, lists.center.length, lists.end.length, lists.hidden.length) + 1
    readonly property real columnWidth: (width - 3 * columnGap) / 4
    width: parent ? parent.width : 0
    height: headerHeight + maxChips * (chipHeight + gap) + 12

    Row {
        spacing: root.columnGap

        Repeater {
            model: root.sections
            delegate: Rectangle {
                id: column
                required property var modelData
                width: root.columnWidth
                height: root.height
                radius: Style.r(12)
                color: "transparent"
                border.width: 1
                border.color: root.target && root.target.section === modelData.key ? root.palette_.accent : root.palette_.surface

                Component.onCompleted: root.register(modelData.key, column, chips)

                Column {
                    anchors { left: parent.left; right: parent.right; top: parent.top; leftMargin: 8; rightMargin: 8; topMargin: 8 }
                    spacing: 0
                    Text {
                        text: column.modelData.title
                        color: root.palette_.text
                        font { family: Fonts.family; pixelSize: 12; bold: true }
                    }
                    Text {
                        text: column.modelData.hint
                        height: 16
                        color: root.palette_.dim
                        font { family: Fonts.family; pixelSize: 10 }
                    }
                }

                Column {
                    anchors { left: parent.left; right: parent.right; top: parent.top; leftMargin: 8; rightMargin: 8; topMargin: root.headerHeight }
                    spacing: root.gap
                    Repeater {
                        id: chips
                        model: root.lists[column.modelData.key]
                        delegate: Rectangle {
                            id: chip
                            required property string modelData
                            readonly property string moduleId: modelData
                            readonly property bool lifted: root.dragging && root.dragId === modelData
                            readonly property bool picked: root.selectedId === modelData
                            width: parent.width
                            height: root.chipHeight
                            radius: Style.r(8)
                            color: root.palette_.surface
                            border.width: picked ? 2 : 0
                            border.color: root.palette_.accent
                            opacity: lifted ? 0.3 : 1

                            Text {
                                anchors { fill: parent; leftMargin: 10; rightMargin: 8 }
                                verticalAlignment: Text.AlignVCenter
                                elide: Text.ElideRight
                                text: root.labelOf(chip.modelData)
                                color: root.palette_.text
                                font { family: Fonts.family; pixelSize: 12 }
                            }

                            MouseArea {
                                id: area
                                anchors.fill: parent
                                cursorShape: pressed ? Qt.ClosedHandCursor : Qt.OpenHandCursor
                                property point start
                                onPressed: mouse => {
                                    start = mapToItem(root, mouse.x, mouse.y);
                                    // Seleccionar un módulo lleva el foco al editor (para el teclado).
                                    root.selectedId = chip.modelData;
                                    root.forceActiveFocus();
                                }
                                onPositionChanged: mouse => {
                                    if (!pressed) return;
                                    const point = mapToItem(root, mouse.x, mouse.y);
                                    if (!root.dragging) {
                                        // Un clic suelto no es un arrastre: hace falta moverse un poco.
                                        if (Math.abs(point.x - start.x) + Math.abs(point.y - start.y) < 8) return;
                                        root.beginDrag(chip.modelData, column.modelData.key);
                                    }
                                    root.moveDrag(point);
                                }
                                onReleased: if (root.dragging) root.endDrag()
                                onCanceled: if (root.dragging) root.endDrag()
                            }
                        }
                    }
                }
            }
        }
    }

    // La raya que marca dónde va a caer el chip.
    Rectangle {
        visible: root.dragging && root.target !== null
        z: 50
        height: 3
        radius: Style.r(1.5)
        color: root.palette_.accent
        width: root.columnWidth - 20
        x: root.target ? root.sections.findIndex(s => s.key === root.target.section) * (root.columnWidth + root.columnGap) + 10 : 0
        y: root.target ? root.markerY(root.target) : 0
    }

    // La copia que sigue al puntero.
    Rectangle {
        visible: root.dragging
        z: 100
        width: Math.min(160, root.columnWidth - 16)
        height: root.chipHeight
        radius: Style.r(8)
        color: root.palette_.accent
        x: root.dragPoint.x - width / 2
        y: root.dragPoint.y - height / 2
        Text {
            anchors { fill: parent; leftMargin: 10; rightMargin: 8 }
            verticalAlignment: Text.AlignVCenter
            elide: Text.ElideRight
            text: root.labelOf(root.dragId)
            color: root.palette_.base
            font { family: Fonts.family; pixelSize: 12; bold: true }
        }
    }
}
