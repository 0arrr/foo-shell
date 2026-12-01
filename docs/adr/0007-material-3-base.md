# 0007 — La base visual del diseño: Material 3 verde, Roboto Flex e íconos de trazo

- Estado: aceptada; el color por defecto lo cambia la [0009](0009-identical-to-design.md) (violeta del diseño; el verde queda como `foo-green`)
- Fecha: 2026-11-30

## Contexto

La comparación de la UI con el canvas de diseño ([página](https://claude.ai/artifact/JKRq2kescx7NKSioCEBNqB), capturas en `docs/media/design/` y `docs/media/ui-current/`) mostró que, salvo los foodies, foo todavía dibuja como Fu. Cuatro cosas de base explican casi todas las diferencias:

- los colores: el tema `foo` de Fu era cian sobre casi negro, y el diseño es Material 3;
- la letra: Adwaita Mono, cuando el diseño usa Roboto Flex;
- los íconos: glifos de Symbols Nerd Font, cuando el diseño usa íconos de trazo;
- las formas: radios chicos con bordes, cuando el diseño usa radios grandes sin borde.

Esta decisión cubre las tres primeras. Las formas van pantalla por pantalla.

El diseño es Material 3 con base violeta. La persona pidió Material 3 **pero verde**.

## Decisión

- **Roles de Material 3 en el tema.** Los seis colores de siempre se quedan, con su nombre: son roles de M3 (`base` = surface, `surface` = surfaceContainerHigh, `accent` = primary, `text` = onSurface, `dim` = onSurfaceVariant, `danger` = error).
  - Al lado van 14 roles más, con los nombres de `matugen` (`surface_container`, `primary_container`, `secondary_container`, `outline_variant`, `on_primary`, `error_container`…). Son optativos en un archivo de tema.
  - Si faltan, `foo-config` los calcula mezclando los seis (`Colors::complete`). El texto sobre un color se elige por contraste.
  - Con `foo theme auto`, salen exactos de `matugen`. La clave del caché de paletas pasa a `v2`.
  - Pisar un color suelto recalcula todos los roles.
  - El JSON de `foo theme` y de `food` suma campos y no cambia ni quita ninguno, así que no rompe el contrato.
- **El tema `foo` es Material 3 verde.** Es el esquema tonal-spot de `matugen` con la semilla `#4caf50`: oscuro para `foo` y claro para `foo-light`, con todos los roles exactos.
  - Valores principales: primary `#a1d39a`, surface `#10140f`, surfaceContainer `#1d211b`, secondaryContainer `#3b4b38`.
  - Para cambiar el verde se regenera con `matugen color hex <semilla> --json hex --dry-run -t scheme-tonal-spot`.
  - El tema de SDDM usa los mismos valores por defecto.
- **En la UI:** `Theme.qml` expone cada rol con su nombre de M3 en camelCase (`primaryContainer`…), y `palette_` los lleva todos.
- **Letra:** por defecto Roboto Flex, que no está en los repositorios oficiales de Arch (solo en el AUR).
  - `Fonts.qml` prueba Roboto Flex, después Roboto y después la sans-serif del sistema.
  - El paquete depende de `ttf-roboto`, que `fooos` también instala en lugar de `adwaita-fonts`.
  - Ajustes › Tema ofrece primero las sans-serif comunes instaladas.
- **Íconos:**
  - Son dibujos de trazo (`shell/Icon.qml` sobre `QtQuick.Shapes`, con los trazados de `shell/IconPaths.js` en una grilla de 24×24), con trazo 2, puntas redondeadas y sin relleno, como en el diseño.
  - Los que están en el canvas se copiaron tal cual; los demás siguen ese estilo.
  - Reemplazan los 60 glifos de Nerd Font de la UI. Las pantallas ahora pasan nombres en inglés (`"volume-high"`) en lugar de códigos.
  - `ttf-nerd-fonts-symbols` sigue como dependencia hasta revisar que nada más lo use.
  - Hoja de pruebas: `tools/icon-sheet.sh`.

## Consecuencias

- Toda la UI cambia de color, de letra y de íconos de una vez. Las pantallas todavía no siguen la composición del diseño: eso es trabajo por pantalla (menú de energía, launcher, barra, configuración, notificaciones).
- Quien tenía `theme.font` sin tocar pasa a ver Roboto Flex (o Roboto). Quien había elegido otra la conserva.
- Un tema propio con seis colores sigue andando; los roles de M3 se le calculan.
- Hasta que se empaquete Roboto Flex, la mayoría verá Roboto, que es parecida pero no igual (Roboto Flex tiene ejes variables de ancho y grosor).

## Cómo se probó

- `cargo test --workspace` (todo en verde), `cargo clippy -D warnings` y `cargo fmt --check`. Pruebas nuevas en `foo-config`:
  - todos los temas que vienen con foo tienen los 20 colores;
  - el de foo trae los roles exactos de `matugen`;
  - los roles calculados de `nord` tienen contraste ≥ 4,5 para el texto sobre primary y sobre error;
  - un rol que no es un color es un error;
  - pisar un color recalcula los roles;
  - los roles de `matugen` se toman tal cual y van planos en el JSON.
- La prueba de textos sueltos del QML (`foo-i18n`) pasa con los archivos nuevos.
- `tools/icon-sheet.sh`: los 70 íconos dibujados a 18 y 32 px con los colores del tema (`qml6` offscreen).
- `tools/ui-screens.sh` en un niri anidado y aislado: capturas de todas las pantallas con el tema nuevo en `docs/media/ui-base/`.

**No se probó:**
- Roboto Flex de verdad: no está instalada en la máquina de desarrollo y las capturas usan la sans-serif del sistema.
- Que `ttf-roboto` alcance en una instalación limpia.
- El tema de SDDM con los colores nuevos dentro de SDDM.
- Los íconos de la barra en una pantalla con escala fraccionaria.
