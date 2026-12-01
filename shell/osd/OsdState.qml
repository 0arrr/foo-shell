// Qué muestra el OSD y cuándo: el volumen, el micrófono, el brillo, la distribución del teclado y
// Bloq Mayús (los cinco carteles del artboard «NotifyOSD» más el micrófono; ADR 0017).
//
// Mira lo que `food` informa (`foo.system`: volumen y brillo cada medio segundo, micrófono cada 3,
// Bloq Mayús de las luces del teclado en cada lectura; `foo.snapshot.keyboard`: la distribución) y,
// cuando algo cambia, enciende el cartel por `osd.timeout` milisegundos. No importa quién hizo el
// cambio (una tecla del compositor con `foo volume up`, otra aplicación, un clic en la barra).
// `foo osd show …` lo muestra a pedido sin cambiar nada (`show()`, desde NotifyClient).
//
// No muestra nada en la primera lectura ni cuando un dispositivo aparece o desaparece: eso no es una
// persona tocando el volumen. Solo QtQuick; lo dibuja OsdContent.qml.
import QtQuick

Item {
    id: root

    required property var foo

    readonly property var settings: foo.config.osd || { enabled: true, position: "bottom", timeout: 1500 }

    // Qué cartel: "volume", "brightness", "mic", "layout" o "caps".
    property string kind: "volume"
    // De 0 a 100 (el volumen puede pasar de 100: la barra queda llena y el número lo dice).
    property int value: 0
    property bool muted: false
    // Bloq Mayús activado.
    property bool on: false
    // «Spanish (ES)»: la distribución del teclado activa.
    property string layout: ""
    // El cartel está encendido (un momento después del último cambio).
    property bool shown: false

    // Lo último que se vio, para saber qué cambió. `null` hasta la primera lectura.
    property var last: null
    property var lastKeyboard: null

    function reading(system) {
        const audio = system.audio || {}, light = system.brightness || {};
        const mic = audio.mic || {}, caps = system.caps_lock || {};
        return {
            volume: audio.available ? audio.volume : -1,
            muted: audio.available ? audio.muted === true : false,
            mic: mic.available ? mic.volume : -1,
            micMuted: mic.available ? mic.muted === true : false,
            brightness: light.available ? light.percent : -1,
            caps: caps.available ? caps.on === true : null
        };
    }

    function layoutName() {
        const k = foo.snapshot.keyboard || {};
        if (!k.name) return k.short || "";
        // niri ya trae «English (US)»: el código va solo si el nombre no lo tiene.
        return k.short && k.name.indexOf("(" + k.short + ")") === -1 ? k.name + " (" + k.short + ")" : k.name;
    }

    function show(kind, value, muted, on) {
        if (!settings.enabled) return;
        root.kind = kind;
        root.value = value;
        root.muted = muted;
        root.on = on;
        if (kind === "layout") root.layout = layoutName();
        shown = true;
        hide.restart();
    }

    // `foo osd show <kind> [value] [on|off]`: `value` -1 y `on` "" si no vinieron (se usa lo actual).
    function request(kind, value, on) {
        const now = reading(foo.system || {});
        if (kind === "volume") show(kind, value >= 0 ? value : Math.max(0, now.volume), value >= 0 ? false : now.muted, false);
        else if (kind === "mic") show(kind, value >= 0 ? value : Math.max(0, now.mic), value >= 0 ? false : now.micMuted, false);
        else if (kind === "brightness") show(kind, value >= 0 ? value : Math.max(0, now.brightness), false, false);
        else if (kind === "caps") show(kind, 0, false, on === "" ? now.caps === true : on === "on");
        else if (kind === "layout") show(kind, 0, false, false);
    }

    function observe(system) {
        const now = reading(system), before = last;
        last = now;
        // Con el panel de ajustes rápidos abierto el cartel sobra: se está moviendo la barra a mano.
        if (before === null || !settings.enabled || foo.quickSettingsOpen) return;
        // Un dispositivo que aparece o desaparece no es un cambio hecho por una persona.
        const changed = (a, b, ma, mb) => a >= 0 && b >= 0 && (a !== b || ma !== mb);
        if (changed(before.volume, now.volume, before.muted, now.muted)) show("volume", now.volume, now.muted, false);
        else if (changed(before.brightness, now.brightness, false, false)) show("brightness", now.brightness, false, false);
        else if (changed(before.mic, now.mic, before.micMuted, now.micMuted)) show("mic", now.mic, now.micMuted, false);
        else if (before.caps !== null && now.caps !== null && before.caps !== now.caps) show("caps", 0, false, now.caps);
    }

    function observeKeyboard() {
        const k = foo.snapshot.keyboard || {};
        const key = (k.layouts || []).length > 1 ? (k.current + "|" + k.name) : null;
        const before = lastKeyboard;
        lastKeyboard = key;
        // Solo un cambio entre distribuciones (no la primera lectura ni un teclado con una sola).
        if (before !== null && key !== null && before !== key) show("layout", 0, false, false);
    }

    Connections {
        target: root.foo
        function onSystemChanged() { root.observe(root.foo.system); }
        function onSnapshotChanged() { root.observeKeyboard(); }
        // Sin food no hay lecturas: al volver, la primera no cuenta como un cambio.
        function onConnectedChanged() {
            if (!root.foo.connected) { root.last = null; root.lastKeyboard = null; }
        }
    }

    Timer {
        id: hide
        interval: root.settings.timeout || 1500
        onTriggered: root.shown = false
    }

    // Apagar el OSD esconde lo que estuviera a la vista.
    onSettingsChanged: if (!settings.enabled) shown = false
}
