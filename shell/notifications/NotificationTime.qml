// «ahora», «hace 3 min», «hace 1 h», «ayer»: hace cuánto llegó una notificación (12 px, como el
// nombre de la aplicación). `now` lo actualiza quien la usa.
import QtQuick
import "../"

Text {
    id: time

    required property double timeMs
    property double now: Date.now()

    function ago() {
        const seconds = Math.max(0, Math.floor((now - timeMs) / 1000));
        if (seconds < 60) return Tr.t("notifications-time-now");
        const minutes = Math.floor(seconds / 60);
        if (minutes < 60) return Tr.t("notifications-time-minutes", { minutes: minutes });
        const hours = Math.floor(minutes / 60);
        if (hours < 24) return Tr.t("notifications-time-hours", { hours: hours });
        return Tr.t("notifications-time-days", { days: Math.floor(hours / 24) });
    }

    text: ago()
    font { family: Fonts.family; pixelSize: 12 }
}
