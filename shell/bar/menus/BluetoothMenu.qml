// Menú de Bluetooth: interruptor del adaptador, dispositivos emparejados (un clic los conecta o
// desconecta; con el mouse encima se pueden olvidar) y dispositivos cercanos para emparejar.
//
// Emparejar: "Buscar dispositivos" mira alrededor 12 segundos; con el dispositivo en modo de
// emparejamiento aparece en "Cercanos" y un clic lo empareja. Si pide un PIN, el menú lo pide.
// Los dispositivos que exigen comparar o escribir un código de seis cifras no se pueden
// emparejar desde acá (no está previsto). Todo pasa por `foo` y `food` (ver FooClient.qml).
import QtQuick
import "../../"

MenuPopup {
    id: menu

    required property var foo
    cardWidth: 340

    // Dispositivo al que se le pidió "olvidar" y espera la confirmación.
    property string confirming: ""

    function icon(name) { return name; }   // el nombre de un ícono (IconPaths.js)
    function glyphFor(kind) {
        // Íconos de Material Design según el tipo que informa BlueZ.
        if (kind === "audio-headset" || kind === "audio-headphones") return icon("headphones");
        if (kind === "input-keyboard") return icon("keyboard");
        if (kind === "input-mouse") return icon("mouse");
        if (kind === "input-gaming") return icon("gamepad");
        if (kind === "phone") return icon("phone");
        return icon("speaker");   // altavoz u otro
    }
    // Qué tan cerca está, según la señal (dBm).
    function proximity(rssi) {
        if (rssi === null || rssi === undefined) return "";
        return rssi >= -60 ? Tr.t("bar-bluetooth-near") : (rssi >= -75 ? Tr.t("bar-bluetooth-midway") : Tr.t("bar-bluetooth-far"));
    }

    onOpenChanged: {
        confirming = "";
        if (open) { foo.btError = ""; foo.btPinFor = ""; }
    }

    // La confirmación de "olvidar" vence a los 3 segundos.
    Timer {
        id: confirmTimer
        interval: 3000
        onTriggered: menu.confirming = ""
    }

    MenuHeader {
        palette_: menu.palette_
        title: Tr.t("bar-bluetooth-name")
        subtitle: {
            const b = menu.foo.system.bluetooth;
            if (!b.powered) return Tr.t("bar-quick-off");
            return b.connected.length > 0 ? Tr.t("bar-bluetooth-connected-count", { count: b.connected.length }) : Tr.t("bar-quick-on");
        }
        on: menu.foo.system.bluetooth.powered
        onToggled: menu.foo.toggleBluetooth()
    }

    Text {
        visible: !menu.foo.system.bluetooth.powered
        width: parent.width
        wrapMode: Text.WordWrap
        text: Tr.t("bar-bluetooth-turn-on")
        color: menu.palette_.dim
        font { family: Fonts.family; pixelSize: 12 }
    }

    // --- Emparejados ---
    ListView {
        id: list
        visible: menu.foo.system.bluetooth.powered && count > 0
        width: parent.width
        height: Math.min(contentHeight, 176)
        clip: true
        spacing: 2
        model: KeyedModel { id: pairedRows; values: menu.foo.system.bluetooth.paired || []; field: "address" }

        delegate: ListRow {
            id: dev
            source: pairedRows
            MenuRow {
                palette_: menu.palette_
                glyph: menu.glyphFor(dev.modelData.icon)
                label: dev.modelData.name
                highlighted: dev.modelData.connected
                busy: menu.foo.btBusy !== ""
                actionGlyph: menu.icon("trash")   // papelera
                status: menu.confirming === dev.modelData.address ? Tr.t("bar-bluetooth-forget")
                    : (menu.foo.btBusy === dev.modelData.address
                        ? (dev.modelData.connected ? Tr.t("bar-bluetooth-disconnecting") : Tr.t("bar-bluetooth-connecting"))
                        : (dev.modelData.connected
                            ? (dev.modelData.battery !== null && dev.modelData.battery !== undefined
                                ? dev.modelData.battery + "%" : Tr.t("bar-bluetooth-status-connected"))
                            : ""))
                onClicked: {
                    menu.confirming = "";
                    if (dev.modelData.connected) menu.foo.disconnectBluetooth(dev.modelData.address);
                    else menu.foo.connectBluetooth(dev.modelData.address);
                }
                // Olvidar pide confirmar con un segundo clic.
                onActionClicked: {
                    if (menu.confirming === dev.modelData.address) {
                        menu.confirming = "";
                        menu.foo.forgetBluetooth(dev.modelData.address);
                    } else {
                        menu.confirming = dev.modelData.address;
                        confirmTimer.restart();
                    }
                }
            }
        }
    }

    Text {
        visible: menu.foo.system.bluetooth.powered && list.count === 0
        width: parent.width
        wrapMode: Text.WordWrap
        text: Tr.t("bar-bluetooth-no-paired")
        color: menu.palette_.dim
        font { family: Fonts.family; pixelSize: 12 }
    }

    // --- Cercanos ---
    Text {
        visible: menu.foo.system.bluetooth.powered && nearby.count > 0
        text: Tr.t("bar-bluetooth-nearby")
        color: menu.palette_.dim
        font { family: Fonts.family; pixelSize: 11; bold: true }
    }

    ListView {
        id: nearby
        visible: menu.foo.system.bluetooth.powered && count > 0
        width: parent.width
        height: Math.min(contentHeight, 176)
        clip: true
        spacing: 2
        model: KeyedModel { id: nearbyRows; values: menu.foo.system.bluetooth.discovered || []; field: "address" }

        delegate: ListRow {
            id: found
            source: nearbyRows
            MenuRow {
                palette_: menu.palette_
                glyph: menu.glyphFor(found.modelData.icon)
                label: found.modelData.name
                busy: menu.foo.btPairing !== "" || menu.foo.btBusy !== ""
                status: menu.foo.btPairing === found.modelData.address ? Tr.t("bar-bluetooth-pairing")
                    : menu.proximity(found.modelData.rssi)
                onClicked: menu.foo.pairBluetooth(found.modelData.address, "")
            }
        }
    }

    // PIN del dispositivo que lo pidió.
    Column {
        visible: menu.foo.btPinFor !== ""
        width: parent.width
        spacing: 6

        Text {
            width: parent.width
            wrapMode: Text.WordWrap
            text: Tr.t("bar-bluetooth-pin-hint")
            color: menu.palette_.text
            font { family: Fonts.family; pixelSize: 12 }
        }

        Rectangle {
            width: parent.width
            height: 32
            radius: Style.r(8)
            color: menu.palette_.surface
            border.width: 1
            border.color: pin.activeFocus ? menu.palette_.accent : "transparent"

            TextInput {
                id: pin
                anchors { fill: parent; leftMargin: 10; rightMargin: 10 }
                verticalAlignment: TextInput.AlignVCenter
                color: menu.palette_.text
                selectionColor: menu.palette_.accent
                font { family: Fonts.family; pixelSize: 13 }
                onVisibleChanged: if (visible) { text = ""; forceActiveFocus(); }
                onAccepted: {
                    if (text === "") return;
                    const address = menu.foo.btPinFor, code = text;
                    text = "";
                    menu.foo.pairBluetooth(address, code);
                }
                Keys.onEscapePressed: { text = ""; menu.foo.btPinFor = ""; }
            }
        }

        Text {
            width: parent.width
            text: Tr.t("bar-bluetooth-pin-hints")
            color: menu.palette_.dim
            font { family: Fonts.family; pixelSize: 10 }
        }
    }

    Text {
        visible: menu.foo.btScanning && nearby.count === 0
        width: parent.width
        wrapMode: Text.WordWrap
        text: Tr.t("bar-bluetooth-scanning-hint")
        color: menu.palette_.dim
        font { family: Fonts.family; pixelSize: 12 }
    }

    Text {
        visible: menu.foo.btError !== ""
        width: parent.width
        wrapMode: Text.WordWrap
        // Ya viene traducido: lo arma foo en el idioma elegido.
        text: menu.foo.btError
        color: menu.palette_.danger
        font { family: Fonts.family; pixelSize: 12 }
    }

    // Buscar dispositivos nuevos.
    MenuRow {
        visible: menu.foo.system.bluetooth.powered
        palette_: menu.palette_
        glyph: menu.icon("refresh")
        label: menu.foo.btScanning ? Tr.t("bar-scan-busy") : Tr.t("bar-bluetooth-scan")
        busy: menu.foo.btScanning || menu.foo.btPairing !== ""
        onClicked: menu.foo.scanBluetooth()
    }
}
