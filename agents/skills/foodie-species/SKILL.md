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

- **`food`** guarda las sesiones de agentes (`agent`, `session`, `state`, `task`, `parent`, `species`) y avisa con `agent_changed`.
- **`foo agent …`** es la única puerta de entrada (los hooks lo llaman).
- **La UI** dibuja: un motor de dibujo compartido (el `Pen` del diseño, portado a QML `Shape`/`Canvas`, `viewBox 0 -22 100 122`, ~12 cuadros por segundo) y **una especie = un archivo chico de parámetros y cuerpo**, como las skins de Fugy en Fu.
- Dónde viven: caminando sobre el dock, abajo a la derecha, con un globo al cambiar de estado y la etiqueta al pasar el mouse; en la barra, mini-foodies («N trabajando» / «N te necesita») y un panel con la lista de agentes.

## Especie nueva

1. Un id en inglés y minúsculas (`drop`, `cat`…). Si está en el diseño, portá su dibujo tal cual; si es nueva, dibujo **propio** (nunca un logo ni una marca).
   Los ids van en inglés (el nombre visible, en español): `robot` (Robotín), `drop` (Gota), `cat` (Michi), `owl` (Búho), `ghost` (Fantasmita), `bunny` (Conejo), `octopus` (Pulpo), `mushroom` (Hongo). En el diseño están en español (`gota`, `michi`…): se traducen al portarlos.
2. Archivo de la especie: anclas (`eye_y`, `mouth_y`, `eye_dx`, `top`, `c`), paleta de 6 colores y la función del cuerpo. Ojos, boca, accesorios y movimiento **son del motor**: una especie casi nunca los toca.
3. Verla en los 13 estados y en los tres tamaños (dock, cría, mini de la barra) → **`foo-screenshots`**, con una hoja de pruebas que no necesite `food`.
4. Documentar en `docs/foodies.md` y cerrar con **`foo-verifier`**.

## Estado nuevo

1. Sumalo al modelo de `food` (los estados desconocidos se muestran como `thinking`: nada se rompe).
2. Su dibujo en el motor (ojos, boca, accesorio, movimiento) y su texto del globo.
3. Qué lo dispara en **cada** agente: [references/states.md](references/states.md) y `foo-add-agent`.
4. El JSON de `foo agent status --json` es contrato: sumar sí, cambiar no.

## Reglas

- Las animaciones representan **eventos reales**, no las decide un modelo: no gastan tokens.
- Un foodie nunca roba el foco ni tapa lo que la persona usa; `foodies.enabled false` los apaga.
- `animations.enabled false`: quietos, solo cambian de cara.
