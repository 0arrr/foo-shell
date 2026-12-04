// Página «Red»: Wi-Fi, modo avión, la conexión por cable, las redes a la vista y las guardadas. El
// estado viene de food (`foo.system.network`, al día solo); las listas, de `foo network … --json`.
import QtQuick
import "../m3"
import "../SettingsIcons.js" as Icons
import "../../"

Column {
    id: page
    required property var s
    width: parent ? parent.width : 0
    spacing: 20

    readonly property var net: (s.foo.system && s.foo.system.network) || ({})
    readonly property bool wifiOn: net.wifi_enabled === true
    readonly property bool airplane: net.airplane === true
    readonly property var wiredList: net.wired || []
    // La red que pide contraseña (se escribe en un campo debajo de ella).
    property string asking: ""

    Query { id: saved; s: page.s; args: ["network", "saved"] }
    Component.onCompleted: if (s.foo.requestWifiList) s.foo.requestWifiList(false)
    Timer { interval: 10000; running: page.wifiOn; repeat: true; onTriggered: if (page.s.foo.requestWifiList) page.s.foo.requestWifiList(false) }
    Connections {
        target: page.s.foo
        ignoreUnknownSignals: true
        function onWifiBusyChanged() { if (page.s.foo.wifiBusy === "") saved.refresh(); }
    }

    function quality(signal) {
        if (signal >= 75) return Tr.t("settings-network-signal-excellent");
        if (signal >= 50) return Tr.t("settings-network-signal-good");
        if (signal >= 25) return Tr.t("settings-network-signal-fair");
        return Tr.t("settings-network-signal-weak");
    }
    function speed(mbps) {
        return mbps >= 1000 ? Tr.t("settings-network-gbps", { value: Math.round(mbps / 100) / 10 })
            : Tr.t("settings-network-mbps", { value: mbps });
    }
    function wiredDesc(w) {
        if (!w.connected) return w.state === "unavailable" ? Tr.t("settings-network-no-cable") : Tr.t("settings-network-disconnected");
        const parts = [Tr.t("settings-network-connected")];
        if (w.speed) parts.push(speed(w.speed));
        if (w.ipv4) parts.push(Tr.t("settings-network-ip", { ip: w.ipv4 }));
        return parts.join(" · ");
    }

    Card {
        c: page.s.c
        title: Tr.t("settings-network-connections")
        SwitchRow {
            s: page.s
            visible: page.net.wifi_present !== false
            label: Tr.t("settings-network-wifi")
            checked: page.wifiOn
            onToggled: value => page.s.runner.run(["network", "wifi", value ? "on" : "off"], () => {})
        }
        SwitchRow {
            s: page.s
            label: Tr.t("settings-network-airplane"); desc: Tr.t("settings-network-airplane-desc")
            checked: page.airplane
            onToggled: value => page.s.runner.run(["network", "airplane", value ? "on" : "off"], () => {})
        }
        Repeater {
            model: page.wiredList
            ButtonRow {
                required property var modelData
                s: page.s
                label: Tr.t("settings-network-wired", { device: modelData.device })
                desc: page.wiredDesc(modelData)
                button: Tr.t("settings-network-details")
                buttonEnabled: page.net.connection_editor !== false
                onPressed: page.s.runner.run(["launch", "nm-connection-editor"], () => {})
            }
        }
    }

    ListCard {
        s: page.s
        visible: page.wifiOn && !page.airplane && (page.s.foo.wifiList || []).length > 0
        title: Tr.t("settings-network-available")
        Repeater {
            model: KeyedModel { id: networks; values: (page.s.foo.wifiList || []).slice(0, 12); field: "ssid" }
            ListRow {
                id: ap
                source: networks
                Column {
                    width: parent.width
                    ListItem {
                        c: page.s.c; a: page.s.a
                        icon: Icons.get("network")
                        active: ap.modelData.in_use
                        name: ap.modelData.ssid
                        meta: (ap.modelData.in_use ? [Tr.t("settings-network-connected-f")] : [])
                            .concat([ap.modelData.security || Tr.t("settings-network-open"), page.quality(ap.modelData.signal)]).join(" · ")
                        button: ap.modelData.in_use ? Tr.t("settings-network-disconnect") : Tr.t("settings-network-connect")
                        buttonFilled: !ap.modelData.in_use
                        buttonEnabled: (page.s.foo.wifiBusy || "") === ""
                        onPressed: {
                            if (ap.modelData.in_use) page.s.foo.disconnectWifi();
                            else if (ap.modelData.known || !ap.modelData.security) page.s.foo.connectWifi(ap.modelData.ssid, "");
                            else page.asking = page.asking === ap.modelData.ssid ? "" : ap.modelData.ssid;
                        }
                    }
                    PasswordField {
                        visible: page.asking === ap.modelData.ssid
                        s: page.s
                        onSubmitted: password => { page.s.foo.connectWifi(ap.modelData.ssid, password); page.asking = ""; }
                    }
                }
            }
        }
    }

    ListCard {
        id: savedCard
        s: page.s
        readonly property var items: (saved.value || []).filter(n => !n.type || n.type === "wifi" || String(n.type).indexOf("wireless") >= 0)
        visible: items.length > 0
        title: Tr.t("settings-network-saved")
        Repeater {
            model: KeyedModel { id: savedRows; values: savedCard.items; field: "name" }
            ListRow {
                id: known
                source: savedRows
                ListItem {
                    c: page.s.c; a: page.s.a
                    icon: Icons.get("network")
                    name: known.modelData.name
                    meta: known.modelData.autoconnect ? Tr.t("settings-network-autoconnect") : Tr.t("settings-network-saved-one")
                    button: Tr.t("settings-network-forget")
                    onPressed: page.s.runner.run(["network", "forget", known.modelData.name], () => saved.refresh())
                }
            }
        }
    }
}
