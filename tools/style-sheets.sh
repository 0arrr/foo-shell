#!/usr/bin/env bash
# Capturas de todos los módulos en cada estilo visual (`theme.style`: material, glass y pixel) con las
# hojas de prueba offscreen (qml6, sin niri, food ni la sesión). En vidrio y pixel art las hojas dibujan
# un fondo de mentira detrás (shell/SheetStyle.qml); el desenfoque de verdad lo hace niri y acá no se ve.
#
#   tools/style-sheets.sh <carpeta> [idioma] [estilos…]
#
# Deja <carpeta>/<estilo>/<módulo>/*.png. ADR 0044.
set -euo pipefail

root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
out="${1:?uso: tools/style-sheets.sh <carpeta> [idioma] [estilos…]}"
lang="${2:-es}"
shift $(( $# >= 2 ? 2 : 1 ))
styles=("$@")
[ ${#styles[@]} -eq 0 ] && styles=(material glass pixel)

# Pixelify Sans, la letra del pixel art, viene con el paquete (packaging/fonts/). Para que las hojas la
# usen aunque foo no esté instalado, se corre todo con tools/with-fonts.sh sobre esa carpeta. Si ya hay
# un FONTCONFIG_FILE (por ejemplo, otro with-fonts.sh con Roboto Flex), se respeta tal cual.
if [ -z "${FONTCONFIG_FILE:-}" ]; then
    exec "$root/tools/with-fonts.sh" "$root/packaging/fonts" "$0" "$out" "$lang" "${styles[@]}"
fi

for style in "${styles[@]}"; do
    for sheet in power launcher topbar notify dock-lock settings; do
        echo "== $style $sheet"
        FOO_STYLE="$style" "$root/tools/$sheet-sheet.sh" "$out/$style/$sheet" "$lang" 2>&1 \
            | grep -E 'rror|arning' | grep -v 'DONE' || true
    done
done
