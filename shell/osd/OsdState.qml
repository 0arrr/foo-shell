// Qué muestra el OSD y cuándo: detecta que cambió el volumen, el silencio o el brillo.
//
// Mira lo que `food` informa del sistema (`foo.system`, que `food` actualiza dos veces por segundo) y,
// cuando algo cambia, enciende el cartel por `osd.timeout` milisegundos. No importa quién hizo el
// cambio (una tecla del compositor con `foo volume up`, otra aplicación, un clic en la barra).
//
// No muestra nada en la primera lectura ni cuando un dispositivo aparece o desaparece: eso no es
// una persona tocando el volumen. Solo dibuja: ver Osd.qml. Decisiones: docs/adr/0020-osd.md.
import QtQuick

Item {
    id: root

    required property var foo

    readonly property var settings: foo.config.osd || { enabled: true, position: "bottom", timeout: 1500 }

    // Qué muestra el cartel: "volume" o "brightness".
    property string kind: "volume"
    // De 0 a 100 (el volumen puede pasar de 100: el cartel lo marca).
    property int value: 0
    property bool muted: false
    // El cartel está encendido (un momento después del último cambio).
    property bool shown: false

    // Lo último que se vio, para saber qué cambió. `null` hasta la primera lectura.
    property var last: null

    function reading(system) {
        const audio = system.audio || {}, light = system.brightness || {};
        return {
            volume: audio.available ? audio.volume : -1,
            muted: audio.available ? audio.muted === true : false,
            brightness: light.available ? light.percent : -1
        };
    }

    function show(kind, value, muted) {
        root.kind = kind;
        root.value = value;
        root.muted = muted;
        shown = true;
        hide.restart();
    }

    function observe(system) {
        const now = reading(system), before = last;
        last = now;
        // Con el panel de ajustes rápidos abierto el cartel sobra: se está moviendo la barra a mano.
        if (before === null || !settings.enabled || foo.quickSettingsOpen) return;
        // Un dispositivo que aparece o desaparece no es un cambio hecho por una persona.
        const audioChanged = before.volume >= 0 && now.volume >= 0
            && (now.volume !== before.volume || now.muted !== before.muted);
        const brightnessChanged = before.brightness >= 0 && now.brightness >= 0
            && now.brightness !== before.brightness;
        if (audioChanged) show("volume", now.volume, now.muted);
        else if (brightnessChanged) show("brightness", now.brightness, false);
    }

    Connections {
        target: root.foo
        function onSystemChanged() { root.observe(root.foo.system); }
    }

    // Sin food no hay lecturas: al volver, la primera no cuenta como un cambio.
    Connections {
        target: root.foo
        function onConnectedChanged() { if (!root.foo.connected) root.last = null; }
    }

    Timer {
        id: hide
        interval: root.settings.timeout
        onTriggered: root.shown = false
    }

    // Apagar el OSD esconde lo que estuviera a la vista.
    onSettingsChanged: if (!settings.enabled) shown = false
}
