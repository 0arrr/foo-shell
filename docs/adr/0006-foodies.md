# 0006 — Los foodies: 13 estados, una especie por agente y crías para los subagentes

- Estado: aceptada
- Fecha: 2026-11-30
- Reemplaza: el modelo de un solo robot con estados globales

## Contexto

Antes había una sola mascota: un robot en la barra con 8 estados globales (`idle`, `thinking`, `searching`, `coding`, `building`, `permission`, `success`, `error`) y un `task` de texto libre armado por el hook. El canvas de diseño (artboard «Mascotas de IA — m3-pets») propone otra cosa: un foodie por agente, ocho especies, trece estados, globos al cambiar de estado, etiqueta al pasar el mouse, mini-foodies y panel de agentes en la barra, y los subagentes como crías. Robotín (la especie `robot`) es el principal.

## Decisión

- **Estados (13, ids en inglés):** `hello`, `idle`, `sleeping`, `thinking`, `reading`, `building`, `running`, `browsing`, `delegating`, `waiting`, `done`, `error`, `bye`. Equivalencias con los ocho estados globales de antes: `searching` → `reading`, `coding` → `building`, `building` → `running`, `permission` → `waiting`, `success` → `done`.
- **`sleeping` lo calcula `food`**: un agente quieto (`idle` o `done`) durante 5 minutos se duerme, y `food` avisa a la UI cuando pasa (la UI no mira el reloj).
- **Especies:** `robot`, `drop`, `cat`, `owl`, `ghost`, `bunny`, `octopus`, `mushroom`, en ese orden. `food` le da a cada sesión nueva la primera especie libre: el primer agente trae a Robotín. La especie no cambia mientras vive la sesión.
- **Crías:** un subagente es una sesión con `parent`. Con Claude Code: `SubagentStart` crea `<sesión>/<agent_id>` (el agente queda `delegating`), las herramientas que traen `agent_id` mueven a la cría y `SubagentStop` la borra. Borrar una sesión borra sus crías. La UI las dibuja al 72 %.
- **`activity: { kind, target }` en vez de `task`:** `kind` es un id (`editing`, `reading`, `searching`, `running`, `browsing`, `delegating`, `permission`, `failed`) y `target` un dato corto (un archivo sin carpetas, un programa, un dominio, una herramienta). La UI lo traduce (`foodie-detail-<kind>`): así un cambio de idioma en vivo no espera a ningún agente, y el protocolo no lleva frases.
- **Privacidad (más estricta que antes):** nunca el pedido, el comando entero, lo que se busca ni la URL entera. De Bash solo el programa (la primera palabra, y solo si es un nombre simple); de una página, el dominio.
- **Contrato `--json` / protocolo de `food`:** cambia (`task` sale; entran `activity`, `species`, `parent`, `project`, `since_ms`, y los estados nuevos). foo es un repo nuevo sin versión publicada: no hay quien dependa del formato viejo. Desde acá, sumar campos sí; cambiar o quitar, con otro ADR.
- **Dibujo:** el motor del diseño se portó tal cual a QML (`shell/foodies/FoodieDraw.js`, sobre `Canvas`), en las coordenadas del diseño (viewBox `0 −22 100 122`). Si diseño y código no coinciden, manda el diseño.
- **Dónde viven:** sobre el dock, en una esquina (`FoodieStage`, ventana `FoodiesOverlay`), y en la barra (`FoodiesMini` + `AgentsPanel`). Configuración en `foodies.*`; la vieja `companion.*` se lee y se guarda como `foodies`.

## Consecuencias

- Los hooks de Claude Code se registran en 12 eventos (antes 8): hay que volver a correr `foo agent install-hooks` (lo hace `fooos setup`).
- El plugin de OpenCode pasa a los estados nuevos. Codex y Gemini CLI todavía no tienen hooks (skill `foo-add-agent`).
- Una sesión de un subagente que no manda `SubagentStop` (un corte) queda hasta que vence a los 10 minutos, como cualquier otra.

## Cómo se probó

- `cargo test -p foo-agent`: los 13 estados y su prioridad, especies (Robotín primero, se reusa la que queda libre), crías (heredan el proyecto, se van con su agente), dormirse a los 5 minutos, formato JSON fijo; y el hook de Claude Code con JSON armados según la documentación de hooks: un turno completo, cada herramienta, subagentes, permisos, fallas y que nunca pase un secreto del comando, el pedido o la búsqueda.
- `cargo test -p food -p foo-cli`: el pedido `agent_set` con actividad, padre y proyecto; la salida para personas de `foo agent status` con las crías con sangría.
- La UI: hoja de pruebas con las 8 especies × 13 estados y una demo con tres agentes y una cría, en español, inglés y `en-XA`, capturadas y filmadas con `qml6` offscreen (`tools/foodie-capture.sh`, resultados en `docs/media/`).

- **De verdad, en un niri anidado y aislado** (`tools/nested-session.sh`: config, `HOME`, `XDG_RUNTIME_DIR` y D-Bus propios; `food` y la UI del repo con Quickshell): con `foo agent set` se vio a Robotín delegando con su cría (Michi) leyendo, la cría construyendo, Gota pidiendo permiso, la cría yéndose y Robotín terminando; los mini-foodies en la barra siguen igual. Capturas y video en `docs/media/session/`. Esa prueba encontró dos errores que offscreen no se veían (el `Canvas` vacío con `Cooperative` y la ventana que no cambiaba de tamaño) y uno de idiomas (`LayoutMirroring` en las ventanas); los tres están arreglados.

**No se probó:** con un Claude Code de verdad mandando hooks (los JSON de las pruebas siguen la documentación, no una captura real); el plugin de OpenCode (no hay `node` ni OpenCode en la máquina); el globo y la etiqueta al pasar el mouse, y el panel de agentes abierto, dentro de Quickshell (sí en la demo offscreen).
