#!/usr/bin/env bash
# Corre un comando con una carpeta de letras extra (por ejemplo Roboto Flex bajada aparte), sin
# instalarlas en el sistema: arma un fontconfig propio que suma esa carpeta a la configuración del
# sistema. Sirve para las hojas (`tools/*-sheet.sh`) y para el render de los artboards con zen-browser.
#
#   tools/with-fonts.sh <carpeta de letras> <comando> [argumentos…]
#   tools/with-fonts.sh ~/letras/roboto-flex tools/topbar-sheet.sh /tmp/barra
set -euo pipefail

dir="$(cd "${1:?uso: tools/with-fonts.sh <carpeta de letras> <comando> [argumentos…]}" && pwd)"
shift
[ $# -gt 0 ] || { echo "uso: tools/with-fonts.sh <carpeta de letras> <comando> [argumentos…]" >&2; exit 2; }

work="$(mktemp -d)"
trap 'rm -rf "$work"' EXIT
cat >"$work/fonts.conf" <<EOF
<?xml version="1.0"?>
<!DOCTYPE fontconfig SYSTEM "urn:fontconfig:fonts.dtd">
<fontconfig>
  <include ignore_missing="yes">/etc/fonts/fonts.conf</include>
  <dir>$dir</dir>
  <cachedir>$work/cache</cachedir>
</fontconfig>
EOF
FONTCONFIG_FILE="$work/fonts.conf" "$@"
