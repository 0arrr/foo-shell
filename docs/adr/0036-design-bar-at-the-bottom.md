# 0036 — La barra del diseño también va abajo

- Estado: aceptada
- Fecha: 2026-12-03
- Complementa a [ADR 0009](0009-identical-to-design.md), [ADR 0033](0033-bar-move-follows-the-drawn-bar.md) y [ADR 0034](0034-bar-position-in-settings.md).

## Contexto

La barra del diseño (`shell/bar/TopBar.qml` y `TopBarContent.qml`, con `bar.style` `modular` o `solid`) solo se dibujaba con `bar.position` en `top`. Con `bottom` la shell caía en la barra de antes (`shell/bar/Bar.qml`): la persona movía la barra abajo desde Ajustes y le aparecía otra barra, sin notch ni cápsulas.

## Decisión

- `designBar` en `shell/shell.qml` y `Bar::uses_design()` en `foo-config` aceptan `top` y `bottom`. A la izquierda y a la derecha se sigue usando la barra de antes (`Bar.qml`).
- `TopBar.qml` se ancla abajo (`anchors.bottom`) cuando `bar.position` es `bottom`; la franja reservada es la misma. La bandeja usa el borde `"bottom"`.
- `TopBarContent.qml` suma `atBottom`: la franja de la barra sólida y las cápsulas de los costados van pegadas al borde de abajo; el notch queda pegado abajo, con las orejas y los radios de las esquinas espejados (redondas arriba, rectas abajo); la fila del notch va debajo y lo que se despliega (fecha larga, calendario, volumen, Wi-Fi, agentes, notificaciones...) se abre **hacia arriba**. El contenido del notch pasó de una `Column` a un `Item` con posiciones explícitas para poder invertir el orden. Los paneles ganan 14 px de aire arriba con el notch abajo, para que la esquina redonda no se coma el borde.
- Sin notch (`bar.notch false`) los paneles quedan en una tarjeta suelta, 8 px por encima de la barra.
- `shell/bar/topbar-sheet.qml` acepta `--TOPBAR_POSITION=bottom` para sacar la hoja de pruebas con la barra abajo.

## Consecuencias

- `foo bar move`, `reset`, `layout` y `modules` siguen a la barra del diseño también con `bar.position bottom` (editan `bar.modules`).
- Con la barra a la izquierda o a la derecha se sigue perdiendo el notch y las cápsulas; esa deuda del ADR 0034 queda solo para esos dos bordes.
- La descripción de la fila Posición (`settings-bar-position-desc`) ahora dice «Izquierda y Derecha usan la barra de antes, sin notch»; `shell/i18n/catalogs.js` se editó a mano (el pseudo-idioma con la misma cuenta que `pseudo_text`), sin correr `tools/i18n-export.sh`.

## Cómo se probó

- Se dibujó `shell/bar/topbar-sheet.qml` con `qml6` offscreen y `--TOPBAR_POSITION=bottom`: barra partida, con el calendario abierto, con el panel de sistema en la isla y sin notch con el calendario abierto; y arriba para comparar. El notch queda pegado abajo, los paneles suben y las esquinas se ven bien.
- Se actualizó la prueba `the_design_bar_reads_bar_modules_only_when_it_is_drawn` de `foo-config` (abajo usa la del diseño; izquierda y derecha, la de antes).

No se probó: `cargo test` (esta máquina no tiene `cargo`, así que la prueba actualizada **no se corrió**); la barra real en un niri anidado ni en Hyprland (`tools/ui-screens.sh`); la bandeja con sus menús abajo; varios monitores; los paneles de Bluetooth y notificaciones abajo.
