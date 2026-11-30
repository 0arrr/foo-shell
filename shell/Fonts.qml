// La tipografía de la UI: una sola familia para todos los textos (los íconos usan su propia fuente de
// símbolos). Lo pedido sale de `theme.font` de la configuración (shell.qml lo copia a `requested`) y
// por defecto es Adwaita Mono, la de Taurus. Si la familia pedida no está instalada se usa Adwaita
// Mono y, si tampoco, la monoespaciada del sistema (Qt 6.12 no admite una lista de respaldo en
// `font`, así que se elige acá). Cambiarla se ve al instante.
pragma Singleton
import QtQuick

QtObject {
    property string requested: "Adwaita Mono"
    // Las familias instaladas (se lee una vez).
    readonly property var installed: Qt.fontFamilies()
    readonly property string family: {
        for (const name of [requested, "Adwaita Mono"]) {
            if (installed.indexOf(name) !== -1) return name;
        }
        return "monospace";
    }
}
