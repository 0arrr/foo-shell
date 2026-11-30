// Colores de foo. Los comparten la barra, el lanzador y los menús. Vienen de `food` (el tema elegido
// con `foo theme`, ya resuelto); hasta que contesta rigen los del tema de foo. docs/themes.md.
import QtQuick

QtObject {
    id: root

    // `{ colors: { base, surface, accent, text, dim, danger } }`, como lo da `food`.
    property var palette: null

    readonly property var fallback: ({
        base: "#090f10", surface: "#1b2122", accent: "#8de4f5",
        text: "#dde3e4", dim: "#7d8b8e", danger: "#f38ba8"   // i18n: no (colores, no textos)
    })
    function pick(key) {
        const c = palette && palette.colors ? palette.colors : null;
        return c && c[key] ? c[key] : fallback[key];
    }

    readonly property color base: pick("base")
    readonly property color surface: pick("surface")
    readonly property color accent: pick("accent")
    readonly property color text: pick("text")
    readonly property color dim: pick("dim")
    readonly property color danger: pick("danger")

    // Los mismos colores en un solo objeto, para pasárselos a los componentes.
    readonly property var colors: ({
        base: base, surface: surface, accent: accent, text: text, dim: dim, danger: danger
    })
}
