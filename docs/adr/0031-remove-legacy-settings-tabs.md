# 0031 — Sacar las páginas viejas de Ajustes

- Estado: aceptada
- Fecha: 2026-12-03
- Deja sin efecto los ids `legacy*` del [ADR 0014](0014-settings-window-from-design.md).

## Contexto

Con `settings.extra_pages` prendido, la ventana de Ajustes mostraba ocho páginas fuera del diseño: Foodies, Animaciones, Sistema y cinco versiones anteriores (barra, tema, fondo, launcher y notificaciones). Estas últimas duplicaban las páginas del diseño, tenían su propia UI con otro conjunto de controles y mantenían textos, iconos e ids de CLI que ya no se usan para nada. La persona pidió sacarlas por completo.

## Decisión

- `extraPages` queda en `["foodies", "animations", "system"]`. Se eliminan los casos de `title()` y `subtitle()`, los ids `legacybar`, `legacytheme`, `legacywallpaper`, `legacylauncher` y `legacynotifications` de `foo settings`, sus cinco QML de `shell/settings/tabs/`, sus cinco iconos en `SettingsIcons.js` y sus textos en `i18n/{es,en}/settings.ftl` (más el subtítulo genérico, que ya no se usa). `shell/i18n/catalogs.js` se regenera sin esas claves.
- El Loader de las páginas extra se llama `extraPage` / `extraFiles` en vez de `legacyPage` / `legacyFiles`: ya no son «páginas de antes», son las que no están en el diseño. Se conserva el `import "tabs"` que hace que Quickshell arme el `qmldir` de las carpetas cargadas por ruta ([lección de foo-develop](../../agents/skills/foo-develop/references/lessons.md)).
- El default de `settings.extra_pages` sigue siendo `false`: esto no cambia qué se ve al instalar.

## Consecuencias

- Quedan las 14 páginas del diseño y, con `settings.extra_pages`, tres. `foo settings legacybar` y los otros cuatro ids dan error de uso.
- Menos QML y menos catálogos que mantener; los ajustes avanzados que esas páginas ofrecían ya no están disponibles desde la UI.
- Los QML borrados no se pueden recuperar salvo desde el historial de git.

## Cómo se probó

- `tools/settings-sheet.sh <carpeta> es foodies animations system bar`: las cuatro hojas se dibujan sin errores; la de Foodies se revisó visualmente.
- Quickshell con una configuración mínima que carga por ruta `FoodiesTab`, `AnimationsTab` y `SystemTab`: no hay `X is not a type` en el log.
- Paridad de catálogos: `es` y `en` tienen 2277 claves iguales y coinciden con `shell/i18n/catalogs.js` (los 2277 del pseudo-idioma `en-XA` también).
- `grep -r legacy` sobre el repo: no quedan ids ni textos de las páginas sacadas (lo que queda con `legacy` es de Firefox y del adaptador de Hyprland).

No se probó: `cargo fmt`, `cargo clippy` ni `cargo test --workspace` (esta máquina no tiene `cargo`); el cambio en Rust es solo la tabla de ids y su comentario. Tampoco se probó la ventana real con `settings.extra_pages` prendido en el escritorio, ni la navegación entre las tres páginas restantes con el mouse.
