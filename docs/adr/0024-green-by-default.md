# 0024 — El tema por defecto es el verde

- Estado: aceptada
- Fecha: 2026-12-01

## Contexto

El tema por defecto era `foo`, el violeta del diseño Material 3 (primary `#D0BCFF`). La persona pidió que, por defecto, foo sea **verde**. foo ya trae `foo-green` y `foo-green-light`, los colores del ajuste «Verde» del diseño, con todos los roles de Material 3 escritos (no calculados).

## Decisión

- `theme::DEFAULT` pasa a ser `foo-green`. Es el valor de `theme.name` sin configuración y el tema al que se cae si el elegido no existe. Con `theme.mode` en `light`, se usa `foo-green-light`.
- El violeta sigue existiendo como tema `foo` (Ajustes › Tema › Violeta, o `foo theme set foo`).
- Los colores fijos que se ven antes de que `food` conteste o sin la configuración del usuario pasan a ser los de `themes/foo-green.json`: `shell/Theme.qml`, `shell/FooClient.qml`, los respaldos de los ajustes de tema, los globos de los foodies (`FoodieStage.qml`), el tema de SDDM (`sddm/foo/theme.conf` y los respaldos de `Main.qml`) y el anillo de foco de `compositors/niri/foo-layout.kdl`. Este último es el que queda con la config de sistema de niri ([ADR 0022](0022-niri-system-config.md)), que no incluye la exportación de colores.
- Los artboards del diseño siguen siendo violetas: las comparaciones con el diseño se hacen con el tema `foo`. Las hojas de prueba (`*-sheet.qml`, `demo.qml`) y los tests de exportación usan `foo` por nombre y no cambian.

## Consecuencias

- Una instalación nueva es verde en todos lados: la barra, los ajustes, el lanzador, las luces del fondo y de la bienvenida (salen del acento), el inicio de sesión y el borde de la ventana con foco.
- Quien ya tiene un `config.json` de foo sigue con su tema: foo guarda la configuración completa, así que ahí figura `"name": "foo"`.
- El texto sobre el acento es `#0D3900` sobre `#9CD67D`, igual de legible que el violeta (los dos son del esquema de Material 3).

## Cómo se probó

- Tests de `foo-config`: sin configuración, `theme.name` es `foo-green`, `resolve` da el acento `#9cd67d` y un tema que no existe cae a `foo-green`; el tema `foo` conserva sus roles violetas.
- **No se probó:** no se corrieron los tests (no había `cargo` en la máquina, que era Windows), ni una sesión real, ni SDDM, ni niri.
