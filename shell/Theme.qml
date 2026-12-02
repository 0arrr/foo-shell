// Colores de foo. Los comparten la barra, el lanzador y los menús. Vienen de `food` (el tema elegido
// con `foo theme`, ya resuelto); hasta que contesta rigen los del tema de foo (Material 3 violeta, el del diseño).
// docs/themes.md y docs/adr/0007-material-3-base.md.
//
// Son roles de Material 3. Los seis de siempre conservan su nombre (`base` es surface, `surface` es
// surfaceContainerHigh, `accent` es primary, `text` es onSurface, `dim` es onSurfaceVariant y `danger`
// es error) y al lado están los demás roles con su nombre de M3 en camelCase.
import QtQuick

QtObject {
    id: root

    // `{ colors: { base, surface, …, surface_container, primary_container, … } }`, como lo da `food`.
    property var palette: null

    // i18n: no (colores, no textos). El tema por defecto, `foo-green` (themes/foo-green.json; ADR 0024).
    readonly property var fallback: ({
        base: "#141218", surface: "#2b2930", accent: "#9cd67d",
        text: "#e6e0e9", dim: "#cac4d0", danger: "#f2b8b5",   // i18n: no (colores)
        surface_container_lowest: "#0f0d13", surface_container_low: "#1d1b20",
        surface_container: "#211f26", surface_container_highest: "#36343b",
        outline: "#938f99", outline_variant: "#49454f",
        on_primary: "#0d3900", primary_container: "#235107", on_primary_container: "#b7f397",
        secondary_container: "#3b4b33", on_secondary_container: "#d7e8cc",
        on_error: "#601410", error_container: "#8c1d18", on_error_container: "#f9dedc",
        tertiary_container: "#633b48", on_tertiary_container: "#ffd8e4",
        secondary: "#bdcbb0", inverse_surface: "#e6e0e9", inverse_on_surface: "#322f35",
        inverse_primary: "#386a20",
        cyan_container: "#0f4c5c", on_cyan_container: "#b8eaff",
        olive_container: "#4c4c1f", on_olive_container: "#e6e6a8", success: "#b7f397"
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

    readonly property color surfaceContainerLowest: pick("surface_container_lowest")
    readonly property color surfaceContainerLow: pick("surface_container_low")
    readonly property color surfaceContainer: pick("surface_container")
    readonly property color surfaceContainerHighest: pick("surface_container_highest")
    readonly property color outline: pick("outline")
    readonly property color outlineVariant: pick("outline_variant")
    readonly property color primaryContainer: pick("primary_container")
    readonly property color secondaryContainer: pick("secondary_container")
    readonly property color errorContainer: pick("error_container")
    readonly property color tertiaryContainer: pick("tertiary_container")

    // Los mismos colores en un solo objeto, para pasárselos a los componentes (`palette_`). Están
    // también con los nombres de M3 de los seis, para que un componente nuevo use solo esos.
    readonly property var colors: ({
        base: base, surface: surface, accent: accent, text: text, dim: dim, danger: danger,
        surfaceDim: base, surfaceContainerHigh: surface, primary: accent,
        onSurface: text, onSurfaceVariant: dim, error: danger,
        surfaceContainerLowest: surfaceContainerLowest, surfaceContainerLow: surfaceContainerLow,
        surfaceContainer: surfaceContainer, surfaceContainerHighest: surfaceContainerHighest,
        outline: outline, outlineVariant: outlineVariant,
        onPrimary: pick("on_primary"), primaryContainer: primaryContainer,
        onPrimaryContainer: pick("on_primary_container"),
        secondaryContainer: secondaryContainer, onSecondaryContainer: pick("on_secondary_container"),
        onError: pick("on_error"), errorContainer: errorContainer, onErrorContainer: pick("on_error_container"),
        tertiaryContainer: tertiaryContainer, onTertiaryContainer: pick("on_tertiary_container"),
        secondary: pick("secondary"), inverseSurface: pick("inverse_surface"),
        inverseOnSurface: pick("inverse_on_surface"), inversePrimary: pick("inverse_primary"),
        cyanContainer: pick("cyan_container"), onCyanContainer: pick("on_cyan_container"),
        oliveContainer: pick("olive_container"), onOliveContainer: pick("on_olive_container"),
        success: pick("success")
    })
}
