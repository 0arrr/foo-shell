# 0032 — Colocar módulos de la barra arriba, abajo, izquierda o derecha

- Estado: aceptada
- Fecha: 2026-12-03
- Complementa a [ADR 0015](0015-bar-modules-and-styles.md) y a [ADR 0031](0031-remove-legacy-settings-tabs.md).

## Contexto

Durante el retiro de las páginas viejas de Ajustes, la persona pidió que el menú de la barra (`foo bar`) tuviera la opción de ubicar un módulo entre arriba, abajo, izquierda o derecha.

La lógica ya estaba: `BarSection::from_name` acepta `start|left|top`, `center`, `end|right|bottom` y `hidden`, y `BarLayout` guarda solo start/center/end (en una barra vertical, start es arriba y end, abajo). Por eso `foo bar move <módulo> top` ya movía el módulo, pero la ayuda, el uso y la documentación solo hablaban de `start|center|end|hidden`, y la i18n no listaba las posiciones alternativas.

## Decisión

- Los nombres de colocación válidos para `foo bar move <módulo>` son: `start` (también `left`, `top`), `center`, `end` (también `right`, `bottom`) y `hidden`.
- La ayuda, el uso y el error de sección se actualizan para que `top`, `bottom`, `left` y `right` aparezcan como las formas de ubicar un módulo.
- La documentación del movimiento queda en `docs/bar.md`.

## Consecuencias

- Ningún cambio de comportamiento nuevo: las posiciones ya se mapeaban; ahora se exponen y se documentan como la opción de colocación.
- `foo bar layout` sigue mostrando start/center/end/hidden.

## Cómo se probó

- `foo bar move clock top|bottom|left|right` y `foo bar reset` con una config temporal: ya resolvían a las listas start/end.
- Paridad de claves en `shell/i18n/catalogs.js` tras tocar catálogos (`es` y `en` en 2277 claves, sin de más; el pseudo `en-XA` también).

No se probó: el rebuild del CLI para ver el texto final de `foo bar --help` (esta máquina no tiene `cargo`) ni la ventana real de la barra.
