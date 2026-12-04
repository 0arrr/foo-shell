// La pila de tarjetas en pantalla (artboard «NotifyOSD», ADR 0017): 380 de ancho, 10 entre tarjetas,
// a 56 px de arriba y 16 del borde. Las más viejas arriba y la nueva abajo, que entra deslizándose
// 24 px desde el borde con un fundido (340 ms, cubic-bezier(0.2, 0, 0, 1)).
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
    readonly property var groups: {
        const order = [], byKey = {};
        for (const n of shown) {
            const key = grouped ? n.app : "#" + n.id;
            if (!byKey[key]) { byKey[key] = { key: key, app: n.app, items: [] }; order.push(byKey[key]); }
            byKey[key].items.unshift(n);   // la más nueva primero dentro del grupo
        }
        // Cada grupo va donde está su notificación más nueva.
        return order.sort((a, b) => shown.indexOf(a.items[0]) - shown.indexOf(b.items[0]));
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
                        property real appear: 1
                        opacity: appear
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
                        Component.onCompleted: {
                            root.cards = root.cards.concat([nc]);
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
