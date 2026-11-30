# foo Shell

Shell para Wayland (niri primero) pensada para personas y agentes de IA. Se instala con un comando sobre un Arch Linux recién instalado y deja listos el compositor con sus atajos, los agentes de IA que elijas, su memoria con [engram](https://github.com/Gentleman-Programming/engram) y los **foodies**: mascotas animadas que muestran qué está haciendo cada agente.

- **Continuación de [Fu](https://github.com/0x0ar/fu)**: se porta su código (Rust + Quickshell/QML) a este repo con nombres nuevos.
- **Agent first**, como Omarchy: todo lo que hace la UI existe en el CLI `foo --json`, y el repo trae skills para que un agente sepa instalarlo, usarlo y desarrollarlo.
- **Instalación en una línea**, como Serpantinum (solo la idea: foo es MIT).

**Código:** <https://github.com/0x0ar/foo> · **Instalar** (cuando exista la primera versión): `curl -fsSL https://0x0ar.github.io/foo/install.sh | sh`

> Estado: **recién empezado**. Todavía no hay código; el plan está en [PLAN.md](PLAN.md).

## Programas

| Nombre | Qué es |
|---|---|
| `foo` | El CLI (todo con `--json`) |
| `food` | El daemon: estado en memoria y socket en `$XDG_RUNTIME_DIR/foo/food.sock` |
| `foo-shell` | La UI en Quickshell |
| `fooos` | El instalador (`fooos setup` en un Arch existente, `fooos install` desde el live ISO) |

## Para agentes

Leé [AGENTS.md](AGENTS.md). Las skills están en [agents/skills/](agents/skills/) y la entrada es **`foo-orchestrator`**.

## Licencia

MIT. Ver [LICENSE](LICENSE).
