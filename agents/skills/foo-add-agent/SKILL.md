---
name: foo-add-agent
description: Sumar o cambiar un agente de IA en foo Shell (Claude Code, Codex, OpenCode, Gemini CLI u otro): que el instalador fooos lo ofrezca e instale, que engram quede vinculado con engram setup, que las skills de foo se enlacen donde ese agente las lee y que sus hooks muevan a los foodies. Usala para cualquier «agregá el agente X», «los foodies no ven a X» o «engram en X».
---

# Sumar un agente a foo

Un agente está completo cuando tiene **las cuatro piezas**. Ninguna se da por hecha sin probarla.

| Pieza | Dónde vive en el repo | Cómo se prueba |
|---|---|---|
| 1. Instalación | la tabla de agentes de `fooos` (paquete, `any:`/`aur:`, nombre visible) | `fooos setup --dry-run --agents <id>` muestra el paquete |
| 2. engram | el nombre que usa `engram setup <nombre>` | en un `HOME` temporal: `engram setup <nombre>` escribe su MCP |
| 3. Skills | la carpeta de skills del agente (la conoce `foo skills`) | `foo skills sync --agent <id>` con `HOME` temporal deja los enlaces |
| 4. Hooks de los foodies | `foo agent hook <id>` o un plugin en `agents/hooks/<id>/` | un evento falso por la entrada cambia el estado en `foo agent status` |

## Estado conocido (verificalo antes de confiar)

| Agente | Paquete | `engram setup` | Hooks de los foodies |
|---|---|---|---|
| Claude Code | `any:claude-code` (repo en CachyOS, AUR en Arch) | `claude-code` | Hooks en `~/.claude/settings.json` → `foo agent hook claude` (viene de Fu) |
| OpenCode | `opencode` (extra) | `opencode` | Plugin JS en `~/.config/opencode/plugins/` que llama a `foo agent set` (viene de Fu) |
| Codex | `openai-codex-bin` (AUR) | `codex` | **Falta.** Codex tiene hooks (`PreToolUse` como mínimo): ver qué eventos expone hoy |
| Gemini CLI | `gemini-cli` (extra) | `gemini-cli` | **Falta.** Averiguar si tiene hooks; si no, solo `hello`/`bye` desde un wrapper |

Los paquetes los miró Fu (ADR 0048); los eventos de Codex y Gemini CLI, nadie. **Leé la documentación actual del agente** antes de escribir sus hooks.

## Pasos

1. **Averiguar** del agente: paquete en Arch, nombre en `engram setup`, carpeta de skills, y qué eventos expone (hooks, plugins o nada).
2. **Mapear sus eventos a los estados de los foodies** con la tabla de `foodie-species/references/states.md`. Lo que no tenga equivalente queda en `thinking`. Si el agente lanza subagentes, mandá `--parent` para que nazca una cría.
3. **Instalación:** una fila en la tabla de agentes de `fooos`. Si falla, es un aviso, no corta la instalación.
4. **engram:** se corre **después** de instalar el agente (algunos `setup` necesitan su binario).
5. **Hooks:** siempre **se agregan** a la config del agente: nunca se pisan los de la persona ni los de engram. Guardá una copia antes (`.foo-backup`), y que sea idempotente (correrlo dos veces no duplica). El hook sale **siempre con código 0** y con timeout corto: si `food` no corre, el agente sigue como si nada.
6. **Pruebas** con `HOME` temporal: instalar hooks dos veces, eventos falsos → estados, sin `food` → código 0.
7. **Documentá** la fila en esta skill (la tabla de arriba) y en el ADR del agente.
8. Cerrá con **`foo-verifier`**.

## Reglas

- Nunca instales ni configures agentes en la casa real de la persona para probar.
- No toques logins, claves ni tokens del agente.
- Nunca mandes el texto del prompt al estado: `--task` es una etiqueta corta (herramienta o archivo, hasta 80 caracteres).
