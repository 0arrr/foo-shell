// El estilo visual de toda la UI (`theme.style`): `material` (el del diseño), `glass` (vidrio) o
// `pixel` (pixel art). Cambia las formas, los bordes, la transparencia, la letra y el movimiento de
// todos los módulos a la vez; los colores siguen saliendo del tema (Theme.qml). shell.qml copia
// `theme.style` a `kind`. Decisión: docs/adr/0044-glass-and-pixel-styles.md.
//
// Cómo lo usa un módulo:
// - las esquinas, siempre con `Style.r(px)` (en pixel art quedan rectas; en vidrio, más redondas);
// - el panel de afuera de una ventana lleva `StyleEdge {}` (el borde con brillo del vidrio o el borde
//   duro del pixel art) y `StyleShadow {}` (la sombra dura del pixel art), y su ventana pide el
//   desenfoque de lo de atrás con `BackgroundEffect.blurRegion` (solo en vidrio);
// - el anillo de foco, con `Style.focusWidth` y `Style.focusColor(colores)`.
pragma Singleton
import QtQuick

QtObject {
    id: root

    // `theme.style` de la configuración.
    property string kind: "material"
    readonly property bool glass: kind === "glass"
    readonly property bool pixel: kind === "pixel"
    readonly property bool material: !glass && !pixel

    // ---- formas ----
    // La grilla del pixel art: todo cae en múltiplos de 4 px.
    readonly property int grid: 4
    // Las esquinas: rectas en pixel art; en vidrio, un poco más redondas (el artboard «Liquid Glass»
    // usa 36 donde Material usa 28).
    function r(px) {
        if (pixel) return 0;
        if (glass) return Math.round(px * 1.25);
        return px;
    }

    // ---- transparencia (vidrio) ----
    // Las superficies del tema (surface y sus containers) son translúcidas: lo calcula Theme.qml
    // (`glassy`), color por color, con la opacidad más baja que deja el texto legible aunque lo de atrás
    // sea blanco puro. Lo de atrás llega desenfocado por niri.

    // ---- bordes ----
    // Vidrio: 1 px claro y un reflejo arriba. Pixel art: 2 px duros del color `outline`.
    readonly property int edgeWidth: pixel ? 2 : (glass ? 1 : 0)
    // El brillo del borde del vidrio (blanco translúcido) y del reflejo de arriba.
    readonly property color glassEdge: Qt.rgba(1, 1, 1, 0.32)
    readonly property color glassSheen: Qt.rgba(1, 1, 1, 0.10)
    // La sombra dura del pixel art: cuánto se corre (px), sin desenfoque.
    readonly property int hardShadow: pixel ? 4 : 0

    // ---- foco ----
    // Material: 2 px del color secundario (el del diseño). Vidrio: 3 px, del color del texto (se ve sobre
    // cualquier cosa que tenga atrás). Pixel art: 2 px del primario, sin redondeo.
    readonly property int focusWidth: glass ? 3 : 2
    function focusColor(c) {
        if (!c) return "#e6e0e9";   // i18n: no (color)
        if (glass) return c.onSurface || c.text || "#ffffff";   // i18n: no (color)
        if (pixel) return c.primary || c.accent || "#9cd67d";   // i18n: no (color)
        return c.secondary || "#ccc2dc";   // i18n: no (color)
    }

    // ---- letra ----
    // La del pixel art (Pixelify Sans, OFL; la instala el paquete), solo en los textos grandes
    // (`Fonts.face(px)`). Si falta, Fonts.qml sigue con la de siempre.
    readonly property string pixelFamily: "Pixelify Sans"

    // ---- íconos ----
    // En pixel art, puntas y uniones rectas y sin suavizado.
    readonly property bool crispIcons: pixel
}
