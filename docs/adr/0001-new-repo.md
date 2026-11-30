# 0001 — foo: repo nuevo que continúa a Fu

- Estado: aceptada
- Fecha: 2026-11-30

## Contexto

Fu ([github.com/0x0ar/fu](https://github.com/0x0ar/fu)) ya tiene núcleo en Rust, UI en Quickshell, instalador con one-liner, agentes con engram, skills y una mascota (Fugy). Se quiere seguir con otro nombre (**foo Shell**), centrado en instalar todo con un comando sobre un Arch recién instalado, y con otra mascota: los **foodies** del artboard «Mascotas de IA — m3-pets».

## Decisión

- **Repo nuevo** con historia propia, no un renombre de Fu. Lo que se trae de Fu se copia (es MIT y del mismo autor) y se atribuye con el commit de origen (skill `foo-port-from-fu`).
- **Nombres:** `foo` (CLI), `food` (daemon), `fooos` (instalador), `foo-shell` (UI); rutas `~/.config/foo` y `$XDG_RUNTIME_DIR/foo`; variables `FOO_*`.
- **Mascota:** los foodies reemplazan a Fugy. El principal es **Robotín** (especie `robot` del diseño); el resto de las especies las traen los agentes siguientes, y los subagentes son crías.
- **Skills con orquestador**, como en Fu: `foo-orchestrator` es la entrada y deriva a una skill o subagente. Un procedimiento que se repite va a una skill nueva, y `tools/check-skills.sh` exige que el orquestador la nombre.
- Base principal: **Arch Linux** vanilla (Fu arrancó por CachyOS, que sigue sirviendo).
- **Nombres en inglés, textos en español:** todo nombre (código, comandos, claves, ids, archivos, skills y subagentes) va en inglés; comentarios, documentación y lo que ve la persona, en español rioplatense. Fu mezclaba: sus archivos de documentación y ADRs tenían nombres en español, y se renombran al portarlos.

## Consecuencias

- Hasta terminar la fase 0 del [plan](../../PLAN.md), foo no tiene código: solo plan, skills y este ADR.
- Quien hoy usa Fu necesita una migración (`~/.config/fu` → `~/.config/foo`), que copia y no borra.
- Fu y foo no pueden correr a la vez (pelean por la barra, las notificaciones y el polkit).

## Cómo se probó

`tools/check-skills.sh` pasa con las 10 skills y 3 subagentes, y se comprobó en una copia que detecta: un encabezado con claves de más, un `name` distinto de la carpeta, una skill o subagente que el orquestador no nombra, un enlace de `.claude/` que falta y uno roto.

**No se probó:** ninguna skill en uso real (no hay código todavía), ni que `foo skills sync` las enlace en los agentes. Los eventos de hooks de Codex y Gemini CLI no se averiguaron. `shellcheck` no está instalado, así que el script no pasó por él.
