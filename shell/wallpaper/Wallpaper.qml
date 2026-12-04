// El fondo de pantalla: una ventana en la capa de fondo de cada monitor, debajo de todo. Solo
// dibuja lo que dice la configuración (`wallpaper.*`, docs/wallpaper.md); elegirlo es de `foo wallpaper`
// y los colores que salen de él los resuelve `food`. Cada monitor usa su fondo propio
// (`wallpaper.monitors`) o, si no tiene, el de todos. Puede ser una imagen (al cambiar se funden una
// en la otra), un GIF (animado) o un video (se repite, sin sonido; necesita qt6-multimedia).
import QtQuick
import QtQuick.Effects
import Quickshell
import Quickshell.Wayland
import "../"

PanelWindow {
    id: root

    required property var foo
    required property color backdrop
    // El color de las luces del fondo sin imagen (el acento del tema).
    required property color accent

    readonly property var settings: foo.config.wallpaper || ({ enabled: true, image: "", fit: "fill" })
    // El fondo de este monitor: el propio, o el de todos.
    readonly property string path: (settings.monitors && settings.monitors[screen.name]) || settings.image
    readonly property bool active: settings.enabled === true && path !== ""
    // Con el fondo de foo encendido pero sin imagen: las luces que flotan sobre el color base, el mismo
    // fondo que el inicio de sesión (sddm/foo/Main.qml).
    readonly property bool lights: settings.enabled === true && path === ""
    // De qué tipo es (por la extensión): imagen quieta, GIF o video.
    readonly property string kind: {
        const ext = path.slice(path.lastIndexOf(".") + 1).toLowerCase();
        if (ext === "gif") return "animated";
        return ["mp4", "webm", "mkv", "mov"].indexOf(ext) !== -1 ? "video" : "image";
    }
    // Lo que va a las dos imágenes que se funden (solo las quietas); lo demás tiene su propio ítem.
    readonly property string wanted: active && kind === "image" ? "file://" + path : ""
    readonly property int fillMode: {
        switch (settings.fit) {
        case "fit": return Image.PreserveAspectFit;
        case "stretch": return Image.Stretch;
        case "center": return Image.Pad;
        default: return Image.PreserveAspectCrop;
        }
    }

    // Con la computadora a batería, un video se pausa (salvo `wallpaper.video_on_battery`).
    readonly property bool onBattery: {
        const battery = foo.system.battery || ({});
        return battery.available === true && battery.ac_online !== true;
    }
    readonly property bool videoPaused: onBattery && settings.video_on_battery !== true

    // Recarga: cuando cambia el contenido del archivo sin cambiar el nombre, se apaga un instante lo
    // que lo muestra (GIF y video) y la imagen quieta se vuelve a pedir.
    property bool reloading: false
    Connections {
        target: root.foo
        function onWallpaperReloadChanged() {
            root.reloading = true;
            reloadTimer.restart();
            stage.reload();
        }
    }
    Timer { id: reloadTimer; interval: 150; onTriggered: root.reloading = false }

    visible: active || lights
    anchors { top: true; bottom: true; left: true; right: true }
    exclusionMode: ExclusionMode.Ignore
    WlrLayershell.namespace: "foo-wallpaper"
    WlrLayershell.layer: WlrLayer.Background
    WlrLayershell.keyboardFocus: WlrKeyboardFocus.None
    color: backdrop

    // Las luces: cinco círculos del color de acento que se mueven despacio, igual que en SDDM.
    Item {
        anchors.fill: parent
        clip: true
        visible: root.lights
        Repeater {
            model: root.lights ? 5 : 0
            Rectangle {
                id: orb
                required property int index
                readonly property real size: 220 + index * 70
                width: size; height: size; radius: size / 2
                color: root.accent
                opacity: 0.07 + 0.015 * index
                property real phase: index * 1.3
                x: root.width * (0.15 + 0.17 * index) - size / 2 + Math.sin(phase) * 70
                y: root.height * (0.25 + 0.12 * ((index * 3) % 5)) - size / 2 + Math.cos(phase) * 60
                NumberAnimation on phase {
                    running: root.lights && Motion.enabled
                    loops: Animation.Infinite
                    from: orb.index * 1.3; to: orb.index * 1.3 + Math.PI * 2
                    duration: 14000 + orb.index * 3000
                }
            }
        }
    }

    // Un GIF: se anima solo.
    Loader {
        anchors.fill: parent
        active: root.active && root.kind === "animated" && !root.reloading
        sourceComponent: AnimatedImage {
            source: "file://" + root.path
            fillMode: root.fillMode
            playing: true
            asynchronous: true
            cache: false
        }
    }

    // Un video: se carga recién cuando hace falta, porque necesita QtMultimedia (si no está
    // instalado, solo falla este fondo y se ve el color de la barra).
    Loader {
        anchors.fill: parent
        active: root.active && root.kind === "video" && !root.reloading
        source: "WallpaperVideo.qml"
        onLoaded: { item.source = "file://" + root.path; item.fit = root.settings.fit || "fill"; item.paused = root.videoPaused; }
        onStatusChanged: if (status === Loader.Error) console.warn("foo: no pude mostrar el video de fondo (¿falta qt6-multimedia?)")
        Connections {
            target: root
            function onPathChanged() { if (root.kind === "video" && parent.item) parent.item.source = "file://" + root.path; }
            function onVideoPausedChanged() { if (parent.item) parent.item.paused = root.videoPaused; }
        }
    }

    Item {
        id: stage
        anchors.fill: parent
        visible: root.kind === "image"

        // Dos imágenes que se turnan: la nueva carga detrás y, cuando está lista, aparece según
        // `wallpaper.transition`: `grow` (un círculo que crece hasta taparlo todo; el compositor no le
        // dice al fondo dónde está el puntero, así que crece desde el centro), `fade` o `none`.
        property bool showingA: true
        readonly property Image incoming: showingA ? imageB : imageA
        readonly property string transition: root.settings.transition || "grow"
        readonly property int fadeMs: transition === "fade" && Motion.enabled ? 450 : 0
        property bool revealing: false
        property real radius: 0
        NumberAnimation {
            id: grow
            target: stage
            property: "radius"
            from: 0
            to: Math.hypot(stage.width, stage.height) / 2
            duration: 650
            easing.type: Easing.BezierSpline
            easing.bezierCurve: Motion.emphasized
            onFinished: stage.revealing = false
        }
        // La forma del círculo (solo se usa como máscara).
        Item {
            id: revealMask
            anchors.fill: parent
            visible: false
            layer.enabled: true
            Rectangle {
                anchors.centerIn: parent
                width: stage.radius * 2
                height: width
                radius: Style.r(width / 2)
            }
        }

        function load() {
            incoming.source = root.wanted;
            if (incoming.status === Image.Ready) show(incoming);
        }
        // Vuelve a pedir la imagen de ahora aunque el nombre sea el mismo.
        function reload() {
            if (root.wanted === "") return;
            incoming.source = "";
            load();
        }
        function show(image) {
            if (image.source.toString() !== root.wanted) return;
            const next = (image === imageA);
            if (next === showingA) return;
            if (transition === "grow" && Motion.enabled) {
                radius = 0;
                revealing = true;
                showingA = next;
                grow.restart();
            } else {
                showingA = next;
            }
        }

        Connections {
            target: root
            function onWantedChanged() { stage.load(); }
        }
        Component.onCompleted: load()

        Image {
            id: imageA
            anchors.fill: parent
            asynchronous: true
            cache: false
            fillMode: root.fillMode
            // La que se va queda debajo, entera, mientras crece el círculo de la nueva.
            opacity: stage.showingA || stage.revealing ? 1 : 0
            z: stage.showingA ? 1 : 0
            layer.enabled: stage.revealing && stage.showingA
            layer.effect: MultiEffect { maskEnabled: true; maskSource: revealMask }
            Behavior on opacity { NumberAnimation { duration: stage.fadeMs; easing.type: Easing.InOutQuad } }
            onStatusChanged: if (status === Image.Ready) stage.show(imageA)
        }
        Image {
            id: imageB
            anchors.fill: parent
            asynchronous: true
            cache: false
            fillMode: root.fillMode
            // La que se va queda debajo, entera, mientras crece el círculo de la nueva.
            opacity: !stage.showingA || stage.revealing ? 1 : 0
            z: !stage.showingA ? 1 : 0
            layer.enabled: stage.revealing && !stage.showingA
            layer.effect: MultiEffect { maskEnabled: true; maskSource: revealMask }
            Behavior on opacity { NumberAnimation { duration: stage.fadeMs; easing.type: Easing.InOutQuad } }
            onStatusChanged: if (status === Image.Ready) stage.show(imageB)
        }
    }

    // Con un menú de la barra abierto, un clic en el fondo lo cierra. niri no lo cierra solo porque
    // el fondo es del mismo programa que el menú (ADR 0044).
    MouseArea {
        anchors.fill: parent
        z: 10
        enabled: OpenMenu.current !== null
        onPressed: OpenMenu.dismissCurrent()
    }
}
