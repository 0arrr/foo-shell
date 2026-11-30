#!/usr/bin/env bash
# Compila los catálogos de i18n/ al módulo JS de la UI (shell/i18n/catalogs.js).
# Correlo después de tocar cualquier .ftl; la prueba the_qml_module_is_up_to_date lo exige.
set -euo pipefail
root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$root"
cargo run --quiet -p foo-i18n -- export-qml shell/i18n/catalogs.js
