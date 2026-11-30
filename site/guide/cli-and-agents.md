---
titulo: La terminal y los agentes
nav: Terminal y agentes
orden: 7
resumen: Todo lo que hace la interfaz de foo se hace con el comando foo, con salida JSON; y cómo foo muestra en qué anda un agente de código.
---

# La terminal y los agentes

La regla más importante de foo: **todo lo que existe en la interfaz existe como un comando de `foo`**, y todos aceptan `--json`. La interfaz solo dibuja; las órdenes las ejecuta el mismo CLI. Por eso una persona, un script o un agente de IA manejan el escritorio exactamente igual.

```sh
foo help                      # la lista completa de comandos
foo windows --json            # las ventanas, para un script
foo snapshot                  # el estado completo (siempre JSON)
foo events                    # los eventos del compositor, normalizados, un JSON por línea
foo focus workspace 3         # enfoca el workspace 3 (también id:17 o name:web)
foo focus window 42           # enfoca una ventana (el id sale de `foo windows`)
```

## Convenciones

| | |
|---|---|
| `--json` / `-j` (o `FOO_JSON=1`) | Salida JSON. **Es un contrato:** se pueden agregar campos, nunca quitarlos ni cambiarlos sin una decisión escrita. |
| **Idempotentes** | Repetir un comando no es un error cuando se puede: enfocar dos veces el mismo workspace está bien. |
| **Códigos de salida** | `0` bien · `1` error · `2` uso incorrecto · `3` no hay un compositor soportado |
| `FOO_COMPOSITOR=niri\|hyprland\|umbriel` | Fuerza el compositor en vez de detectarlo |

Lo que necesita al daemon (`food`) lo dice la ayuda: `launcher toggle`, `notify`, `settings` y `wallpaper picker` hablan con la interfaz; `volume`, `brightness`, `media`, `calendar` o `config` andan solos.

El protocolo de `food` (un socket Unix con mensajes JSON) está descrito en la [referencia del protocolo](../../docs/protocolo-food.md).

## Los foodies y los agentes de código

Los **foodies** son mascotas animadas que muestran **en qué anda cada agente de código**: uno por agente (el principal es **Robotín**), con las crías de sus subagentes al lado. Se paran sobre el dock, en una esquina de la pantalla, y en miniatura en la barra, que abre el panel de agentes. Funcionan con Claude Code y OpenCode.

```sh
foo agent set building --agent claude --session abc --task "Editar main.rs"
foo agent status                       # el estado global y las sesiones (--json para scripts)
foo agent clear --agent claude         # borra una sesión, las de un agente o todas
foo agent install-hooks                # agrega los hooks de los foodies a la configuración de Claude Code
```

Hay 13 estados (`hello`, `idle`, `thinking`, `reading`, `building`, `running`, `browsing`, `delegating`, `waiting`, `done`, `error`, `sleeping` y `bye`). Con los hooks instalados, Claude Code les avisa solo de cada paso (`foo agent hook claude` traduce lo que manda el hook). **Los hooks de foo siempre terminan con código 0**: Claude Code toma el código 2 como una orden de *bloquear* la acción, y un fallo de la mascota no debería frenar tu trabajo.

```sh
foo config set foodies.corner top-left     # la esquina del dock
foo config set foodies.size 128            # el tamaño (48 a 160 px)
foo config set foodies.bar false           # sin mini-foodies en la barra
```

Todo, en [agentes de código](../../docs/agents.md).

> En preparación: un servidor MCP para que los agentes manejen foo con herramientas propias en vez de comandos.

## Un ejemplo: manejar foo desde un script

```sh
# ¿Qué ventanas hay abiertas, y cuál tiene el foco?
foo windows --json | jq -r '.[] | "\(.id)\t\(.app_id)\t\(.title)"'

# Subí el volumen solo si no está en silencio
[ "$(foo volume --json | jq .muted)" = "false" ] && foo volume up 5

# Los próximos eventos del calendario, como datos
foo calendar events --json | jq -r '.events[] | "\(.date) \(.time // "todo el día")  \(.title)"'
```
