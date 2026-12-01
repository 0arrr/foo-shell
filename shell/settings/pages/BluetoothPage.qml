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
            model: page.bt.paired || []
            ListItem {
                required property var modelData
                c: page.s.c; a: page.s.a
                icon: Icons.get("bluetooth")
                active: modelData.connected
                name: modelData.name
                meta: page.meta(modelData)
                button: modelData.connected ? Tr.t("settings-bt-disconnect") : Tr.t("settings-bt-connect")
                buttonEnabled: (page.s.foo.btBusy || "") === ""
                onPressed: modelData.connected ? page.s.foo.disconnectBluetooth(modelData.address) : page.s.foo.connectBluetooth(modelData.address)
            }
        }
    }

    ListCard {
        s: page.s
        visible: page.bt.powered === true && page.scanning && (page.bt.discovered || []).length > 0
        title: Tr.t("settings-bt-nearby")
        Repeater {
            model: page.bt.discovered || []
            ListItem {
                required property var modelData
                c: page.s.c; a: page.s.a
                icon: Icons.get("bluetooth")
                name: modelData.name
                meta: Tr.t("settings-bt-available")
                button: Tr.t("settings-bt-pair")
                buttonFilled: true
                buttonEnabled: (page.s.foo.btPairing || "") === ""
                onPressed: page.s.foo.pairBluetooth(modelData.address, "")
            }
        }
    }
}
