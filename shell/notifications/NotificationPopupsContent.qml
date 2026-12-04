// La pila de tarjetas en pantalla (artboard «NotifyOSD», ADR 0017): 380 de ancho, 10 entre tarjetas,
// a 56 px de arriba y 16 del borde. Las más viejas arriba y la nueva abajo, que entra deslizándose
// 24 px desde el borde con un fundido (340 ms, cubic-bezier(0.2, 0, 0, 1)). Al irse (venció, se
// descartó o la empujó una nueva) vuelve hacia el borde, se funde y se achica, y las demás se acomodan.
//
// `notifications.position`: top-right (el diseño), top-left, top-center (debajo del notch),
// bottom-right o bottom-left. `notifications.max_visible`: cuántas a la vez (food ya lo respeta).
// `notifications.group` (apagado por defecto: el diseño no agrupa): de cada aplicación, la más nueva
// y un renglón «y N más de <aplicación>» que las abre.
//
// Solo QtQuick: la ventana es NotificationPopups.qml; acá no hay Quickshell para poder probarla
// offscreen (tools/notify-sheet.sh).
import QtQuick
import "../"

Item {
    id: root

    required property var notify      // NotifyClient (o uno de mentira en la hoja)
    required property var palette_
    property var settings: ({})       // `notifications` de la configuración
    // Lo que ocupa la barra arriba y abajo (la tarjeta va 12 px más allá, como en el diseño: 44 + 12).
    property real topGap: 56
    property real bottomGap: 16
    property double now: Date.now()

    readonly property alias stack: stack
    // Las tarjetas que se ven, para que la ventana pida el desenfoque del vidrio detrás de cada una.
    property var cards: []
    readonly property string position: settings.position || "top-right"
    readonly property bool atTop: position.indexOf("top") === 0
    readonly property bool atRight: position.indexOf("right") !== -1
    readonly property bool centered: position === "top-center"
    readonly property bool grouped: settings.group === true
    readonly property int maxVisible: Math.max(1, Number(settings.max_visible) || 4)

    // Las de la pantalla, de la más vieja a la más nueva (food las manda al revés).
    readonly property var shown: notify.popups.slice(0, maxVisible).reverse()
    // Las que se están yendo: id → { item, at } (la última versión que se vio y cuándo empezó a irse).
    // Siguen en la pila con `leaving` hasta que termina la animación de salida.
    property var leaving: ({})
    property var lastShown: []
    readonly property int exitMs: Motion.on("notifications") ? Motion.ms(260) : 0
    onShownChanged: {
        const ids = {};
        for (const n of shown) ids[n.id] = true;
        const next = {};
        for (const id in leaving) if (!ids[id]) next[id] = leaving[id];
        if (exitMs > 0)
            for (const n of lastShown) if (!ids[n.id] && !next[n.id]) next[n.id] = { item: n, at: Date.now() };
        lastShown = shown;
        leaving = next;
        if (Object.keys(next).length > 0) purge.restart();
    }
    Timer {
        id: purge
        interval: root.exitMs + 40
        onTriggered: {
            const next = {}, now = Date.now();
            for (const id in root.leaving) if (now - root.leaving[id].at < root.exitMs) next[id] = root.leaving[id];
            root.leaving = next;
            if (Object.keys(next).length > 0) restart();
        }
    }
    // Lo que se dibuja: las de la pantalla y las que se están yendo, en orden de llegada (por id).
    readonly property var drawn: {
        const all = shown.slice();
        for (const id in leaving) all.push(leaving[id].item);
        return all.sort((a, b) => a.id - b.id);
    }
    readonly property var groups: {
        const order = [], byKey = {};
        for (const n of drawn) {
            // Una que se va sale sola, aunque estén agrupadas.
            const key = leaving[n.id] ? "#" + n.id : (grouped ? n.app : "#" + n.id);
            if (!byKey[key]) { byKey[key] = { key: key, app: n.app, items: [] }; order.push(byKey[key]); }
            byKey[key].items.unshift(n);   // la más nueva primero dentro del grupo
        }
        // Cada grupo va donde está su notificación más nueva.
        return order.sort((a, b) => drawn.indexOf(a.items[0]) - drawn.indexOf(b.items[0]));
    }
    property var expanded: ({})
    function toggleGroup(key) {
        const next = Object.assign({}, expanded);
        next[key] = !(expanded[key] === true);
        expanded = next;
    }
    onGroupsChanged: if (groups.length === 0 && Object.keys(expanded).length > 0) expanded = ({})
    // Las tarjetas que ya entraron: al llegar una nueva solo ella entra animada.
    property var seen: ({})

    Column {
        id: stack
        LayoutMirroring.enabled: Tr.rtl
        LayoutMirroring.childrenInherit: true
        width: 380
        x: root.centered ? (root.width - width) / 2 : (root.atRight ? root.width - width - 16 : 16)
        y: root.atTop ? root.topGap : root.height - root.bottomGap - height
        spacing: 10

        Repeater {
            model: root.groups
            delegate: Column {
                id: group
                required property var modelData
                readonly property bool open: root.expanded[modelData.key] === true
                readonly property int extra: modelData.items.length - 1
                width: stack.width
                spacing: 6

                Repeater {
                    model: group.open ? group.modelData.items : [group.modelData.items[0]]
                    delegate: NotificationCard {
                        id: nc
                        required property var modelData
                        Component.onDestruction: root.cards = root.cards.filter(x => x !== nc)
                        item: modelData
                        palette_: root.palette_
                        iconPath: root.notify.iconPath
                        now: root.now
                        // `.in`: entra 24 px desde el borde y aparece (debajo del notch, baja 8 px).
                        // Al irse hace lo mismo al revés y se achica, así las de abajo suben.
                        readonly property var gone: root.leaving[item.id] || null
                        property real appear: 1
                        opacity: appear
                        height: gone ? implicitHeight * appear : implicitHeight
                        enabled: !gone
                        transform: Translate {
                            x: root.centered ? 0 : (1 - nc.appear) * (root.atRight ? 24 : -24)
                            y: root.centered ? (1 - nc.appear) * -8 : 0
                        }
                        NumberAnimation {
                            id: enter
                            target: nc
                            property: "appear"
                            from: 0
                            to: 1
                            duration: Motion.on("notifications") ? Motion.ms(340) : 0
                            easing.type: Easing.BezierSpline
                            easing.bezierCurve: Motion.emphasized
                        }
                        NumberAnimation {
                            id: exit
                            target: nc
                            property: "appear"
                            to: 0
                            easing.type: Motion.easeOut; easing.bezierCurve: Motion.curve
                        }
                        // La salida: desde lo que falta (la tarjeta puede rehacerse a mitad de camino
                        // si llega otra, o ser la misma que ya estaba a la vista).
                        function leave(fresh) {
                            const left = Math.max(0, root.exitMs - (Date.now() - gone.at));
                            enter.stop();
                            // Donde estaba con la curva de salida (InCubic): 1 − p³.
                            if (fresh) appear = 1 - Math.pow(1 - left / Math.max(1, root.exitMs), 3);
                            exit.duration = left;
                            if (left > 0) exit.restart();
                            else appear = 0;
                        }
                        onGoneChanged: if (gone) leave(false)
                        Component.onCompleted: {
                            root.cards = root.cards.concat([nc]);
                            if (gone) { leave(true); return; }
                            if (root.seen[item.id]) return;
                            root.seen[item.id] = true;
                            if (enter.duration > 0) enter.restart();
                        }
                        onDismissed: root.notify.dismiss(item.id)
                        onActivated: key => root.notify.invoke(item.id, key)
                        onHoverChanged: on => root.notify.hold(item.id, on)
                    }
                }

                // «y N más de <aplicación>»: abrir o cerrar el grupo, o descartarlas todas.
                Rectangle {
                    visible: group.extra > 0
                    width: parent.width
                    height: 32
                    radius: Style.r(16)
                    color: root.palette_.surfaceContainerHigh
                    Text {
                        anchors { left: parent.left; leftMargin: 16; verticalCenter: parent.verticalCenter }
                        text: group.open ? Tr.t("notifications-group-collapse", { app: group.modelData.app })
                            : Tr.t("notifications-group-more", { count: group.extra, app: group.modelData.app })
                        color: root.palette_.onSurfaceVariant
                        font { family: Fonts.family; pixelSize: 12 }
                    }
                    MouseArea {
                        anchors.fill: parent
                        cursorShape: Qt.PointingHandCursor
                        onClicked: root.toggleGroup(group.modelData.key)
                    }
                    NotificationButton {
                        anchors { right: parent.right; rightMargin: 2; verticalCenter: parent.verticalCenter }
                        palette_: root.palette_
                        height: 28
                        hpad: 12
                        fontSize: 12
                        text: Tr.t("notifications-group-dismiss-all")
                        fg: root.palette_.primary
                        onClicked: group.modelData.items.forEach(n => root.notify.dismiss(n.id))
                    }
                }
            }
        }
    }
}
