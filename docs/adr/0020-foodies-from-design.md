# 0020 — Los foodies son el artboard «m3-pets»

- Estado: aceptada
- Fecha: 2026-11-30
- Completa a: ADR 0006 (los foodies)

## Contexto

La persona pidió que la UI sea **idéntica** a los artboards (ADR 0009). El motor de dibujo de los foodies (`FoodieDraw.js`) ya era el del artboard «Mascotas de IA — m3-pets» (`Pets.dc.html`) línea por línea, pero lo que lo rodeaba no: el globo usaba `accent`/`base` en vez de primaryContainer; la etiqueta medía 32 px fijos con el detalle en 11 px; los mini-foodies se estiraban a 26 × 32 (el artboard los mete en una caja de 26 × 30 que conserva la proporción) y dibujaban las zetas; el panel y la barra no incluían las crías como el artboard; los foodies del dock iban de derecha a izquierda, a 12 px del borde y sobre la barra; el paseo se cortaba de golpe; «Nadie trabajando», las horas y Robotín dormido sin agentes no están en el artboard.

## Decisión

- **Motor**: `Draw.fit` hace lo que el `<svg>` del artboard (`xMidYMid meet`): la escala que entra, centrado. `Foodie` acepta un alto propio (cajas de 26 × 30 en la barra, 40 × 46 en el panel, 84 × 96 en la fila de especies), `texts: false` (sin zetas: la barra y el panel del artboard solo dibujan trazos) y `phase` aparte de `seed` (el `t + i·k` del artboard: 0,7 en el dock y el panel, 1 en la barra, 0,4 en la fila de especies).
- **Dock** (`FoodieStage`, `FoodiesOverlay`): en el orden en que llegaron, de izquierda a derecha (espejado en las esquinas izquierdas), a 24 px del borde y a 96 px de abajo si hay dock (`dock.enabled`; si no, 24). Lugar de 1,45 × tamaño y 210 px de alto. Globo primaryContainer/onPrimaryContainer; etiqueta surfaceContainerHighest con relleno 3 · 10 y el detalle a 10,5 px. Al salir de `idle` el paseo vuelve al centro de a poco (× 0,85 por cuadro).
- **Barra** (`FoodiesMini`): botón de 32 con relleno 0 · 6, foodies de 26 × 30 pegados (agentes y después crías, hasta cuatro), «+N», resumen a 18 px; abierto, surfaceContainerHigh; al pasar el mouse, brillo (MultiEffect, solo con GPU). «Trabajando» cuenta todo lo que no está `idle` ni `sleeping`, y con cero dice «0 trabajando».
- **Panel** (`AgentsPanel`): surfaceContainerLowest, renglones surfaceContainer, «hace cuánto» en segundos y minutos, en el orden de llegada.
- **Orden de llegada**: `food` ordena las sesiones por la última novedad, pero da la especie a cada una en el orden en que llega (la primera libre); por eso el orden de las especies es el de llegada (`FoodieModel.ordered`).
- **Robotín primero**: el artboard le da Gota al primer agente; foo mantiene a Robotín como el principal (AGENTS.md y ADR 0006). Las comparaciones usan el artboard con las especies de foo puestas en sus agentes de ejemplo.
- **Lo que foo tiene y el artboard no**, detrás de `foodies.extras` (apagado): Robotín durmiendo en la barra sin agentes, el aviso «Ningún agente trabajando» del panel y las horas en «hace cuánto». `foodies.corner` y `foodies.size` siguen: sus valores por defecto son los del artboard.
- Los componentes toman los colores de `Theme.colors` (nombres de M3) y aceptan todavía los nombres viejos (`dim`, `hover`, `panel`, `row`...) que les pasa la barra.

## Consecuencias

- La barra (`shell/bar/`, de otro trabajo) tiene que pasarles `Theme.colors` y `foodies.extras`; mientras tanto andan con los nombres viejos. El menú de la barra todavía pinta los renglones con `surface` (el artboard: surfaceContainer) y pone su propia tarjeta.
- Las zetas de `sleeping` están en el código del artboard (`overlay`) pero el artboard renderizado no las muestra (el `<text>` dentro de un `<svg>` del soporte del canvas no se pinta): foo las dibuja, como dice el código y la skill.
- Hoja nueva: `shell/foodies/pets-sheet.qml` (`tools/foodie-capture.sh pets`), el artboard rehecho con los componentes de verdad (sin el panel «Simular agentes», que es de la demo).

## Cómo se probó

- `tools/foodie-capture.sh pets` (qml6 offscreen) en los 13 estados, con el panel abierto y con una cría, contra el artboard renderizado con zen-browser headless con el `state` parcheado (mismo `t`, mismas especies, sin el temporizador). Comparaciones en `docs/media/foodies/cmp-pets-*.png`: los dibujos, globos, etiquetas, mini-foodies y renglones del panel coinciden píxel a píxel salvo el antialiasing de las letras (FreeSans en los dos: Roboto Flex no está instalada).
- `cargo test -p foo-i18n -p foo-config` (incluye que la copia del motor en `sddm/foo` sea igual).
- En Quickshell de verdad, con `food` y agentes de mentira (`foo agent set`), en el niri anidado y aislado de `tools/nested-session.sh`: los foodies del dock en orden de llegada, la cría al final, contra la esquina (`docs/media/foodies/nested-dock.png`).
- **No se probó**: el brillo del hover (MultiEffect no dibuja offscreen); los mini-foodies y el panel dentro de la barra real (la barra nueva, `TopBarContent.qml`, todavía no tiene el módulo `foodies`; no es de este cambio); con hooks de Claude Code reales.

## Confirmado por la persona (2026-11-30)

El primer foodie sigue siendo **Robotín** (no Gota, como el artboard), y las zetas de `sleeping` se siguen dibujando (como dice el código del artboard).
