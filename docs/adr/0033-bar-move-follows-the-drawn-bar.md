# 0033 — `foo bar` sigue a la barra que se dibuja

- Estado: aceptada
- Fecha: 2026-12-03
- Complementa a [ADR 0032](0032-bar-module-placements.md) y a [ADR 0015](0015-bar-modules-and-styles.md).

## Contexto

La prueba con la barra real (niri anidado) mostró que `foo bar move clock bottom` cambiaba el JSON pero no movía nada en la barra por defecto. `foo bar` escribía siempre en `bar.layout`, que solo leen los estilos de antes (`fill`, `notch` u otro borde); la barra del diseño (`modular` y `solid`, arriba) lee `bar.modules`, con otros módulos (`weather`, `sysmon`, `keyboard`, `layout`, `power`; sin `title`, `foodies`, `cpu`...) y agrupados en cápsulas. La persona había pedido poder ubicar los módulos arriba, abajo, izquierda o derecha desde el menú de la barra.

## Decisión

- `Bar::uses_design()` en `foo-config` dice cuál barra se dibuja: `modular` o `solid` con `bar.position` arriba. Es la misma cuenta que `designBar` en `shell/shell.qml`.
- `foo bar move`, `reset`, `layout` y `modules` siguen a esa barra: con la del diseño editan y muestran `bar.modules`; con la de antes, `bar.layout`. Los módulos válidos son los de la barra que se dibuja.
- En la barra del diseño, `BarModules::move_module` pone el módulo como un **grupo propio** en la parte pedida (si venía en una cápsula con otros, los demás quedan juntos; un grupo que queda vacío se borra). La posición cuenta grupos, desde 1. `hidden` lo saca.
- `foo bar layout --json` suma el campo `design` (`true` si las listas son las de la barra del diseño, con los grupos aplanados).
- **Cambia el contenido de `--json`**, no solo su forma: con la barra del diseño (la de por defecto), `foo bar layout --json` y `foo bar modules --json` devuelven los ids de esa barra (salen `title`, `foodies`, `cpu`...; entran `weather`, `sysmon`, `keyboard`, `layout`, `power`), y en `modules --json` el campo `description` es el nombre corto del módulo (`settings-bar-mod-*`) en vez de la descripción larga. Los nombres de los campos no cambian. Este ADR es el que lo decide.
- No se toca la forma de `bar.modules` ni de `bar.layout`, ni el modo de agrupar con `foo config set bar.modules`.

## Consecuencias

- `foo bar move clock bottom` ahora mueve el reloj a la derecha también en la barra por defecto.
- Un módulo de la barra de antes (`title`, `cpu`...) da error si se mueve con la barra del diseño, con la lista de los que sí hay. Quien cambia de estilo ve las listas del estilo nuevo.
- `shell/settings/LayoutEditor.qml` (manda `foo bar move` con los módulos de la barra de antes) hoy no lo usa ninguna página; si vuelve, tiene que elegir la lista según `design`.
- Para juntar módulos en una cápsula sigue haciendo falta `foo config set bar.modules` o la página Barra de Ajustes.

## Cómo se probó

- Pruebas unitarias nuevas en `foo-config` (`uses_design`, mover, posición, ocultar, módulo de la otra barra) y en `foo-cli` (el JSON con y sin `design`). **Escritas pero no corridas.**

No se probó: nada de esto se compiló ni se corrió (esta máquina no tiene `cargo`: ni `cargo fmt`, `clippy` ni `test`), ni se vio en la barra real. Hay que compilar y repetir la prueba del niri anidado (`tools/ui-screens.sh`) con `foo bar move clock bottom|top|left|right` antes de darlo por bueno.
