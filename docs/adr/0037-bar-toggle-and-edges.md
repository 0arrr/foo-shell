# 0037 — Apagar la barra y la barra del diseño en cualquier borde

- Estado: aceptada
- Fecha: 2026-12-02
- Amplía el [ADR 0009](0009-identical-to-design.md): la barra del diseño ya no queda solo arriba.

## Contexto

La persona pidió dos cosas en Ajustes:

1. Poder **prender o apagar la barra**, tanto en la página «Barra» (la del diseño) como en «Barra (antes)». No había ninguna clave para eso: la única forma era no tener foo-shell.
2. En la página «Barra», **elegir el borde**: arriba, abajo, izquierda o derecha.

`bar.position` ya existía, pero la barra del diseño (artboard «Topbar») solo estaba hecha para ir arriba: en otro borde, `shell.qml` usaba la barra de antes, que se ve distinta. El artboard no dice cómo se ve la barra en otro borde, así que se preguntó (ADR 0009). La persona eligió **adaptar la barra del diseño a los cuatro bordes** y, a los costados, **íconos apilados**.

## Decisión

- **`bar.enabled`** (`true` por defecto): apagada, no hay ninguna barra (ni la del diseño ni la de antes) y no se reserva lugar. Las notificaciones y los foodies flotantes dejan de correrse por ella.
- **La barra del diseño va en el borde de `bar.position`**, con los estilos `modular` y `solid`. La de antes queda solo para `fill` y `notch`.
  - **Abajo:** la misma barra espejada. La franja y las cápsulas van contra el borde de abajo; el notch, redondeado arriba, abre la fecha y los paneles hacia arriba. Las tarjetas de los paneles (4 de margen arriba y 18 abajo en el artboard) se corren 14 para que el margen grande quede del lado de afuera.
  - **A un costado:** las cápsulas van una debajo de la otra (el grupo de la izquierda arriba, el de la derecha abajo), **solo con íconos**: la hora en dos renglones (horas y minutos), la música solo con la tapa, CPU y RAM con la sigla arriba del valor (o de las barritas), la red y el volumen solo con el ícono, la batería y el teclado con el texto chico debajo del ícono, y la campana redonda con un punto rojo en vez del contador. El notch va en el medio del costado, redondeado hacia la pantalla, y abre los paneles **al lado**, hacia el centro.
  - Las orejas del notch se dibujan en cualquier esquina (`Ear.corner`).
- **En Ajustes:** la página «Barra» suma «Mostrar la barra» y «Posición» al principio de «Diseño general»; «Barra (antes)» suma «Mostrar la barra» (la posición ya estaba).
- La ventana de la barra mide 560 px hacia el centro de la pantalla en cualquier borde (lo que necesitan los paneles) y deja pasar los clics donde no hay nada, como antes.

## Consecuencias

- Con la configuración por defecto (`top`, `enabled`) la barra queda igual que el artboard: lo nuevo solo se ve si se cambia.
- Quien tenía `bar.position` en otro borde con `modular` o `solid` pasa de la barra de antes a la del diseño en ese borde. Para volver a la de antes, `bar.style` `fill` o `notch`.
- La barra vertical no tiene artboard: si se diseña una en el canvas, manda el diseño y este ADR se actualiza.
- Los mini-foodies del notch y los paneles no cambian de tamaño a un costado: el notch se ensancha si hace falta.

## Cómo se probó

- **foo-shell del repositorio en un niri anidado y aislado** (`HOME`, `XDG_RUNTIME_DIR` y D-Bus propios), cambiando `bar.position` en vivo con `foo config set` y con capturas:
  - Barra partida arriba, abajo, a la izquierda y a la derecha, con una notificación guardada (la campana) y un agente (los mini-foodies). Arriba queda igual que antes.
  - Isla arriba, abajo y a la izquierda.
  - El calendario abierto en los cuatro bordes (con una copia del shell que arranca con `panel: "cal"`, porque en el niri anidado no se puede hacer clic): arriba baja como el artboard, abajo sube, a los costados se abre hacia el centro.
  - En el log de Quickshell, ningún error ni aviso nuevo. Dos errores aparecieron y se arreglaron en el camino: el notch y el grupo de la derecha anclados a la posición de arriba (se quedaban afuera de la ventana al pasar a un costado; ahora la posición se calcula sin anclas) y avisos de `Grid` al cambiar de borde (ahora solo `columns`).
- **`bar.enabled`** con el `food` y el `foo` de la rama en el mismo niri anidado: `foo config set bar.enabled false` saca la capa `foo-bar` (`niri msg layers`) y `true` la vuelve a poner.
- **Ajustes** con `tools/settings-sheet.sh`: «Mostrar la barra» y «Posición» en «Barra», y «Mostrar la barra» en «Barra (antes)», con los textos en español.
- `cargo fmt --check`, `cargo clippy --workspace --all-targets -D warnings` y `cargo test --workspace` (con la prueba nueva de `bar.enabled` y `bar.position` en `foo-config`).

**Sin probar:** hacer clic en la barra a un costado (abrir cada panel, el menú de la bandeja, la campana); los paneles de Wi-Fi, Bluetooth, volumen, sistema, música, agentes y notificaciones a un costado y abajo (solo el calendario); la isla a la derecha; la bandeja llena, muchos workspaces (más de los que entran en el alto) y un monitor vertical; que niri corra las ventanas abiertas al apagar la barra (en la captura la terminal no se movió, aunque la capa ya no estaba); la escritura de derecha a izquierda; una sesión real.

## Después de integrarlo

- `Bar::uses_design()` (ADR 0033) y la fila Posición de Ajustes (ADR 0034) decían que la barra del diseño solo va arriba. Desde este ADR dependen solo del estilo (`modular` o `solid`), en cualquier borde; el cambio se hizo al traer esta rama sobre `main`, con la prueba `the_design_bar_reads_bar_modules_only_when_it_is_drawn` actualizada.
- Se quitó la parte de `BarTab.qml` (la pestaña la sacó el ADR 0031 de `remove-legacy-settings-tabs`) y se renumeró este ADR, que era 0031.
- Sin correr `cargo` en esta integración: la CI lo hace.
