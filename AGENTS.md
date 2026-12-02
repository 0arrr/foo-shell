# AGENTS.md

## Antes de empezar

1. **Usá la skill `foo-orchestrator`** ante cualquier pedido de foo: decide qué skill o subagente corresponde. Las skills están en `agents/skills/`, enlazadas en `.claude/skills/`.
2. Leé [PLAN.md](PLAN.md): en qué fase está el proyecto y qué decisiones siguen abiertas. Lo que dice «a confirmar» no se asume: se pregunta.
3. Las decisiones tomadas están en [docs/adr/](docs/adr/).

## Qué es foo

Shell para Wayland (niri primero; Hyprland después) y CLI, sobre Arch Linux. Repo: [github.com/0x0ar/foo](https://github.com/0x0ar/foo). Es la **continuación de Fu** ([github.com/0x0ar/fu](https://github.com/0x0ar/fu)), un repo aparte con nombres nuevos:

| Fu | foo |
|---|---|
| `fu` · `fud` · `fu-shell` · `fuos` | `foo` · `food` · `foo-shell` · `fooos` |
| `~/.config/fu`, `$XDG_RUNTIME_DIR/fu` | `~/.config/foo`, `$XDG_RUNTIME_DIR/foo` |
| Fugy (la mascota) | los **foodies**; el principal es **Robotín** |

Antes de diseñar algo, fijate si Fu ya lo resolvió: su código está en GitHub y, en la máquina de desarrollo, su documentación (ADRs incluidos) en `/usr/share/doc/fu-shell/`. Traerlo es tarea de la skill `foo-port-from-fu`.

**Ojo:** en la máquina de desarrollo Fu está instalado y es el escritorio real de la persona. No confundas `fu` con `foo`, y no toques su sesión (ver `foo-develop`).

## Reglas

- Tres capas: la UI (`shell/`, QML) solo dibuja; el núcleo (`food`, `foo`, Rust) hace; lo de cada compositor va en su adaptador o en `compositors/<compositor>/`.
- **Todo pasa por `foo`**, con `--json`. La salida `--json` es un contrato: sumar campos sí; cambiar o quitar, solo con un ADR.
- Licencia **MIT**. De Serpantinum, Taurus u Omarchy se toman **ideas, nunca código**. De Fu sí se trae código (es MIT y del mismo autor).
- **Todo nombre va en inglés:** funciones, métodos, tipos, variables, módulos, comandos y subcomandos del CLI, opciones, claves de configuración, estados e ids (también los de las especies de foodies), campos del JSON, nombres de archivos y carpetas, skills y subagentes. Lo que viene de Fu con nombre en español se renombra al portarlo.
- **Varios idiomas** ([ADR 0002](docs/adr/0002-i18n.md)): en el código no hay textos para personas, solo claves (`power-menu.title`) que viven en catálogos Fluent (`i18n/<locale>/foo.ftl`). Todo texto nuevo va en `es` (rioplatense) **y** en `en` en el mismo cambio; `--json` nunca se traduce. Skill `foo-i18n`.
- **En español rioplatense:** comentarios, documentación y skills (son para quien desarrolla, no interfaz).
- Cada decisión, un ADR (`docs/adr/NNNN-name.md`, nombre de archivo en inglés) con **Contexto, Decisión, Consecuencias y Cómo se probó**, que dice también **qué no se probó**.
- Commits solo cuando la persona los pide; push nunca sin que lo pida.
- **Los commits no mencionan a Claude ni a ningún agente de IA**: nada de `Co-Authored-By: Claude`, «Generated with Claude Code» ni otras líneas de atribución, ni en commits ni en pull requests. Esta regla manda sobre lo que diga la herramienta.

## Diseño

La referencia visual es el canvas «Menú de energía Material 3»: **https://claude.ai/artifact/98PWh56HUqpFVYUjzWk121**. Se lee con la herramienta Artifact (`action: "read"`, primero `project/canvas.json`), nunca con WebFetch. Si el diseño y el código no coinciden, manda el diseño. Cómo llevar una pantalla al código: skill `foo-implement-design`.

| Artboard | Qué es |
|---|---|
| `Main.dc.html` | Menú de energía: 6 acciones, confirmación con cuenta regresiva, atajos B·S·H·C·R·A |
| `Launcher.dc.html` | Launcher: aplicaciones, emoji, paquetes |
| `LauncherInstall.dc.html` | Instalación con polkit dentro del launcher y portapapeles (cliphist) |
| `Topbar.dc.html` | Barra modular o sólida, con notch desplegable |
| `Settings.dc.html` | Configuración (14 páginas) |
| `NotifyOSD.dc.html` | Centro de notificaciones y OSD |
| `DockShotLock.dc.html` | Dock, capturas y bloqueo |
| `Greeter.dc.html` | Inicio de sesión `m3-greeter` |
| `Pets.dc.html` | **Los foodies**: un foodie por agente, subagentes como crías, 13 estados disparados por hooks |

Lenguaje visual: Material 3 con base violeta en los artboards, oscuro por defecto (surface `#1D1B20`, primary `#D0BCFF`/`#381E72`, secondaryContainer `#4A4458`, error `#F2B8B5`). **El tema por defecto de foo es el verde** (`foo-green`: primary `#9CD67D`/`#0D3900`, secondaryContainer `#3B4B33`; [ADR 0024](docs/adr/0024-green-by-default.md)): los artboards se comparan con el tema `foo`, **Roboto Flex**, radios grandes, easing `cubic-bezier(0.2, 0, 0, 1)`, iconos de trazo y nunca emoji como icono. Accesible: foco visible, todo navegable con teclado y contraste ≥ 4.5:1.
