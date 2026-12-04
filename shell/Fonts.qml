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
    // La de todos los textos (en pixel art también; la de píxeles va solo en los grandes: `face`).
    readonly property string family: {
        for (const name of [requested, "Roboto Flex", "Roboto"]) {
            if (installed.indexOf(name) !== -1) return name;
        }
        return "sans-serif";
    }

    // ---- pixel art (`theme.style` = pixel; ADR 0045) ----
    // Pixelify Sans va solo en los títulos y los números grandes (desde `titleSize` px): en chico sus
    // dígitos se confunden (el 2 y el 5 parecen 8, la C parece O). El resto sigue con `family`.
    // Un texto que puede ser grande pide la letra por tamaño: `family: Fonts.face(px)`, y pasa el mismo
    // tamaño a `weight`, `style`, `strong`, `strongStyle` y `features`.
    readonly property int titleSize: 20
    readonly property bool pixelReady: Style.pixel && installed.indexOf(Style.pixelFamily) !== -1
    function pixelAt(px) { return pixelReady && px >= titleSize; }
    function face(px) { return pixelAt(px) ? Style.pixelFamily : family; }
    // Sin ligaduras en la de pixel art: su «fi» es un solo dibujo que parece una «Ä».
    function features(px) { return pixelAt(px) ? ({ "liga": 0, "clig": 0 }) : ({}); }   // i18n: no (etiquetas OpenType)

    // Roboto Flex es una letra variable: Qt 6.12 no elige su peso por número (dibuja la Regular y, de
    // 600 para arriba, la engrosa a la fuerza), pero sí por el nombre del estilo. Con ella el peso va por
    // `styleName` y el número queda en Normal; con otra letra, al revés. Todo texto que pide un peso usa
    // las dos: `font.weight: Fonts.weight(Font.Medium); font.styleName: Fonts.style(Font.Medium)`.
    // Pixelify Sans también es variable, y el negrito inventado le tapa los huecos: con ella el peso sale
    // de sus estilos con nombre y no pasa de Medium.
    readonly property bool variable: family === "Roboto Flex"
    function weight(w, px) { return variable || pixelAt(px) ? Font.Normal : w; }
    function style(w, px) {
        if (pixelAt(px)) return w <= 450 ? "Regular" : "Medium";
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
    // Para un texto grande con `bold`: `bold: Fonts.strong(px); styleName: Fonts.strongStyle(px)`.
    function strong(px) { return !pixelAt(px); }
    function strongStyle(px) { return pixelAt(px) ? "Medium" : ""; }
}
