// El centro de notificaciones en la barra de antes (estilos `fill` y `notch`, o en otro borde): el
// mismo contenido que despliega el notch de la barra del diseño (NotificationCenterContent, artboard
// «NotifyOSD», ADR 0017) dentro de un menú flotante. Todo pasa por `foo notify` y `food`.
import QtQuick
import "../../notifications"
import "../../"

MenuPopup {
    id: menu

    required property var notify
    cardWidth: 400 + 2 * pad

    // La barra de antes pasa solo los seis colores de siempre (base, surface, accent, text, dim,
    // danger): los demás roles de M3 salen del tema por defecto y esos seis se respetan.
    Theme { id: defaults }
    readonly property var colors: Object.assign({}, defaults.colors, {
        surfaceDim: palette_.base, surfaceContainerHigh: palette_.surface, primary: palette_.accent,
        onSurface: palette_.text, onSurfaceVariant: palette_.dim, error: palette_.danger
    })

    // «hace 5 min»: se recalcula cada medio minuto mientras el menú está abierto.
    property double now: Date.now()
    onOpenChanged: if (open) now = Date.now()
    Timer {
        interval: 30000
        running: menu.open
        repeat: true
        onTriggered: menu.now = Date.now()
    }

    NotificationCenterContent {
        notify: menu.notify
        palette_: menu.colors
        now: menu.now
        bottomPadding: 0
    }
}
