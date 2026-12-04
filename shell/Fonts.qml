// La tipografía de la UI: una sola familia para todos los textos (los íconos son dibujos de trazo,
// ver Icon.qml). Lo pedido sale de `theme.font` de la configuración (shell.qml lo copia a `requested`)
// y por defecto es Roboto Flex, la del diseño (docs/adr/0007-material-3-base.md). Roboto Flex viene
// del AUR (`ttf-roboto-flex`, ADR 0021): si no está instalada se usa Roboto (`ttf-roboto`, que instala
// foo) y, si tampoco, la sans-serif del sistema (Qt 6.12 no admite una lista de respaldo en `font`,
// así que se elige acá). Cambiarla se ve al instante.
pragma Singleton
import QtQuick

QtObject {
    property string requested: "Roboto Flex"
    // Las familias instaladas (se lee una vez).
    readonly property var installed: Qt.fontFamilies()
    // En pixel art (`theme.style`) manda la letra de píxeles, si está instalada.
    readonly property string family: {
        const wanted = Style.pixel ? [Style.pixelFamily, requested] : [requested];
        for (const name of wanted.concat(["Roboto Flex", "Roboto"])) {
            if (installed.indexOf(name) !== -1) return name;
        }
        return "sans-serif";
    }

    // Roboto Flex es una letra variable: Qt 6.12 no elige su peso por número (dibuja la Regular y, de
    // 600 para arriba, la engrosa a la fuerza), pero sí por el nombre del estilo. Con ella el peso va por
    // `styleName` y el número queda en Normal; con otra letra, al revés. Todo texto que pide un peso usa
    // las dos: `font.weight: Fonts.weight(Font.Medium); font.styleName: Fonts.style(Font.Medium)`.
    readonly property bool variable: family === "Roboto Flex"
    function weight(w) { return variable ? Font.Normal : w; }
    function style(w) {
        if (!variable) return "";
        if (w <= 150) return "Thin";
        if (w <= 250) return "ExtraLight";
        if (w <= 350) return "Light";
        if (w <= 450) return "Regular";
        if (w <= 550) return "Medium";
        if (w <= 650) return "SemiBold";
        if (w <= 750) return "Bold";
        if (w <= 850) return "ExtraBold";
        return "Black";
    }
}
