// foo: punto de entrada de la shell. Una barra por monitor; todas comparten un cliente de food.
import QtQml
import Quickshell
import Quickshell.Io
import "bar"
import "foodies"
import "launcher"
import "notifications"
import "media"
import "stats"
import "calendar"
import "osd"
import "wallpaper"
import "polkit"
import "settings"
import "power"
import "welcome"
import "dock"
import "screenshot"
import "lock"

ShellRoot {
    id: root
    FooClient { id: client }
    // El estado de los agentes de código (los foodies): una sola conexión para todo.
    AgentClient { id: agentClient }
    // El OSD (volumen y brillo): un solo estado que mira los cambios, y una ventana por monitor.
    OsdState { id: osdState; foo: client }
    // Los reproductores de música (MPRIS): una sola conexión para todo.
    MediaClient { id: mediaClient }
    // El uso de CPU y memoria (se mide en food cuando se pregunta; apagado con stats.enabled).
    StatsClient { id: statsClient; foo: client }
    // Los eventos del calendario (propios y de los .ics).
    CalendarClient { id: calendarClient }
    // Las notificaciones (el servidor vive en food): una sola conexión para todo.
    NotifyClient { id: notifyClient }
    // `foo osd show …` llega por la conexión de eventos de las notificaciones.
    Connections {
        target: notifyClient
        function onOsdRequested(kind, value, on) { osdState.request(kind, value, on); }
    }
    Theme { id: fooTheme; palette: client.theme; ready: client.themeLoaded }
    // La tipografía de toda la UI (`theme.font`): se copia al singleton `Fonts`.
    Binding {
        target: Fonts
        property: "requested"
        value: (client.config.theme && client.config.theme.font) || "Roboto Flex"
    }

    // El estilo visual de toda la UI (`theme.style`: material, glass o pixel): se copia al singleton
    // `Style` (docs/adr/0045-glass-and-pixel-styles.md).
    Binding {
        target: Style
        property: "kind"
        value: (client.config.theme && client.config.theme.style) || "material"
    }

    // El idioma de toda la UI (`language`): se copia al singleton `Tr`.
    Binding {
        target: Tr
        property: "setting"
        value: client.config.language || "auto"
    }

    // Las animaciones (`animations.enabled`): se copia al singleton `Motion`.
    Binding {
        target: Motion
        property: "config"
        value: client.config.animations || ({})
    }

    // El fondo de pantalla (si `wallpaper.enabled`): una ventana por monitor, debajo de todo.
    // El visor de fondos de pantalla (`foo wallpaper picker`): una tarjeta en el monitor enfocado.
    Variants {
        model: Quickshell.screens
        WallpaperPicker {
            required property var modelData
            screen: modelData
            foo: client
            palette_: fooTheme.colors
        }
    }

    // La ventana de energía (`foo power`, Mod+Esc o Mod+Supr): una tarjeta en el monitor enfocado.
    Variants {
        model: Quickshell.screens
        PowerMenu {
            required property var modelData
            screen: modelData
            foo: client
            palette_: fooTheme.colors
        }
    }

    // La ventana de ajustes: solo existe mientras está abierta (`foo settings`).
    LazyLoader {
        active: client.settingsOpen
        SettingsWindow {
            foo: client
            palette_: fooTheme.colors
            stats: statsClient
            media: mediaClient
        }
    }

    Variants {
        model: Quickshell.screens
        Wallpaper {
            required property var modelData
            screen: modelData
            foo: client
            backdrop: fooTheme.base
            accent: fooTheme.accent
        }
    }

    // La barra: la del diseño (TopBar, artboard «Topbar») con los estilos `modular` y `solid`, en
    // cualquier borde (docs/adr/0037-bar-toggle-and-edges.md); la de antes (Bar) con `fill` o `notch`
    // (docs/adr/0009-identical-to-design.md). `bar.enabled` apagado: ninguna de las dos.
    readonly property bool barOn: client.config.bar.enabled !== false
    readonly property bool designBar: client.config.bar.style === "modular" || client.config.bar.style === "solid"
    Variants {
        // `bar.monitors`: en cuáles va (vacío: en todos).
        model: root.barOn && root.designBar ? Quickshell.screens.filter(sc => {
            const only = client.config.bar.monitors || [];
            return only.length === 0 || only.indexOf(sc.name) >= 0;
        }) : []
        TopBar {
            required property var modelData
            screen: modelData
            foo: client
            theme: fooTheme
            media: mediaClient
            stats: statsClient
            agent: agentClient
            notify: notifyClient
        }
    }
    Variants {
        model: root.barOn && !root.designBar ? Quickshell.screens : []
        Bar {
            required property var modelData
            screen: modelData
            foo: client
            theme: fooTheme
            agent: agentClient
            notify: notifyClient
            media: mediaClient
            stats: statsClient
            calendar: calendarClient
        }
    }

    // Las tarjetas de notificación, en el monitor enfocado.
    Variants {
        model: Quickshell.screens
        NotificationPopups {
            required property var modelData
            screen: modelData
            foo: client
            notify: notifyClient
            palette_: fooTheme.colors
        }
    }

    // El cartel del volumen y el brillo, en el monitor enfocado.
    Variants {
        model: Quickshell.screens
        Osd {
            required property var modelData
            screen: modelData
            foo: client
            osd: osdState
            palette_: fooTheme.colors
        }
    }

    // Los foodies flotantes, sobre el dock (foodies.dock): una sola ventana, en el primer monitor.
    // Una ventana de capa queda con el tamaño con que apareció (en un niri anidado, al pasar
    // foodies.size de 96 a 144 los foodies quedaban cortados): cuando cambian el tamaño o la esquina,
    // Variants tira la ventana y crea otra.
    Variants {
        model: {
            const f = client.config.foodies || {};
            return [(f.size || 96) + ":" + (f.corner || "bottom-right")];
        }
        FoodiesOverlay {
            required property var modelData
            screen: Quickshell.screens[0]
            foo: client
            agent: agentClient
            palette_: fooTheme.colors
        }
    }

    // El lanzador se muestra solo en el monitor enfocado. La instalación de paquetes que se pide desde
    // él es una sola para toda la shell, y pide la contraseña de polkit adentro del lanzador.
    PackageJob {
        id: packageJob
        foo: client
        polkit: polkitAgent
    }
    Variants {
        model: Quickshell.screens
        Launcher {
            required property var modelData
            screen: modelData
            foo: client
            palette_: fooTheme.colors
            job: packageJob
        }
    }

    // ¿Es la primera vez que arranca la shell? `foo welcome check` lo dice (y deja la marca): una sola
    // vez por arranque, cuando ya hay conexión con food para que el evento llegue.
    Process {
        id: welcomeCheck
        command: ["foo", "welcome", "check"]
        stdout: StdioCollector {
            onStreamFinished: if (text.trim() === "first-run") client.openWelcome()
        }
    }
    Connections {
        target: client
        property bool asked: false
        function onConnectedChanged() {
            if (client.connected && !asked) {
                asked = true;
                welcomeCheck.running = true;
            }
        }
    }

    // La bienvenida animada: se muestra sola la primera vez que arranca la shell (`foo welcome`).
    Variants {
        model: Quickshell.screens
        Welcome {
            required property var modelData
            screen: modelData
            foo: client
            palette_: fooTheme.colors
            agent: agentClient
        }
    }

    // Agente de polkit: pide la contraseña cuando algo necesita privilegios (ver polkit/AuthDialog.qml).
    AuthDialog {
        id: polkitAgent
        foo: client
        palette_: fooTheme.colors
        handledElsewhere: packageJob.handlesAuth
    }

    // El dock (`dock.*`), abajo en cada monitor; los íconos los arma food (dock/DockClient.qml).
    DockClient { id: dockClient; foo: client }
    Variants {
        model: (client.config.dock && client.config.dock.enabled === false) ? [] : Quickshell.screens
        Dock {
            required property var modelData
            screen: modelData
            foo: client
            palette_: fooTheme.colors
            dock: dockClient
        }
    }

    // La barra de capturas (`foo screenshot`), en el monitor enfocado.
    ScreenshotTool {
        foo: client
        palette_: fooTheme.colors
    }

    // La pantalla de bloqueo (`foo lock`) y la inactividad (`idle.*`).
    Lock {
        id: screenLock
        foo: client
        palette_: fooTheme.colors
    }
    Idle {
        foo: client
        lock: screenLock
        media: mediaClient
    }
}
