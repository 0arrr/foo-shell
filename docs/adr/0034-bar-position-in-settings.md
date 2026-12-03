# 0034 — Posición de la barra en Ajustes

- Estado: aceptada
- Fecha: 2026-12-03
- Complementa a [ADR 0009](0009-identical-to-design.md) y a [ADR 0031](0031-remove-legacy-settings-tabs.md).

## Contexto

`bar.position` (`top`, `bottom`, `left`, `right`) existe en la configuración y la shell lo respeta, pero el único control que lo cambiaba era el de la pestaña «Barra» de antes (`shell/settings/tabs/BarTab.qml`), que el [ADR 0031](0031-remove-legacy-settings-tabs.md) sacó. La página Barra del diseño no tiene ese control, así que desde Ajustes ya no se podía poner la barra abajo, a la izquierda ni a la derecha; solo con `foo config set bar.position`. Pasaba también con `settings.extra_pages` prendido.

## Decisión

- La tarjeta «Diseño general» de la página Barra suma una fila **Posición** (Arriba, Abajo, Izquierda, Derecha) que escribe `bar.position`. Va después de «Estilo». Sin valor guardado se ve «Arriba».
- Al escribir este ADR, la barra del diseño solo se dibujaba arriba (desde el [ADR 0036](0036-design-bar-at-the-bottom.md) también abajo; la descripción de la fila se ajusta a «izquierda o derecha») (`designBar` en `shell/shell.qml`, `Bar::uses_design()`): en otro borde se usa la barra de antes. Para no sorprender, la descripción de la fila lo dice («Fuera de “Arriba” se usa la barra de antes, sin notch»).
- Textos: se reutilizan `settings-bar-position` y `settings-bar-position-{top,bottom,left,right}` (ya estaban en `es` y `en`) y se suma `settings-bar-position-desc` en `es`, `en` y el módulo QML.
- No se vuelve a la pestaña vieja ni se toca el código de Rust.

## Consecuencias

- (Hoy vale para izquierda y derecha.) En otro borde que no sea arriba, la persona pierde el notch, las cápsulas y la vista previa fiel; la página sigue editando `bar.modules`, que esa barra no lee (usa `bar.layout`, que se cambia con `foo bar`). Queda como deuda: o la página muestra el orden de `bar.layout` en esos casos, o la barra del diseño aprende a ir en otros bordes.
- `foo bar` (`move`, `reset`, `layout`) ya sigue a la barra que se dibuja ([ADR 0033](0033-bar-move-follows-the-drawn-bar.md)), así que sigue valiendo con la barra en otro borde.

## Cómo se probó

- Se revisó a mano que `bar.position` acepta los cuatro valores (`position_can_be_set_to_every_edge` en `foo-config`) y que la shell lo lee en `shell.qml` y `Bar.qml`.
- `shell/i18n/catalogs.js` se editó a mano con la misma clave en los tres idiomas (incluido el pseudo-idioma, con la misma cuenta que `pseudo_text`), en el lugar que ocuparía la exportación.

No se probó: la ventana de Ajustes real ni la hoja (`tools/settings-sheet.sh`) con la fila nueva; el cambio de barra en vivo al tocar cada opción; que el texto de la descripción entre en una línea; `cargo test` (esta máquina no tiene `cargo`: hay que correr `tools/i18n-export.sh` para confirmar que `catalogs.js` coincide con la prueba `the_qml_module_is_up_to_date`).
