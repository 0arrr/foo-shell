# agents/skills

Skills de foo para agentes de IA. Cada carpeta con un `SKILL.md` se enlaza en los agentes con `foo skills sync` (Claude Code, OpenCode, Codex y Gemini CLI). Dentro de este repo, Claude Code las encuentra por los enlaces de `.claude/skills/`.

**La entrada es `foo-orchestrator`**: mira el pedido y elige la skill o el subagente.

| Skill | Para qué |
|---|---|
| `foo-orchestrator` | La entrada: clasifica el pedido y lo deriva |
| `foo` | Usar y personalizar foo con su CLI |
| `foo-install` | Instalar o actualizar (one-liner, `fooos`) |
| `foo-release` | Publicar una versión: paquetes firmados en el repositorio de pacman `[foo]`, sin compilar al instalar |
| `foo-ship-change` | Cerrar un cambio: commit, push, versión y etiqueta nuevas, paquete compilado e instalado en la máquina |
| `foo-diagnose` | Cuando algo de foo no anda |
| `foo-add-agent` | Un agente de IA completo: instalación, engram, skills y hooks |
| `foo-niri-config` | Atajos, reglas de ventanas y layout de niri (también traerlos de una máquina) |
| `foo-implement-design` | Llevar una pantalla del canvas Material 3 a QML |
| `foodie-species` | Los foodies: Robotín, especies nuevas, estados, crías |
| `foo-i18n` | Idiomas: textos traducibles, idiomas nuevos, plurales, derecha a izquierda |
| `foo-develop` | Cualquier otro cambio de código, ADRs y cómo crear skills nuevas |

Subagentes (en [`../subagents/`](../subagents), enlazados en `.claude/agents/`):

| Subagente | Para qué |
|---|---|
| `foo-verifier` | Formato, clippy, pruebas, skills, `niri validate` |
| `foo-screenshots` | Capturas en un niri anidado y aislado |
| `foo-vm-test` | La instalación de punta a punta en una VM con Arch |

Una skill nueva: ver «Skills nuevas» en [`foo-develop`](foo-develop/SKILL.md). `tools/check-skills.sh` revisa el formato, los enlaces y que el orquestador las nombre a todas.
