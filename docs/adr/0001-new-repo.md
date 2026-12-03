# 0001 — foo: repo propio, con nombres propios

- Estado: aceptada
- Fecha: 2026-11-30

## Contexto

Se quiere una shell y un CLI para Arch Linux con núcleo en Rust, UI en Quickshell, instalador con one-liner, agentes de código con engram y skills, y una mascota animada. El proyecto se llama **foo Shell** y está centrado en instalar todo con un comando sobre un Arch recién instalado. La mascota son los **foodies** del artboard «Mascotas de IA — m3-pets».

## Decisión

- **Repo propio** con historia propia.
- **Nombres:** `foo` (CLI), `food` (daemon), `fooos` (instalador), `foo-shell` (UI); rutas `~/.config/foo` y `$XDG_RUNTIME_DIR/foo`; variables `FOO_*`.
- **Mascota:** los foodies. El principal es **Robotín** (especie `robot` del diseño); el resto de las especies las traen los agentes siguientes, y los subagentes son crías.
- **Skills con orquestador:** `foo-orchestrator` es la entrada y deriva a una skill o subagente. Un procedimiento que se repite va a una skill nueva, y `tools/check-skills.sh` exige que el orquestador la nombre.
- Base principal: **Arch Linux** vanilla (CachyOS también sirve).
- **Nombres en inglés, textos en español:** todo nombre (código, comandos, claves, ids, archivos, skills y subagentes) va en inglés; comentarios, documentación y lo que ve la persona, en español rioplatense.

## Consecuencias

- Hasta terminar la fase 0 del [plan](../../PLAN.md), foo no tiene código: solo plan, skills y este ADR.

## Cómo se probó

`tools/check-skills.sh` pasa con las 10 skills y 3 subagentes, y se comprobó en una copia que detecta: un encabezado con claves de más, un `name` distinto de la carpeta, una skill o subagente que el orquestador no nombra, un enlace de `.claude/` que falta y uno roto.

**No se probó:** ninguna skill en uso real (no hay código todavía), ni que `foo skills sync` las enlace en los agentes. Los eventos de hooks de Codex y Gemini CLI no se averiguaron. `shellcheck` no está instalado, así que el script no pasó por él.
