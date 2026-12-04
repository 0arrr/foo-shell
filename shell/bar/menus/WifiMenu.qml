// Menú de Wi-Fi: interruptor de la radio, redes a la vista y conexión (con contraseña si hace
// falta). Todo pasa por `foo` y `food` (ver FooClient.qml).
import QtQuick
import "../../"

MenuPopup {
    id: menu

    required property var foo
    cardWidth: 320

    // Red elegida que pide contraseña.
    property string asking: ""

    function icon(name) { return name; }   // el nombre de un ícono (IconPaths.js)
    function signalGlyph(signal) {
        return icon(signal >= 75 ? "wifi" : (signal >= 50 ? "wifi-3" : (signal >= 25 ? "wifi-2" : "wifi-1")));
    }

    // Al abrir se muestra lo que ya está en memoria y se pide un escaneo nuevo.
    onOpenChanged: {
        asking = "";
        if (open && foo.system.network.wifi_enabled) {
            foo.requestWifiList(false);
            foo.requestWifiList(true);
        }
    }

    MenuHeader {
        palette_: menu.palette_
        title: Tr.t("bar-wifi-name")
        subtitle: {
            const link = menu.foo.system.network.active;
            if (!menu.foo.system.network.wifi_enabled) return Tr.t("bar-quick-off");
            return link && link.kind === "wifi" ? Tr.t("bar-wifi-connected-to", { network: link.name }) : Tr.t("bar-quick-disconnected");
        }
        on: menu.foo.system.network.wifi_enabled
        onToggled: menu.foo.toggleWifi()
    }

    Text {
        visible: !menu.foo.system.network.wifi_enabled
        width: parent.width
        wrapMode: Text.WordWrap
        text: Tr.t("bar-wifi-turn-on")
        color: menu.palette_.dim
        font { family: Fonts.family; pixelSize: 12 }
    }

    // Lista de redes.
    ListView {
        id: list
        visible: menu.foo.system.network.wifi_enabled
        width: parent.width
        height: Math.min(contentHeight, 232)
        clip: true
        spacing: 2
        model: KeyedModel { id: networks; values: menu.foo.wifiList || []; field: "ssid" }

        delegate: ListRow {
            id: net
            source: networks
            MenuRow {
                palette_: menu.palette_
                glyph: menu.signalGlyph(net.modelData.signal)
                label: net.modelData.ssid
                highlighted: net.modelData.in_use
                busy: menu.foo.wifiBusy !== ""
                status: menu.foo.wifiBusy === net.modelData.ssid ? Tr.t("bar-wifi-connecting")
                    : (net.modelData.in_use ? Tr.t("bar-wifi-status-connected")
                    : (net.modelData.security !== "" ? (net.modelData.known ? Tr.t("bar-wifi-status-saved") : Tr.t("bar-wifi-status-secured")) : ""))
                onClicked: {
                    menu.foo.wifiError = "";
                    if (net.modelData.in_use) menu.foo.disconnectWifi();
                    else if (net.modelData.security !== "" && !net.modelData.known) menu.asking = net.modelData.ssid;
                    else menu.foo.connectWifi(net.modelData.ssid, "");
                }
            }
        }
    }

    Text {
        visible: menu.foo.system.network.wifi_enabled && list.count === 0
        width: parent.width
        text: menu.foo.wifiScanning ? Tr.t("bar-wifi-scanning") : Tr.t("bar-wifi-none-found")
        color: menu.palette_.dim
        font { family: Fonts.family; pixelSize: 12 }
    }

    // Contraseña de la red elegida.
    Column {
        visible: menu.asking !== ""
        width: parent.width
        spacing: 6

        Text {
            width: parent.width
            elide: Text.ElideRight
            text: Tr.t("bar-wifi-password-for", { network: menu.asking })
            color: menu.palette_.text
            font { family: Fonts.family; pixelSize: 12 }
        }

        Rectangle {
            width: parent.width
            height: 32
            radius: Style.r(8)
            color: menu.palette_.surface
            border.width: 1
            border.color: input.activeFocus ? menu.palette_.accent : "transparent"

            TextInput {
                id: input
                anchors { fill: parent; leftMargin: 10; rightMargin: 10 }
                verticalAlignment: TextInput.AlignVCenter
                echoMode: TextInput.Password
                color: menu.palette_.text
                selectionColor: menu.palette_.accent
                font { family: Fonts.family; pixelSize: 13 }
                focus: menu.asking !== ""
                onVisibleChanged: if (visible) { text = ""; forceActiveFocus(); }
                onAccepted: {
                    if (text === "") return;
                    const ssid = menu.asking, secret = text;
                    text = "";
                    menu.asking = "";
                    menu.foo.connectWifi(ssid, secret);
                }
                Keys.onEscapePressed: { text = ""; menu.asking = ""; }
            }
        }

        Text {
            width: parent.width
            wrapMode: Text.WordWrap
            text: Tr.t("bar-wifi-password-hints")
            color: menu.palette_.dim
            font { family: Fonts.family; pixelSize: 10 }
        }
    }

    // Error de la última acción.
    Text {
        visible: menu.foo.wifiError !== ""
        width: parent.width
        wrapMode: Text.WordWrap
        // Ya viene traducido: lo arma foo en el idioma elegido.
        text: menu.foo.wifiError
        color: menu.palette_.danger
        font { family: Fonts.family; pixelSize: 12 }
    }

    // Buscar de nuevo.
    MenuRow {
        visible: menu.foo.system.network.wifi_enabled
        palette_: menu.palette_
        glyph: menu.icon("refresh")
        label: menu.foo.wifiScanning ? Tr.t("bar-scan-busy") : Tr.t("bar-wifi-scan")
        busy: menu.foo.wifiScanning
        onClicked: menu.foo.requestWifiList(true)
    }
}
