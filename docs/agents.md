# Agentes de código

foo muestra lo que hace cada agente de código (Claude Code, OpenCode, Codex...) con los **foodies**: un foodie (una mascota animada) por agente que corre, y las crías de sus subagentes al lado, al 72 %. El principal, el primero que llega, es **Robotín** (especie `robot`); cada agente nuevo trae otra especie. Decisión: [ADR 0017 de Fu](https://github.com/0x0ar/fu/blob/main/docs/adr/0017-estado-del-agente.md).

Esta guía cubre el estado y los comandos. Los foodies son **idénticos al artboard «Mascotas de IA — m3-pets»** del canvas de diseño ([ADR 0020](adr/0020-foodies-from-design.md)) y se ven en dos lugares (claves `foodies.*` de [config.md](config.md)):

- **Sobre el dock** (`foodies.dock`): en una esquina de la pantalla (`foodies.corner`, por defecto abajo a la derecha, la del diseño), a 24 px del borde y a 96 px de abajo si hay dock (encima de su franja de 74; sin dock, a 24), más la barra si está en ese borde. En el orden en que llegaron, de izquierda a derecha; cada uno ocupa 1,45 veces su tamaño (`foodies.size`, 96 por defecto) y las crías miden el 72 %. Al cambiar de estado (salvo a `idle`) muestran 2,6 s un globo (primaryContainer, 22 px, texto de 12 seminegrita); al pasar el puntero, una etiqueta (surfaceContainerHighest, radio 10) con el agente · proyecto y qué hace. Un clic lleva a la terminal del agente y un clic derecho deja fija la etiqueta (ver «Ir al agente»). Quietos (`idle`) caminan de un lado a otro y miran para donde van. Es una sola ventana en el primer monitor, que no reserva lugar ni toma el foco y solo recibe el puntero sobre los foodies. Sin agentes no se muestra (`shell/foodies/FoodiesOverlay.qml`, `FoodieStage.qml`). Si cambian `foodies.size` o `foodies.corner`, la ventana se crea de nuevo (una ventana de capa no cambia de tamaño después de aparecer; [ADR 0027](adr/0027-foodies-placement-and-live-size.md)). En Ajustes › Foodies, «Dónde se ven» elige entre flotantes, en la barra o los dos (`foodies.dock` y `foodies.bar`).
- **En la barra** (`foodies.bar`, el módulo `foodies`): un botón de 32 px con hasta cuatro mini-foodies de 26 × 30 (primero los agentes, después las crías; sin zetas ni sombra), «+N» si hay más, y a 18 px el resumen («2 trabajando», «1 te necesita»; trabajando es todo lo que no está `idle` ni `sleeping`). Un clic abre el **panel de agentes** (400 px, surfaceContainerLowest, radio 0 · 0 · 28 · 28): «Agentes» y cuántos son, y un renglón por agente (surfaceContainer, radio 16) con su foodie en 40 × 46, el nombre y el proyecto, hace cuánto está así (segundos y minutos) y qué hace (en rojo si te necesita); las crías con sangría. Un clic (o Enter) en un renglón lleva a la terminal de ese agente (`FoodiesMini.qml`, `AgentsPanel.qml`). Miden 32 px, así que en una barra de menos de 34 px de grosor (`bar.height`) no se muestran.

Lo que foo tenía y el artboard no queda detrás de `foodies.extras` (apagado): Robotín durmiendo en la barra cuando no hay agentes, el aviso «Ningún agente trabajando» en el panel y las horas en «hace cuánto».

`foo config set foodies.enabled false` los apaga a todos; `food` sigue guardando el estado de los agentes. Cómo se dibujan, las especies y los estados: skill `foodie-species` y [sus estados](../agents/skills/foodie-species/references/states.md).

### Probarlos sin food ni niri

```sh
tools/foodie-capture.sh pets <carpeta>     # el artboard rehecho con los componentes, en los 13 estados,
                                           # el panel abierto y una cría (pets-*.png)
tools/foodie-capture.sh sheet <carpeta>    # las 8 especies × 13 estados
```

Las comparaciones hoja contra artboard están en [media/foodies/](media/foodies/) (a la izquierda el artboard renderizado, a la derecha foo).

## Comandos

```sh
foo agent set building --agent claude --session abc --task "Edit main.rs"
foo agent status            # estado global y sesiones (--json para scripts)
foo agent focus             # enfoca la terminal del agente que más te necesita (Mod+A en niri)
foo agent focus --agent claude --session abc   # la de esa sesión (una cría va a la de su padre)
foo agent clear --agent claude --session abc   # sin opciones borra todo
foo agent hook claude       # lee un hook de Claude Code por la entrada estándar
foo agent install-hooks     # agrega los hooks de los foodies a la configuración de Claude Code
```

Todos necesitan `food` corriendo. `--agent` vale `cli` por defecto y `--session`, `default`.

### Ir al agente

`foo agent set` y `foo agent hook` mandan con cada aviso de dónde vienen: su proceso padre y los de arriba, leídos de `/proc` (el hook, el agente, la shell, la terminal…; hasta 16). `food` los guarda en la sesión (`pids` en `foo agent status --json`). `foo agent focus` busca entre las ventanas del compositor la que tiene alguno de esos procesos, empezando por el más cercano, y la enfoca. Si una terminal muestra varias ventanas desde un solo proceso (`foot --server`, kitty con una sola instancia), gana la que tiene el nombre del proyecto en el título. Sin `--session` va a la sesión que más te necesita y tiene ventana: el mismo orden que el estado global (primero la que espera un permiso, después la que falló…).

Un clic en un foodie flotante o en un renglón del panel de agentes hace lo mismo; el clic derecho en un foodie deja fija su etiqueta. **Adentro de tmux** (el servidor por defecto) busca el panel del agente, salta a ese panel y enfoca la terminal que tiene enganchada esa sesión; si ninguna la tiene enganchada, no hay a dónde ir. **No encuentra la ventana** con screen, zellij o por SSH (el proceso que llega es el del servidor, no el de la terminal), ni si el agente no manda estos datos (un `food` o un `foo` viejo). [ADR 0028](adr/0028-go-to-the-agent.md) y [ADR 0030](adr/0030-default-keybindings-and-tmux.md).

## Estados

Los 13 de los foodies (los ids son el contrato de `foo agent set` y no se traducen):

| Estado | Cuándo |
|---|---|
| `hello` | Empezó la sesión |
| `idle` | Entre turnos, esperando un mensaje |
| `thinking` | Recibió un pedido, o entre una herramienta y otra |
| `reading` | Lee o busca en archivos |
| `building` | Edita o escribe archivos |
| `running` | Corre comandos o herramientas (Bash, MCP) |
| `browsing` | Busca o lee en la web |
| `delegating` | Lanzó un subagente (nace una cría) |
| `waiting` | Te necesita: un permiso o una pregunta |
| `done` | Terminó el turno |
| `error` | Algo falló |
| `sleeping` | Lo calcula `food`: un agente quieto (`idle` o `done`) duerme a los 5 minutos |
| `bye` | La sesión se está cerrando |

Con varias sesiones, el estado global es el de mayor prioridad (ADR 0017). Una sesión sin señales en 10 minutos se descarta.

## Se conectan solos

Al arrancar, `food` conecta con los foodies los agentes que ya se usan: los hooks de Claude Code (si existe `~/.claude`) y el plugin de OpenCode (si existe `~/.config/opencode`). Es idempotente y no pisa lo propio. Se apaga con `foo config set foodies.connect_agents false` (lo ya conectado no se quita: los hooks se sacan de `settings.json` y el plugin se borra a mano).

## Hooks de Claude Code

### Instalarlos con un comando

```sh
foo agent install-hooks --dry-run   # muestra a qué eventos agregaría el hook, sin escribir nada
foo agent install-hooks             # los agrega a ~/.claude/settings.json
```

Es idempotente: si un evento ya tiene un hook de foo, no agrega otro, y no toca nada más de la configuración (el modelo, los permisos y los hooks de otros quedan como están). Antes de cambiar el archivo guarda una copia del original en `settings.json.foo-backup` (solo la primera vez), y un archivo que no es JSON válido se rechaza sin tocarlo. Ojo: al volver a escribirlo, las claves quedan ordenadas alfabéticamente. Con `--settings RUTA` se instala en otro archivo (por ejemplo, el de un proyecto); sin eso, se usa `$CLAUDE_CONFIG_DIR/settings.json` o `~/.claude/settings.json`.

### A mano

Cada hook corre `foo agent hook claude || true`. En `~/.claude/settings.json` (o en el del proyecto):

```json
{
  "hooks": {
    "SessionStart":     [{ "hooks": [{ "type": "command", "command": "foo agent hook claude || true" }] }],
    "UserPromptSubmit": [{ "hooks": [{ "type": "command", "command": "foo agent hook claude || true" }] }],
    "PreToolUse":       [{ "matcher": "*", "hooks": [{ "type": "command", "command": "foo agent hook claude || true" }] }],
    "PostToolUse":      [{ "matcher": "*", "hooks": [{ "type": "command", "command": "foo agent hook claude || true" }] }],
    "Notification":     [{ "hooks": [{ "type": "command", "command": "foo agent hook claude || true" }] }],
    "StopFailure":      [{ "hooks": [{ "type": "command", "command": "foo agent hook claude || true" }] }],
    "Stop":             [{ "hooks": [{ "type": "command", "command": "foo agent hook claude || true" }] }],
    "SessionEnd":       [{ "hooks": [{ "type": "command", "command": "foo agent hook claude || true" }] }]
  }
}
```

`foo agent hook <lo que sea>` sale siempre con código 0, incluso si `food` no está corriendo, el JSON es inválido o el hook está mal escrito. Es a propósito: Claude Code toma el código 2 como orden de **bloquear** la acción (en `PreToolUse` rechaza la herramienta, en `UserPromptSubmit` rechaza el pedido), y el 2 es justo el código de "uso incorrecto" de `foo`.

**Instalá primero un `foo` que tenga `agent`.** Un `foo` viejo contesta "comando desconocido" con código 2, y eso bloquearía cada herramienta. Para no depender de eso, los comandos de arriba terminan en `|| true`, que convierte cualquier falla en 0.

| Evento de Claude | Estado |
|---|---|
| `SessionStart` | `hello` |
| `UserPromptSubmit`, `PostToolUse` | `thinking` |
| `PreToolUse` con Read, Grep, Glob | `reading` |
| `PreToolUse` con Edit, Write, MultiEdit, NotebookEdit | `building` |
| `PreToolUse` con Bash o una herramienta MCP | `running` |
| `PreToolUse` con WebSearch, WebFetch | `browsing` |
| `PreToolUse` con Agent o Task | `delegating` |
| `PreToolUse` con cualquier otra herramienta | `thinking` |
| `SubagentStart` / `SubagentStop` | el agente delega y nace una cría (`thinking`) / la cría se va y el agente vuelve a `thinking` |
| `Notification` de permiso o de pedido de datos, o `PermissionRequest` | `waiting` |
| `Notification` de espera (`idle_prompt`) | `idle` |
| `Stop` | `done` |
| `PostToolUseFailure`, `StopFailure` | `error` |
| `SessionEnd` | borra la sesión |

Lo demás (`PreCompact`, eventos nuevos) no cambia nada.

## OpenCode

Un plugin (`agents/opencode/foo-agent.js`) traduce los eventos de OpenCode 2.x a `foo agent set`. `fooos install` lo deja enlazado solo (el paquete lo trae en `/usr/share/foo/opencode/foo-agent.js`) y, para Claude Code, corre `foo agent install-hooks`. Instalación a mano, tabla de eventos y qué está verificado: [agents/opencode/README.md](../agents/opencode/README.md).

## Skills y Engram

`foo skills` enlaza las skills de foo (las carpetas con un `SKILL.md` de [agents/skills/](../agents/skills/README.md); en el paquete, `/usr/share/foo/skills`) en la carpeta de skills de cada agente. Es un **enlace**, no una copia: al actualizar foo las skills se actualizan solas, y las que se sacan de foo pierden su enlace. Una skill tuya con el mismo nombre no se toca.

```
foo skills                     las skills y dónde las lee cada agente (--json para scripts)
foo skills sync                las enlaza en los agentes que ya se usan
foo skills sync --agent claude-code,codex   en esos (y crea la carpeta si todavía no se abrieron)
```

| Agente | Dónde busca las skills |
|---|---|
| `claude-code` | `~/.claude/skills` |
| `opencode` | `~/.config/opencode/skills` |
| `codex` | `~/.codex/skills` (o `$CODEX_HOME/skills`) |
| `gemini-cli` | `~/.gemini/skills` |

Además se enlazan los **subagentes** de foo (`agents/subagents/*.md`; en el paquete, `/usr/share/foo/subagents`), solo en Claude Code (`~/.claude/agents/`), y `food` corre `foo skills sync` al arrancar para que lo nuevo aparezca solo. La entrada para los agentes es la skill `foo-orquestador`: decide qué skill o subagente usar según lo que se pide ([ADR 0049 de Fu](https://github.com/0x0ar/fu/blob/main/docs/adr/0049-skills-y-subagentes-de-fu.md)).

`fooos install` instala los agentes (los de terminal y los de escritorio por separado en el asistente), instala [Engram](https://github.com/Gentleman-Programming/engram) (la memoria persistente de los agentes, `engram-bin` del AUR), corre `engram setup <agente>` para cada agente de terminal elegido y `foo skills sync` para enlazar las skills. Si algo de eso falla es un aviso y se hace a mano después. Decisiones: [ADR 0048 de Fu](https://github.com/0x0ar/fu/blob/main/docs/adr/0048-agentes-engram-y-skills.md).

