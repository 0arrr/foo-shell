// Menú de notificaciones: «no molestar» y el historial. Las tarjetas son las mismas que las de
// pantalla; un clic en una ejecuta su acción por defecto (o la descarta). Todo pasa por `foo notify`
// y `food` (ver notifications/NotifyClient.qml).
import QtQuick
import "../../notifications"
import "../../"

MenuPopup {
    id: menu

    required property var notify
    cardWidth: 400

    // "hace 5 min": se recalcula cada medio minuto mientras el menú está abierto.
    property double now: Date.now()
    onOpenChanged: if (open) now = Date.now()
    Timer {
        interval: 30000
        running: menu.open
        repeat: true
        onTriggered: menu.now = Date.now()
    }

    function ago(ms) {
        const seconds = Math.max(0, Math.floor((now - ms) / 1000));
        if (seconds < 60) return Tr.t("notifications-time-now");
        const minutes = Math.floor(seconds / 60);
        if (minutes < 60) return Tr.t("notifications-time-minutes", { minutes: minutes });
        const hours = Math.floor(minutes / 60);
        if (hours < 24) return Tr.t("notifications-time-hours", { hours: hours });
        return Tr.t("notifications-time-days", { days: Math.floor(hours / 24) });
    }

    MenuHeader {
        palette_: menu.palette_
        title: Tr.t("notifications-dnd")
        subtitle: menu.notify.count === 0 ? Tr.t("notifications-empty")
            : Tr.t("notifications-saved", { count: menu.notify.count })
        on: menu.notify.dnd
        onToggled: menu.notify.toggleDnd()
    }

    Text {
        visible: menu.notify.count === 0
        width: parent.width
        wrapMode: Text.WordWrap
        text: menu.notify.dnd ? Tr.t("notifications-dnd-hint")
                              : Tr.t("notifications-all-caught-up")
        color: menu.palette_.dim
        font { family: Fonts.family; pixelSize: 12 }
    }

    // Las notificaciones agrupadas por aplicación (la más nueva de cada una arriba). Un grupo con
    // varias muestra solo la más nueva y «N más»; un clic en el encabezado lo abre.
    readonly property var groups: {
        const order = [], byApp = {};
        for (const n of notify.items) {
            if (!byApp[n.app]) { byApp[n.app] = { app: n.app, items: [] }; order.push(byApp[n.app]); }
            byApp[n.app].items.push(n);
        }
        return order;
    }
    property var expanded: ({})
    function toggleGroup(app) {
        const next = Object.assign({}, expanded);
        next[app] = !(expanded[app] === true);
        expanded = next;
    }

    Flickable {
        id: scroller
        visible: menu.notify.count > 0
        width: parent.width
        height: Math.min(groupsColumn.implicitHeight, 380)
        contentHeight: groupsColumn.implicitHeight
        clip: true
        boundsBehavior: Flickable.StopAtBounds

        Column {
            id: groupsColumn
            width: scroller.width
            spacing: 10

            Repeater {
                model: menu.groups
                delegate: Column {
                    id: group
                    required property var modelData
                    readonly property bool several: modelData.items.length > 1
                    readonly property bool open: !several || menu.expanded[modelData.app] === true
                    width: groupsColumn.width
                    spacing: 6

                    // Encabezado del grupo: la aplicación, cuántas son y descartarlas todas.
                    Item {
                        visible: group.several
                        width: parent.width
                        height: 22
                        Text {
                            anchors { left: parent.left; verticalCenter: parent.verticalCenter }
                            text: (group.open ? "▾ " : "▸ ") + Tr.t("notifications-group-header", { app: group.modelData.app, count: group.modelData.items.length })
                            color: menu.palette_.accent
                            font { family: Fonts.family; pixelSize: 12; bold: true }
                        }
                        MouseArea {
                            anchors { left: parent.left; right: dismissAll.left; top: parent.top; bottom: parent.bottom }
                            cursorShape: Qt.PointingHandCursor
                            onClicked: menu.toggleGroup(group.modelData.app)
                        }
                        Text {
                            id: dismissAll
                            anchors { right: parent.right; verticalCenter: parent.verticalCenter }
                            text: Tr.t("notifications-group-dismiss-all")
                            color: dismissAllArea.containsMouse ? menu.palette_.danger : menu.palette_.dim
                            font { family: Fonts.family; pixelSize: 11 }
                            MouseArea {
                                id: dismissAllArea
                                anchors { fill: parent; margins: -4 }
                                hoverEnabled: true
                                cursorShape: Qt.PointingHandCursor
                                onClicked: group.modelData.items.forEach(n => menu.notify.dismiss(n.id))
                            }
                        }
                    }

                    Repeater {
                        model: group.open ? group.modelData.items : [group.modelData.items[0]]
                        delegate: NotificationCard {
                            required property var modelData
                            item: modelData
                            meta: menu.ago(modelData.time_ms)
                            palette_: menu.palette_
                            width: group.width
                            onDismissed: menu.notify.dismiss(item.id)
                            onActivated: key => menu.notify.invoke(item.id, key)
                        }
                    }

                    Text {
                        visible: !group.open
                        width: parent.width
                        horizontalAlignment: Text.AlignHCenter
                        text: Tr.t("notifications-group-more", { count: group.modelData.items.length - 1, app: group.modelData.app })
                        color: menu.palette_.dim
                        font { family: Fonts.family; pixelSize: 11 }
                        MouseArea {
                            anchors { fill: parent; margins: -4 }
                            cursorShape: Qt.PointingHandCursor
                            onClicked: menu.toggleGroup(group.modelData.app)
                        }
                    }
                }
            }
        }
    }

    MenuRow {
        visible: menu.notify.count > 0
        palette_: menu.palette_
        glyph: String.fromCodePoint(0xF01B4)
        label: Tr.t("notifications-clear-all")
        onClicked: menu.notify.clear()
    }
}
