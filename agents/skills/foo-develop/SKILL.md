---
name: foo-develop
description: Trabajar en el código del repositorio de foo (Rust del núcleo y de fooos, QML de la UI, fragmentos de compositores, ADRs y documentación) cuando no hay una skill más específica; y crear skills nuevas de foo. Reglas del proyecto, comandos, cómo probar sin tocar la sesión real de la persona y lecciones aprendidas. Usala para cambiar foo, no para usarlo.
---

# Desarrollar foo

Leé `AGENTS.md` y los ADRs de `docs/adr/` que toquen el tema antes de cambiar algo de fondo. Si existe una skill específica para la tarea (el orquestador la nombra), seguí esa: estas reglas valen igual.

## Comandos

```sh
cargo fmt --all
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
tools/check-skills.sh            # formato de las skills y que el orquestador las nombre a todas
niri validate -c <archivo>       # después de tocar cualquier .kdl
```

Al terminar, el subagente **`foo-verifier`** corre todo y dice qué falló.

## Probar sin tocar la sesión real

- La persona usa niri y **foo** de verdad en la máquina de desarrollo. Nada de lo que hagas puede cambiar su escritorio.
- Lo que escribe en la casa (`foo theme export`, `foo skills sync`, `engram setup`, hooks): con `HOME` y `XDG_CONFIG_HOME` temporales.
- Para ver la UI: un niri anidado y aislado → subagente **`foo-screenshots`**.
- El instalador: con el `Runner` de mentira y, de punta a punta, en una VM → subagente **`foo-vm-test`**.
- Lecciones que costaron caro: [references/lessons.md](references/lessons.md). Leelas antes de tocar el instalador o niri.

## ADRs

`docs/adr/NNNN-nombre.md` con **Contexto, Decisión, Consecuencias y Cómo se probó** (que dice también qué **no** se probó). Uno por decisión. Actualizá la documentación que corresponda y PLAN.md si avanza una fase.

## Skills nuevas

Cuando un tipo de pedido se repite o un procedimiento tiene pasos que es fácil olvidar, va a una skill:

1. Carpeta `agents/skills/<name>/` con `SKILL.md`. El nombre **en inglés**, en minúsculas, con números y `-`, igual a la carpeta, y empieza con `foo-` (o `foodie-` si es de los foodies). Por ejemplo, `foo-add-agent`, nunca `foo-sumar-agente`.
2. Encabezado con **solo** `name` y `description`. La descripción dice qué hace, **cuándo** usarla, y nombra a foo.
3. Cuerpo corto y accionable; lo largo va en `references/`, los scripts en `scripts/`.
4. Enlace para Claude Code: `ln -s ../../agents/skills/<name> .claude/skills/<name>`.
5. **Sumala a la tabla de `foo-orchestrator`.**
6. `tools/check-skills.sh` tiene que pasar.

Un subagente nuevo es igual, en `agents/subagents/<name>.md` (encabezado con `name`, `description` y `tools`), enlazado en `.claude/agents/`.

## Commits

Solo cuando la persona los pide. **Sin ninguna referencia a Claude ni a agentes de IA**: nada de `Co-Authored-By`, «Generated with Claude Code» ni parecidos, en commits ni en pull requests (ver AGENTS.md). Push nunca sin que lo pida. **Excepción permanente:** `foo-ship-change` (commit, push, etiqueta, paquete e instalación al terminar un cambio), que la persona autorizó de antemano.
