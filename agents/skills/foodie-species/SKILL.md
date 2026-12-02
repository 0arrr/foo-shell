---
name: foodie-species
description: Todo lo de los foodies, las mascotas animadas de foo Shell que muestran qué hace cada agente de IA: ajustar a Robotín (el foodie principal), crear una especie o skin nueva (Gota, Michi, Búho, Fantasmita, Conejo, Pulpo, Hongo u otra), sumar o cambiar un estado, las crías de los subagentes, y dónde viven (dock, barra, panel de agentes). Usala para cualquier pedido sobre los foodies, la mascota o sus animaciones.
---

# Los foodies

Cada agente de IA que corre tiene **un foodie** que muestra lo que hace. El principal, el que aparece primero, es **Robotín**. Cada agente nuevo trae otra especie, y los **subagentes son crías** (72 % del tamaño) que nacen al lado de su padre y se van cuando termina.

Referencia: artboard **«Mascotas de IA — m3-pets»** (`project/Pets.dc.html`) del [canvas](https://claude.ai/artifact/98PWh56HUqpFVYUjzWk121). Leelo con la herramienta Artifact antes de cambiar algo visual: la geometría, las paletas y el movimiento están en su `<script>`.

- La geometría y la paleta de Robotín: [references/robot.md](references/robot.md).
- Los 13 estados, cómo se ve cada uno y qué hook lo dispara: [references/states.md](references/states.md).

## Cómo está armado

Decisión: [ADR 0006](../../../docs/adr/0006-foodies.md).

- **`food`** guarda las sesiones de agentes (`agent`, `session`, `state`, `activity`, `species`, `parent`, `project`, `since_ms`; crate `foo-agent`), les da la especie (la primera libre: Robotín para el primero), los duerme a los 5 minutos quietos y avisa con `agent_changed`.
- **`foo agent …`** es la única puerta de entrada (los hooks lo llaman).
- **La UI** (`shell/foodies/`): el motor del diseño portado tal cual a `FoodieDraw.js` (dibuja en un `Canvas`, `viewBox 0 -22 100 122`, 12 cuadros por segundo); cada especie es un caso de `body()` con sus anclas y su paleta. Componentes: `Foodie` (uno), `FoodieStage` (sobre el dock), `FoodiesMini` (barra), `AgentsPanel`, `FoodiesOverlay` (la ventana), y `FoodieModel.js` (lo que manda `food` → lista de agentes). SDDM lleva una copia del motor en `sddm/foo/` (una prueba exige que sea igual).
- **Idénticos al artboard** ([ADR 0020](../../../docs/adr/0020-foodies-from-design.md)): `Draw.fit` encaja el dibujo como el `<svg>` del diseño (cajas de 26 × 30 en la barra y 40 × 46 en el panel), `Foodie.texts: false` saca las zetas (barra y panel), `phase` es el `t + i·k` del diseño. Colores de la UI con `Theme.colors` (globo primaryContainer, etiqueta surfaceContainerHighest). Lo que no está en el artboard va detrás de `foodies.extras`. Comparar contra el artboard: `tools/foodie-capture.sh pets <carpeta>` (hoja `pets-sheet.qml`) y el artboard renderizado con zen-browser headless; ejemplos en `docs/media/foodies/`.
- **Probar sin `food` ni niri:** `tools/foodie-capture.sh sheet|video|demo|demo-shot|pets` (con `qml6` offscreen; la hoja de pruebas es `shell/foodies/sheet.qml` y la demo, `demo.qml`). **Con todo de verdad**, en un niri anidado: `tools/nested-session.sh`.
- Dónde viven: sobre el dock, abajo a la derecha (a 24 del borde y 96 de abajo), en orden de llegada de izquierda a derecha, con un globo al cambiar de estado y la etiqueta al pasar el mouse; en la barra, mini-foodies (agentes y crías, «N trabajando» / «N te necesita») y un panel con la lista de agentes. Detalle en `docs/agents.md`.

## Especie nueva

1. Un id en inglés y minúsculas (`drop`, `cat`…). Si está en el diseño, portá su dibujo tal cual; si es nueva, dibujo **propio** (nunca un logo ni una marca).
   Los ids van en inglés (el nombre visible, en español): `robot` (Robotín), `drop` (Gota), `cat` (Michi), `owl` (Búho), `ghost` (Fantasmita), `bunny` (Conejo), `octopus` (Pulpo), `mushroom` (Hongo). En el diseño están en español (`gota`, `michi`…): se traducen al portarlos.
2. Archivo de la especie: anclas (`eye_y`, `mouth_y`, `eye_dx`, `top`, `c`), paleta de 6 colores y la función del cuerpo. Ojos, boca, accesorios y movimiento **son del motor**: una especie casi nunca los toca.
3. Su nombre visible en `i18n/*/foodies.ftl` (`foodie-species-<id>`), su lugar en `SPECIES` (en `FoodieDraw.js` y en `foo-agent`) y su paleta.
4. Verla en los 13 estados y en los tres tamaños (dock, cría, mini de la barra): `tools/foodie-capture.sh sheet` y mirar la imagen.
5. Documentar en `docs/agents.md` y cerrar con **`foo-verifier`**.

## Estado nuevo

1. Sumalo al modelo de `food` (los estados desconocidos se muestran como `thinking`: nada se rompe).
2. Su dibujo en el motor (ojos, boca, accesorio, movimiento) y su texto del globo (`foodie-state-<id>` en es y en, marcado `# @dynamic`).
3. Qué lo dispara en **cada** agente: [references/states.md](references/states.md) y `foo-add-agent`.
4. El JSON de `foo agent status --json` es contrato: sumar sí, cambiar no.

## Reglas

- Las animaciones representan **eventos reales**, no las decide un modelo: no gastan tokens.
- Un foodie nunca roba el foco ni tapa lo que la persona usa; `foodies.enabled false` los apaga.
- `animations.enabled false`: quietos, solo cambian de cara.

## Trampas (encontradas en la prueba de verdad)

- El `Canvas` va con `renderStrategy: Canvas.Immediate`: con `Cooperative`, en la ventana de los foodies (una capa transparente de Quickshell) quedaba vacío.
- La ventana de los foodies tiene **tamaño fijo** (sale de la config): una capa que cambia de tamaño después de aparecer quedaba dibujada con el tamaño del principio. Por eso, cuando cambian `foodies.size` o `foodies.corner`, `shell.qml` la crea de nuevo (un `Variants` con el modelo `"<tamaño>:<esquina>"`, [ADR 0027](../../../docs/adr/0027-foodies-placement-and-live-size.md)). Algo nuevo que cambie el tamaño de la ventana va en ese modelo.
