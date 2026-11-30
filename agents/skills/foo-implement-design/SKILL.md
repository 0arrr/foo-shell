---
name: foo-implement-design
description: Llevar una pantalla del canvas de diseño Material 3 de foo Shell (barra con notch, launcher, menú de energía, configuración, notificaciones y OSD, dock, capturas, bloqueo, greeter o los foodies) a la UI real en Quickshell/QML, con los colores del tema, datos reales de food y los estados interactivos del diseño. Usala cuando se pide implementar o ajustar una pantalla «como en el diseño».
---

# Implementar una pantalla del diseño

## 1. Leer el diseño

Canvas: **https://claude.ai/artifact/98PWh56HUqpFVYUjzWk121**. Con la herramienta Artifact (`action: "read"`, nunca WebFetch):

1. `project/canvas.json`: qué artboards hay (puede haber nuevos desde la última vez).
2. El `project/<Artboard>.dc.html` de la pantalla, **entero**: el HTML es la estructura y el `<script>` (`renderVals()`, `state`) es el comportamiento.

No cambies el canvas salvo que la persona lo pida.

## 2. Traducir

| En el diseño | En foo |
|---|---|
| Colores de `palette()` y los hex sueltos | Tokens del tema (`Theme`): nunca hex en un componente. Si el tema no tiene el token, se suma al tema |
| Roboto Flex, tamaños y pesos | La tipografía del tema; los tamaños del diseño |
| `<sc-if>` y `<sc-for>` | `visible`/`Loader` y `Repeater` |
| `state` y los `onClick` de `renderVals()` | Estado en QML; las acciones del sistema van por `food`, nunca desde QML |
| Datos de ejemplo (usuarios, paquetes, notificaciones) | Datos reales de `food` (`foo … --json`). **Nunca** los datos de demo en el código |
| Animaciones CSS (`transition`, `cubic-bezier(0.2,0,0,1)`) | `Behavior`/`NumberAnimation` con la misma curva y duración; respetar `animations.enabled` |
| `<button>`, `aria-label`, foco visible | Elementos con foco de teclado, `Accessible.name`, anillo de foco del tema |
| Las props del `data-props` (`dark`, `barStyle`…) | Claves de configuración de foo (`foo config set …`) |

## 3. Reglas

- La UI **solo dibuja**: si una pantalla necesita algo que `food` no da, primero el comando en el núcleo (con `--json`) y después la UI.
- **Los textos del diseño van a los catálogos**, no al QML: el texto del artboard en `es`, su traducción en `en` y una clave en inglés por cada uno (skill `foo-i18n`). Mirá la pantalla también con `en-XA` (textos más largos) y, si cabe, espejada (derecha a izquierda).
- Si el diseño y el código no coinciden, manda el diseño. Si el diseño no se puede hacer igual (un límite de Wayland o de Quickshell), hacé lo más parecido y decilo.

## 4. Cerrar

- **`foo-screenshots`**: una captura de la pantalla en cada estado importante, para compararla con el artboard.
- **`foo-verifier`**.
- En el informe: qué partes del artboard quedaron, cuáles no y por qué.
