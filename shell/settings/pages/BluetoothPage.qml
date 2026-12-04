// Página «Bluetooth»: el adaptador (encendido, visible, buscar 15 s), los dispositivos vinculados y los
// cercanos mientras se busca. El estado viene de food (`foo.system.bluetooth`).
import QtQuick
import "../m3"
import "../SettingsIcons.js" as Icons
import "../../"

Column {
    id: page
    required property var s
    width: parent ? parent.width : 0
    spacing: 20

    readonly property var bt: (s.foo.system && s.foo.system.bluetooth) || ({})
    readonly property bool scanning: s.foo.btScanning === true

    function meta(d) {
        if (d.connected) return d.battery !== undefined && d.battery !== null
            ? Tr.t("settings-bt-connected-battery", { battery: d.battery }) : Tr.t("settings-bt-connected");
        return Tr.t("settings-bt-paired");
    }

    Card {
        c: page.s.c
        title: Tr.t("settings-bt-adapter")
        SwitchRow {
            s: page.s
            label: Tr.t("settings-bt-power")
            checked: page.bt.powered === true
            onToggled: value => page.s.runner.run(["bluetooth", value ? "on" : "off"], () => {})
        }
        SwitchRow {
            s: page.s
            label: Tr.t("settings-bt-visible")
            checked: page.bt.discoverable === true
            onToggled: value => page.s.runner.run(["bluetooth", "discoverable", value ? "on" : "off"], () => {})
        }
        ButtonRow {
            s: page.s; filled: true
            label: Tr.t("settings-bt-scan")
            desc: page.scanning ? Tr.t("settings-bt-scanning") : Tr.t("settings-bt-scan-desc")
            button: page.scanning ? Tr.t("settings-bt-stop") : Tr.t("settings-bt-scan-button")
            buttonEnabled: page.bt.powered === true
            onPressed: page.scanning ? page.s.foo.stopBluetoothScan() : page.s.foo.scanBluetooth(15)
        }
    }

    ListCard {
        s: page.s
        visible: page.bt.powered === true && (page.bt.paired || []).length > 0
        title: Tr.t("settings-bt-mine")
        Repeater {
            model: KeyedModel { id: pairedRows; values: page.bt.paired || []; field: "address" }
            ListRow {
                id: dev
                source: pairedRows
                ListItem {
                    c: page.s.c; a: page.s.a
                    icon: Icons.get("bluetooth")
                    active: dev.modelData.connected
                    name: dev.modelData.name
                    meta: page.meta(dev.modelData)
                    button: dev.modelData.connected ? Tr.t("settings-bt-disconnect") : Tr.t("settings-bt-connect")
                    buttonEnabled: (page.s.foo.btBusy || "") === ""
                    onPressed: dev.modelData.connected ? page.s.foo.disconnectBluetooth(dev.modelData.address) : page.s.foo.connectBluetooth(dev.modelData.address)
                }
            }
        }
    }

    ListCard {
        s: page.s
        visible: page.bt.powered === true && page.scanning && (page.bt.discovered || []).length > 0
        title: Tr.t("settings-bt-nearby")
        Repeater {
            model: KeyedModel { id: nearbyRows; values: page.bt.discovered || []; field: "address" }
            ListRow {
                id: found
                source: nearbyRows
                ListItem {
                    c: page.s.c; a: page.s.a
                    icon: Icons.get("bluetooth")
                    name: found.modelData.name
                    meta: Tr.t("settings-bt-available")
                    button: Tr.t("settings-bt-pair")
                    buttonFilled: true
                    buttonEnabled: (page.s.foo.btPairing || "") === ""
                    onPressed: page.s.foo.pairBluetooth(found.modelData.address, "")
                }
            }
        }
    }
}
