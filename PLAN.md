# foo Shell — plan

> Después de instalar Arch Linux, un comando deja listo el escritorio: niri con tus atajos y reglas de ventanas, los agentes de IA que elijas, engram conectado a todos y los **foodies** (Robotín al frente) reaccionando a lo que hace cada agente.

## Punto de partida

foo es un **repo nuevo** que continúa a **Fu** ([github.com/0x0ar/fu](https://github.com/0x0ar/fu)), instalado hoy en la máquina de desarrollo. Fu ya resuelve la mayor parte:

| Pedido | Qué hay en Fu | Qué falta en foo |
|---|---|---|
| Instalar con un comando, estilo Serpantinum | `get.sh` → compila `fuos` → `fuos setup`; actualizar = volver a correrlo | Portarlo; que `fooos setup` **escriba** la config de niri (hoy solo dice qué agregar); probarlo de verdad |
| Agent first, estilo Omarchy | CLI con `--json`, daemon, skills con orquestador, subagentes | Ya hay skills de foo en `agents/skills/` (ver abajo) |
| Elegir agentes | Claude Code, Codex, Gemini CLI, OpenCode (ADR 0048 de Fu) | Confirmar que `fooos setup` (no solo `install`) lo ofrece |
| engram vinculado | `engram-bin` + `engram setup <agente>` | Probarlo de punta a punta |
| Hooks de la mascota | Fugy (robot `dots-robot`): hooks de Claude Code y plugin de OpenCode, 8 estados | Los **foodies**: 13 estados, crías, uno por agente; hooks de Codex y Gemini CLI |
| Compositor y atajos | `fu.kdl` con los atajos de Fu | La config de **esta máquina** como la de foo |

## Decisiones (tomadas el 2026-11-30)

- **Repo nuevo**, historia propia; lo que se trae de Fu se atribuye con el commit de origen ([ADR 0001](docs/adr/0001-new-repo.md)).
- Nombres: `foo` (CLI), `food` (daemon), `fooos` (instalador), `foo-shell` (UI).
- **Dónde vive:** [github.com/0x0ar/foo](https://github.com/0x0ar/foo). El one-liner se sirve con GitHub Pages en `https://0x0ar.github.io/foo/install.sh` y el repositorio `[foo]` vive en sus Releases.
- El foodie principal es **Robotín**, la especie robot del diseño.
- **Skills con orquestador**, como Fu: todo procedimiento que se repite va a una skill, y `foo-orchestrator` decide cuál usar.
- **Instalar sin compilar** ([ADR 0003](docs/adr/0003-prebuilt-packages.md)): la CI compila y firma los paquetes al publicar una versión, y el one-liner los baja de un repositorio de pacman propio (`[foo]`). En la máquina no se instala `rust`. Actualizar es `pacman -Syu` o `foo update`.
- **Varios idiomas antes que nada** ([ADR 0002](docs/adr/0002-i18n.md)): la UI, los foodies, el CLI, las notificaciones y el instalador, con catálogos Fluent; `es` y `en` completos desde el primer día, y **por ahora solo esos dos**. Sumar otro es seguir `foo-i18n`.

## Estado (2026-11-30)

| Fase | Estado | Qué falta |
|---|---|---|
| 0 · Idiomas y portar Fu | **Hecha** | Revisar las traducciones al inglés (las hizo un modelo, ADR 0004); fuentes de respaldo CJK/árabe; probar un idioma de derecha a izquierda de verdad |
| 1 · One-liner sin compilar | **Armada, sin publicar** | Push del repo; la clave de firma (`tools/make-signing-key.sh`, la corre la persona) y sus secretos en GitHub; activar Pages; etiquetar `v0.1.0`; comprobar que pacman sigue la redirección de `latest/download` |
| 2 · Atajos y reglas de niri | **Hecha** | Probar cada atajo en una sesión real |
| 3 · Los foodies | **Hecha** | Hooks de Codex y Gemini CLI (`foo-add-agent`); probar con un Claude Code de verdad y con OpenCode |
| 4 · Prueba en VM | **Preparada** (`tools/vm-test.sh`) | Necesita la fase 1 publicada y bajar la imagen cloud de Arch (~550 MB) |

Pruebas: 553 en `cargo test --workspace` (catálogos, paridad Rust = QML, modelo de agentes, hooks, instalador, config de niri), más `tools/check-skills.sh` y `tools/check-niri.py`. Capturas y videos en `docs/media/` (offscreen con `tools/foodie-capture.sh`; de verdad, en un niri anidado, con `tools/nested-session.sh`).

## Fases

### 0 · Idiomas y portar Fu (skills `foo-i18n` y `foo-port-from-fu`)
- **Primero, la base de idiomas** (antes de portar nada, para no traducir dos veces):
  - un spike que confirme Fluent en Rust y en QML: cambio de idioma en vivo, plurales difíciles (ruso, polaco), árabe espejado;
  - `i18n/es` e `i18n/en`, el selector de idioma, el pseudo-idioma `en-XA` y las fuentes de respaldo;
  - las pruebas: claves completas y ningún texto suelto.
- Después, núcleo (`crates/`), UI (`shell/`), `compositors/`, `install/` (fooos), `packaging/` y la documentación, renombrados. **Cada texto que se porta pasa a una clave**. Fugy no se porta: lo reemplazan los foodies (fase 3).
- **Migración desde Fu**: `~/.config/fu` → `~/.config/foo` y el `include` de niri. Copia y avisa; nunca borra lo de Fu.
- **Listo cuando:** `cargo test` pasa (pruebas de idiomas incluidas), el paquete `foo-shell` se construye, foo se ve entero en español, en inglés y en `en-XA` sin textos cortados, y en esta máquina se pasa de Fu a foo sin perder la configuración.

### 1 · El one-liner sobre un Arch ya instalado (skill `foo-install`)
- **Antes:** el repo publicado, la clave GPG de foo y el workflow de CI que arma el repositorio `[foo]` (skill `foo-release`). Una primera versión `v0.1.0` de prueba.
- `curl -fsSL https://0x0ar.github.io/foo/install.sh | sh` → `get.sh` (agrega `[foo]` y su clave, `pacman -S foo-shell`) → `fooos setup`, con el asistente para elegir agentes, terminal, shell y apps. **Sin compilar.**
- `fooos setup` **escribe** la config de niri: incluye los archivos de foo, saca las teclas que chocan y guarda copia.
- **Listo cuando:** en una VM con Arch recién instalado, el one-liner deja niri + foo andando después de reiniciar, correrlo de nuevo ofrece actualizar, no se instaló `rust`, y tarda menos de un minuto sin contar los agentes (subagente `foo-vm-test`).

### 2 · Tus atajos y reglas de ventanas (skill `foo-niri-config`)
Se traen de `~/.config/niri/` de esta máquina:
- **De foo** (hoy en `fu.kdl`): `Mod+Space` lanzador · `Mod+Return` terminal · `Mod+H` ajustes · `Mod+R` archivos · `Mod+W` fondos · `Mod+Esc` energía · `Mod+Q` cerrar · `Mod+F` pantalla completa · `Mod+T` flotante · `Mod+S` apilar · flechas y rueda para moverse · volumen, brillo y música.
- **De niri que conservás**: `Mod+O` overview, `Mod+1…9`/`Mod+Ctrl+1…9`, `Mod+Ctrl+flechas`, `Mod+Shift+flechas` (monitores), `Mod+U/I` y `Re Pág/Av Pág`, `Mod+[ ] , .`, `Mod+-/=`, `Mod+V`, `Mod+C`, `Mod+M`, `Print`, `Mod+Shift+E`.
- **Reglas y layout**: esquinas de 12 px, `gaps 4`, foco de 1 px del color del tema, columnas 1/3 · 1/2 · 2/3, Picture-in-Picture de Firefox flotante, WezTerm con su ancho.
- **Se descartan** `waybar`, `Mod+D` fuzzel y `Super+Alt+L` swaylock (restos de la config por defecto de niri).
- **Listo cuando:** `foo-binds.kdl`, `foo-rules.kdl` y `foo-layout.kdl` pasan `niri validate` sin teclas repetidas.

### 3 · Los foodies (skill `foodie-species`)
Referencia: artboard «Mascotas de IA — m3-pets» del [canvas](https://claude.ai/artifact/98PWh56HUqpFVYUjzWk121).
- **Robotín** es el principal: el primer agente lo trae. Los siguientes agentes traen otra especie (Gota, Michi, Búho, Fantasmita, Conejo, Pulpo, Hongo) y **los subagentes son crías**.
- Viven sobre el dock (globo al cambiar de estado, etiqueta al pasar el mouse) y en la barra (mini-foodies + panel de agentes).
- Núcleo: de los 8 estados de Fugy a 13, y `parent` para las crías. UI: un motor de dibujo compartido (portado del diseño) y una especie por archivo.
- Hooks: Claude Code y OpenCode (vienen de Fu, se extienden); **Codex y Gemini CLI nuevos** (skill `foo-add-agent`).
- **Listo cuando:** con Claude Code y un subagente andando se ven Robotín y su cría cambiando de estado en vivo.

### 4 · Prueba de punta a punta (subagente `foo-vm-test`)
- One-liner en una VM con Arch → elegir Claude Code + Codex → reiniciar.
- **Listo cuando** se cumple el hito: niri con tus atajos, los dos agentes con engram (`foo doctor` lo confirma), Robotín reaccionando, y una segunda corrida que no cambia nada.

### Después
El resto del canvas Material 3 en QML (skill `foo-implement-design`): barra con notch, launcher, notificaciones, configuración, greeter. Hyprland en serio. Los pendientes de Fu.

## Skills y subagentes

En `agents/skills/` (entrada: **`foo-orchestrator`**) y `agents/subagents/`. Lo que se automatizó:

| Skill o subagente | Automatiza |
|---|---|
| `foo-orchestrator` | Elegir la skill o el subagente para cada pedido |
| `foo-port-from-fu` | Traer piezas de Fu con todos los renombres, la atribución y la migración |
| `foo-add-agent` | Un agente completo: paquete, `engram setup`, skills y hooks de los foodies |
| `foo-niri-config` | Traer los atajos y reglas de una máquina, sin teclas repetidas y validados |
| `foo-implement-design` | Pasar un artboard del canvas a QML con el tema y datos reales |
| `foodie-species` | Especies, estados y crías de los foodies (con la geometría de Robotín) |
| `foo-i18n` | Textos traducibles, idiomas nuevos, plurales, derecha a izquierda y el pseudo-idioma de prueba |
| `foo-release` | Publicar versiones: paquetes compilados y firmados en CI, repositorio `[foo]` |
| `foo`, `foo-install`, `foo-diagnose`, `foo-develop` | Usar, instalar, diagnosticar y desarrollar (adaptadas de Fu) |
| `foo-verifier` | Formato, clippy, pruebas, skills y `niri validate` |
| `foo-screenshots` | Capturas en un niri anidado, sin tocar la sesión real |
| `foo-vm-test` | La instalación entera en una VM |

`tools/check-skills.sh` revisa que cada skill tenga el formato correcto, su enlace en `.claude/` y su fila en el orquestador.

## A confirmar
2. **Qué hacer con Fu** cuando foo lo reemplace: archivarlo o dejarlo como está.