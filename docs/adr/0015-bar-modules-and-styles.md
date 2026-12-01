# 0015 — La barra arma sus módulos con la página Barra de Ajustes

- Estado: aceptada
- Fecha: 2026-11-30

## Contexto

La página Barra de Ajustes (ADR 0014) guarda `bar.modules` (qué módulo va en cada lado y cuáles comparten cápsula), `bar.styles` (el diseño de cada módulo), `bar.notch` y `bar.height`, pero la barra (`shell/bar/TopBarContent.qml`) tenía su orden fijo, el del artboard «Topbar». Hay dos artboards que hablan de la barra: «Topbar» la dibuja con los valores por defecto y la página Barra de «Configuración» muestra, en su vista previa chica, cómo queda cada módulo con cada diseño. Ninguno dibuja la barra sin notch ni con otro alto.

## Decisión

- La barra dibuja grupos a partir de `bar.modules`: a los costados, una cápsula por grupo; los del centro, en el notch; en la isla, todo en el notch (izquierda, una rayita, el centro, otra rayita, la derecha). Cada módulo es un componente que se dibuja igual en una cápsula o en el notch, con los colores y medidas del notch adentro de él.
- Con los valores por defecto la barra queda igual que antes (y que el artboard «Topbar»): mismos anchos, márgenes y separaciones. Lo único que cambió es que la carátula de la música ahora queda centrada en la cápsula, como en el artboard (antes estaba 2 px más arriba), y que el notch con un panel abierto mide lo que el panel (380 o 360 + 32), como en el artboard (antes quedaba 4 px más angosto).
- `bar.styles` sigue a la vista previa de Ajustes, a la escala de la barra: números de 22 px (el activo de 30), puntos todos iguales, la hora con la fecha numérica abajo (`topbar-day-month`), solo valores o barritas de tres segmentos para CPU y RAM, red y volumen con ícono, texto o ambos.
- Donde los dos artboards no coinciden, manda «Topbar» para los valores por defecto:
  - `media: classic` es carátula, título y artista, sin los botones ⏮ ⏯ ⏭ de la vista previa (están en el panel que abre).
  - En la isla, `sysmon: text` muestra solo el CPU y `network: both` solo el ícono, como el artboard; la vista previa muestra todo.
  - La bandeja sí entra en la isla si está en `bar.modules` (el artboard «Topbar» no la dibuja en la isla; la vista previa sí).
- Sin música, `classic` y `compact` dejan la carátula sola y `hidden` desaparece (la vista previa hace eso).
- `bar.notch false` (lo que el diseño no dibuja): en la barra partida el centro va en cápsulas como los costados y los paneles bajan en una tarjeta suelta, del color del notch y radio 26, 8 px debajo de la franja. En la isla no cambia nada: todo es el notch.
- `bar.height` (28 a 56): la fila del notch mide eso; las cápsulas, 8 menos; los botones de adentro, 12 menos; la franja y la zona reservada (`exclusiveZone`), 4 más. Los textos no cambian de tamaño.
- Los mini-foodies del artboard «Mascotas de IA» (ADR 0020) van en el notch, a 18 px de lo del centro, y despliegan el panel de agentes (400 px, radio 28, el notch mide lo que el panel). Solo si hay agentes: sin agentes el artboard «Topbar» no los muestra (el de «Mascotas» muestra el botón vacío y «0 trabajando»). `foodies.bar false` los apaga. No son un módulo de `bar.modules`, porque la página Barra del diseño no los lista.
- La campana del artboard «NotifyOSD» (ADR 0017) va primera a la derecha (en la isla, primera después de la rayita) y despliega el centro de notificaciones (400 px) desde el notch; `foo notify center` también. Solo si hay notificaciones guardadas, «no molestar» o el centro abierto: el artboard «Topbar» no tiene campana. Con la barra de 1440 px y todos los módulos, el notch con el centro abierto (432) tapa unos 12 px de la cápsula de sistema; en pantallas más anchas no se tocan.
- Se suma el módulo `battery` a la barra (estaba en `bar.modules` pero no se dibujaba): ícono según la carga y porcentaje; abre Energía.

## Consecuencias

- Mover módulos o cambiar diseños desde Ajustes se ve al instante en la barra.
- La barra sin notch y la de otro alto no tienen artboard: si se diseñan, hay que alinearlas.
- Un grupo de solo botones redondos (launcher, forma, energía) va sin cápsula, como en el artboard.

## Cómo se probó

- `tools/topbar-sheet.sh`: los 11 estados de antes, comparados píxel a píxel con las capturas anteriores (iguales salvo la carátula centrada y el ancho del notch con panel) y con el artboard renderizado (un poco más cerca que antes). Estados nuevos: la campana y el centro (partida e isla), los mini-foodies y el panel de agentes en la barra partida y en la isla, otros diseños de cada módulo, otros grupos y lados, sin notch (cerrada y con el calendario) y altos 28 y 56, en la barra partida y en la isla.
- **No se probó:** en Quickshell de verdad con otra configuración que la de por defecto, la batería con una batería real, la bandeja dentro de la isla con aplicaciones reales, ni el cambio en vivo desde Ajustes con clics reales.

## Confirmado por la persona (2026-11-30)

La campana y los mini-foodies se muestran **solo cuando hay algo** (notificaciones guardadas, «no molestar» o agentes), como quedó.
