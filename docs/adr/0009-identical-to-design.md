# 0009 — La UI es idéntica a los artboards: violeta del diseño y, por defecto, solo lo que el diseño tiene

- Estado: aceptada
- Fecha: 2026-11-30

## Contexto

Después de la base visual ([ADR 0007](0007-material-3-base.md)) y del menú de energía ([ADR 0008](0008-power-menu.md)), las capturas de la UI real mostraron que, salvo el menú de energía, las pantallas seguían siendo las de antes con otros colores: la barra, el launcher, los ajustes y las notificaciones no se parecen a sus artboards.

La persona fue clara: diseñó los artboards para que sean la UI, y la quiere **idéntica**. Eligió además volver al violeta del diseño (en la [0007](0007-material-3-base.md) había pedido verde).

## Decisión

- **El tema `foo` es la paleta exacta de los artboards:** el esquema base de Material 3 (primary `#d0bcff`, surface `#141218`, surfaceContainer `#211f26`, surfaceContainerHigh `#2b2930`, secondaryContainer `#4a4458`, tertiaryContainer `#633b48`, error `#f2b8b5`…). `foo-light` es su versión clara, también con los valores de los artboards. El verde de la 0007 queda como `foo-green` y `foo-green-light`.
- **Roles nuevos:** `tertiary_container` y `on_tertiary_container`, que usa la barra (la pastilla de música). Un tema que no los trae los recibe calculados. La paleta guardada de `matugen` cambia de versión (`v3`) para volver a sacarlos.
- **Cada pantalla se rehace con su artboard como especificación:** estructura, medidas, radios, tamaños de letra, roles de color, estados y textos. Si algo no se puede hacer igual en Wayland o en Quickshell, se pregunta antes de simplificarlo.
- **Lo que foo tiene y el artboard no** (la barra abajo o a los costados, los mini-foodies y la campana en la barra, los módulos reordenables…) no se borra: queda como opción de Ajustes, **apagada por defecto**. Con la configuración por defecto se ve solo el diseño.

## Consecuencias

- Quien tenía el tema `foo` ve violeta en vez de verde; `foo theme set foo-green` lo devuelve.
- Los temas propios sin los roles terciarios siguen andando.
- Las pantallas se rehacen de a una (barra, launcher, notificaciones y OSD, ajustes, dock, capturas, bloqueo, greeter). Cada una lleva su captura al lado del artboard.

## Cómo se probó

- `cargo test --workspace`: todos los temas traen los 22 colores; `foo` trae los roles exactos del diseño y `foo-green` los de `matugen` (los terciarios del verde salen de `matugen color hex "#4caf50" -t scheme-tonal-spot`).

- **La barra** (artboard «Topbar», `shell/bar/TopBar.qml` y `TopBarContent.qml`):
  - `tools/topbar-sheet.sh` (qml6 offscreen, datos de ejemplo del artboard, nada se ejecuta) saca los once estados: partida, sólida, hover, calendario, música, Wi-Fi, Bluetooth, volumen, sistema, isla e isla con calendario. Se compararon contra el artboard renderizado en el mismo estado (`docs/media/bar/` y `docs/media/bar/design/`): medidas, radios, roles de color, textos y orden coinciden.
  - En un niri anidado y aislado, con Quickshell de verdad y datos reales: partida, isla y sólida (`docs/media/bar/real-niri-*.png`). Las ventanas arrancan debajo de los 44 px.
- El núcleo suma lo que la barra necesitaba: el micrófono (`foo mic`), la distribución de teclado (`foo keyboard`) y el disco y el tiempo encendido en `foo stats`, con sus pruebas.

**No se probó:**
- Hacer clic en la barra real: los paneles desplegados se vieron solo en la hoja offscreen.
- La letra del diseño: acá no está Roboto Flex ni Roboto, así que las capturas usan la sans-serif del sistema (los textos se ven algo más gruesos que en el artboard).
- El clima (la temperatura junto a la hora, la sensación térmica y el pronóstico del calendario): falta de dónde sacarlo y no se muestra.
- `foo mic` y `foo keyboard next` de verdad, y el tema claro de la barra.
