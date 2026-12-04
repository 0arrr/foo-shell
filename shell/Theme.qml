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
    // El cambio de tema o de fondo se funde (`animations.theme`): cada color pasa del que se veía
    // (`from`) al nuevo (`to`) mientras `t` va de 0 a 1. El primer tema que llega (al arrancar) no se
    // funde: cambia de golpe desde el de reserva.
    property var from: fallback
    property var to: fallback
    property real t: 1
    property bool arrived: false
    // `false` mientras food no mandó el tema (rige uno de reserva): hasta ahí, y el primero que llega,
    // cambian de golpe. Sin quien lo diga (las hojas de prueba), el primer `palette` ya es el real.
    property bool ready: true
    onReadyChanged: if (ready && palette !== null) arrived = true
    property string lastKey: ""
    function resolved(p) {
        const c = p && p.colors ? p.colors : null;
        const out = {};
        for (const k in fallback) out[k] = c && c[k] ? c[k] : fallback[k];
        return out;
    }
    function mix(a, b, f) {
        if (f >= 1 || a === b) return b;
        if (f <= 0) return a;
        const c = Qt.darker(b, 1.0);
        return Qt.tint(a, Qt.rgba(c.r, c.g, c.b, f));
    }
    onPaletteChanged: {
        const next = resolved(palette);
        const key = JSON.stringify(next);
        if (key === lastKey) return;
        lastKey = key;
        if (!arrived || Motion.themeMs <= 0) {
            fade.stop();
            from = next; to = next; t = 1;
            arrived = ready && palette !== null;
            return;
        }
        // Desde lo que se ve ahora (puede estar a mitad de otro fundido).
        const now = {};
        for (const k in next) now[k] = String(mix(from[k], to[k], t));
        fade.stop();
        from = now; to = next; t = 0;
        fade.duration = Motion.themeMs;
        fade.start();
    }
    property NumberAnimation fade: NumberAnimation {
        target: root; property: "t"; from: 0; to: 1; easing.type: Easing.InOutQuad
    }
    // El color del tema en este momento (a mitad del fundido, si hay uno), antes del vidrio.
    function raw(key) { return mix(from[key], to[key], t); }

    // En el estilo vidrio (`theme.style`, Style.qml) las superficies son translúcidas: lo de atrás se ve
    // desenfocado. Los colores de texto, el acento y los containers de color quedan opacos.
    readonly property var translucent: ["base", "surface", "surface_container_lowest", "surface_container_low",
        "surface_container", "surface_container_highest"]   // i18n: no (claves)
    function pick(key) {
        const c = raw(key);
        return translucent.indexOf(key) >= 0 && Style.glass ? glassy(c) : c;
    }

    // ---- la opacidad del vidrio, para que el texto se siga leyendo ----
    // La luminancia relativa de WCAG y el contraste entre dos colores.
    function lum(k) {
        const f = v => v <= 0.03928 ? v / 12.92 : Math.pow((v + 0.055) / 1.055, 2.4);
        return 0.2126 * f(k.r) + 0.7152 * f(k.g) + 0.0722 * f(k.b);
    }
    function contrast(a, b) {
        const la = lum(a), lb = lum(b);
        return (Math.max(la, lb) + 0.05) / (Math.min(la, lb) + 0.05);
    }
    // El color de una superficie del tema translúcida sobre lo peor que puede tener atrás: blanco puro si
    // la superficie es oscura, negro puro si es clara. Se busca la opacidad más baja (desde 0,6) con la
    // que el texto secundario (`dim`) y el acento siguen con contraste ≥ 4,5:1 sobre esa mezcla.
    function glassy(color) {
        const k = Qt.darker(color, 1.0), dim = Qt.darker(raw("dim"), 1.0), accent = Qt.darker(raw("accent"), 1.0);
        const worst = lum(k) < 0.18 ? 1 : 0;
        const over = a => Qt.rgba(k.r * a + worst * (1 - a), k.g * a + worst * (1 - a), k.b * a + worst * (1 - a), 1);
        const ok = a => contrast(dim, over(a)) >= 4.6 && contrast(accent, over(a)) >= 4.6;
        let alpha = 1;
        for (let a = 0.6; a < 1; a += 0.02) {
            if (ok(a)) { alpha = a; break; }
        }
        return Qt.rgba(k.r, k.g, k.b, alpha);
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
