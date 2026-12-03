# Plugin de OpenCode

`foo-agent.js` les cuenta a los foodies lo que hace OpenCode: traduce sus eventos a `foo agent set ...` (ver [docs/agents.md](../../docs/agents.md)). Si `foo` o `food` no están, no pasa nada: ni rompe ni frena a OpenCode.

Está hecho para **OpenCode 2.x** (el que llama a `setup(ctx)`). Se probó contra la 2.4.2.

## Instalar

Hace falta un `foo` con el comando `agent` en el `PATH` (o `FOO_BIN` apuntando a él). Después, copiá o enlazá el archivo en la carpeta de plugins de OpenCode:

```sh
cp agents/opencode/foo-agent.js ~/.config/opencode/plugins/
```

Ojo: OpenCode vigila esa carpeta y recarga los plugins solo, así que las sesiones que ya estén abiertas lo toman al instante.

## Qué reporta

| Qué pasa en OpenCode | Estado |
|---|---|
| Pedido del usuario (`session.inbox.enqueued`), o `session.execution.started` | `thinking` |
| Herramienta `read`, `grep`, `glob`, `list`, `webfetch`, `websearch`, `codesearch` | `searching` |
| Herramienta `edit`, `write`, `patch`, `multiedit`, `apply_patch` | `coding` |
| Herramienta `bash` | `building` |
| Cualquier otra herramienta (subagentes, MCP, todos), o terminar una herramienta | `thinking` |
| `permission.asked` | `permission` |
| `permission.replied` | `thinking` |
| `session.execution.succeeded` | `success` |
| `session.execution.failed` | `error` |
| `session.execution.interrupted` | `idle` |
| `session.deleted`, o cerrar OpenCode | borra la sesión |

De lo que pasa solo se usa el nombre de la herramienta y, si es un archivo, su nombre sin carpetas. Nunca el texto del pedido ni los comandos.

## Qué está verificado y qué no

- **Verificado con una sesión real (OpenCode 2.4.2, 2026-11-28):** el plugin carga, y los eventos `session.inbox.enqueued`, `session.execution.started` y `session.execution.succeeded` llegan con `sessionID`; el foodie pasó por `thinking` y `success` con una sesión `opencode/<id>` y la sesión se borró al cerrar. Las herramientas llegan por `session.tool.*` (con `name`) y por `tool.hook`. Una carrera (el cierre a pocos milisegundos de un aviso) dejaba una sesión colgada; se corrigió cancelando los avisos en vuelo al cerrar.
- **Sin verificar a mano:** los nombres exactos de las herramientas en cada estado (`searching`, `coding`, `building`) con una sesión que use cada una, y `permission.asked`.

## Comprobarlo en una sesión real

```sh
FOO_AGENT_DEBUG=1 opencode
```

Ojo: `opencode run` (y la interfaz) usan por defecto el **servicio en segundo plano**, que no hereda tus variables de entorno. Para depurar con `FOO_AGENT_DEBUG`, agregá `--standalone` (por ejemplo `FOO_AGENT_DEBUG=1 opencode run --standalone "…"`).

Con eso el plugin anota, en `$XDG_RUNTIME_DIR/foo/opencode-events.log`, el tipo de cada evento y los **nombres** de sus campos (sin contenido). Si un evento llega sin `sessionID`, ahí se ve, y se ajusta `sessionOf()`.
