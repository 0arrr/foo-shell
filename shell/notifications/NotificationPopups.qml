// Las tarjetas de notificación que se muestran en pantalla.
//
// Una ventana por monitor, y por defecto solo aparece en el monitor enfocado (`notifications.monitors`
// puede pedir todos). Las tarjetas se apilan en la
// esquina que dice `notifications.position` (arriba a la derecha por defecto), las más nuevas
// contra el borde. La ventana es transparente y solo se pueden tocar las tarjetas: el resto deja
// pasar los clics. No toma el teclado.
//
// Solo dibuja: qué se muestra, cuánto dura y qué pasa con «no molestar» lo decide food.
import QtQuick
import Quickshell
import Quickshell.Wayland
import "../"

PanelWindow {
    id: win

    required property var foo       // FooClient: monitor enfocado y configuración
    required property var notify   // NotifyClient
    required property var palette_

    // Se muestra en el monitor enfocado (o en el primero si todavía no se sabe cuál es), o en todos.
    readonly property bool onThisScreen: (foo.config.notifications || {}).monitors === "all" ? true
        : foo.focusedOutputName === ""
        ? screen === Quickshell.screens[0] : foo.focusedOutputName === screen.name
    readonly property string position: (foo.config.notifications || {}).position || "top-right"
    readonly property bool atTop: position.indexOf("top") === 0
    readonly property bool atRight: position.indexOf("right") !== -1

    // Agrupar las tarjetas de una misma aplicación (notifications.group): se ve la más nueva y un
    // renglón «N más». Un clic en el renglón las abre todas.
    readonly property bool grouped: (foo.config.notifications || {}).group !== false
    readonly property var groups: {
        const order = [], byApp = {};
        for (const n of notify.popups) {
            const key = grouped ? n.app : "#" + n.id;
            if (!byApp[key]) { byApp[key] = { key: key, app: n.app, items: [] }; order.push(byApp[key]); }
            byApp[key].items.push(n);
        }
        return order;
    }
    property var expanded: ({})
    // Las tarjetas que ya entraron animadas: al llegar una nueva solo ella entra (las demás se
    // acomodan), aunque la lista se vuelva a armar.
    property var seen: ({})
    function toggleGroup(key) {
        const next = Object.assign({}, expanded);
        next[key] = !(expanded[key] === true);
        expanded = next;
    }
    // Sin tarjetas, todo vuelve a empezar cerrado.
    onGroupsChanged: if (groups.length === 0 && Object.keys(expanded).length > 0) expanded = ({})

    visible: notify.available && notify.popups.length > 0 && onThisScreen
    anchors { top: atTop; bottom: !atTop; right: atRight; left: !atRight }
    margins { top: 12; bottom: 12; left: 12; right: 12 }
    implicitWidth: 380
    implicitHeight: Math.max(1, stack.implicitHeight)
    color: "transparent"
    exclusionMode: ExclusionMode.Ignore
    WlrLayershell.namespace: "foo-notifications"
    WlrLayershell.layer: WlrLayer.Overlay
    // Solo las tarjetas reciben clics; el resto de la ventana es transparente a ellos.
    mask: Region { item: stack }

    Column {
        // Derecha a izquierda: los anclajes y las filas de adentro se espejan solos (el
        // atributo no anda en la ventana, solo en Items).
        LayoutMirroring.enabled: Tr.rtl
        LayoutMirroring.childrenInherit: true
        id: stack
        // Las más nuevas contra el borde de la pantalla: arriba si la pila está arriba, abajo si
        // está abajo.
        anchors { top: win.atTop ? parent.top : undefined; bottom: win.atTop ? undefined : parent.bottom }
        width: parent.width
        spacing: 8

        Repeater {
            // food manda las más nuevas primero; abajo se invierte para que sigan contra el borde.
            model: win.atTop ? win.groups : win.groups.slice().reverse()
            delegate: Column {
                id: group
                required property var modelData
                readonly property bool open: win.expanded[modelData.key] === true
                readonly property int extra: modelData.items.length - 1
                width: stack.width
                spacing: 4
                // Las demás se acomodan suave cuando llega o se va una tarjeta.
                Behavior on y { NumberAnimation { duration: Motion.notificationsMs; easing.type: Motion.easeIn } }

                Repeater {
                    model: group.open ? group.modelData.items : [group.modelData.items[0]]
                    delegate: NotificationCard {
                        id: nc
                        required property var modelData
                        item: modelData
                        // Entra deslizándose desde el borde de la pantalla, con un fundido.
                        property real appear: 1
                        opacity: appear
                        transform: Translate { x: (1 - nc.appear) * (win.atRight ? 1 : -1) * 36 }
                        NumberAnimation {
                            id: enter
                            target: nc
                            property: "appear"
                            from: 0
                            to: 1
                            duration: Motion.notificationsMs
                            easing.type: Motion.easeIn
                        }
                        Component.onCompleted: {
                            if (win.seen[item.id]) return;
                            win.seen[item.id] = true;
                            enter.restart();
                        }
                        palette_: win.palette_
                        onDismissed: win.notify.dismiss(item.id)
                        onActivated: key => win.notify.invoke(item.id, key)
                        onHoverChanged: on => win.notify.hold(item.id, on)
                    }
                }

                // «N más de <aplicación>»: abrir, cerrar o descartarlas todas.
                Rectangle {
                    visible: group.extra > 0
                    width: parent.width
                    height: 28
                    radius: 10
                    color: win.palette_.surface
                    Text {
                        anchors { left: parent.left; leftMargin: 14; verticalCenter: parent.verticalCenter }
                        text: group.open ? Tr.t("notifications-group-collapse", { app: group.modelData.app })
                            : Tr.t("notifications-group-more", { count: group.extra, app: group.modelData.app })
                        color: win.palette_.text
                        font { family: Fonts.family; pixelSize: 11 }
                    }
                    MouseArea {
                        anchors { left: parent.left; right: dismissAll.left; top: parent.top; bottom: parent.bottom }
                        cursorShape: Qt.PointingHandCursor
                        onClicked: win.toggleGroup(group.modelData.key)
                    }
                    Text {
                        id: dismissAll
                        anchors { right: parent.right; rightMargin: 14; verticalCenter: parent.verticalCenter }
                        text: Tr.t("notifications-group-dismiss-all")
                        color: dismissArea.containsMouse ? win.palette_.danger : win.palette_.dim
                        font { family: Fonts.family; pixelSize: 11 }
                        MouseArea {
                            id: dismissArea
                            anchors { fill: parent; margins: -4 }
                            hoverEnabled: true
                            cursorShape: Qt.PointingHandCursor
                            onClicked: group.modelData.items.forEach(n => win.notify.dismiss(n.id))
                        }
                    }
                }
            }
        }
    }
}
