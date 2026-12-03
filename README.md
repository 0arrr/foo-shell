<p align="center"><a href="https://oarvyn.github.io/foo-shell/"><img src="branding/foo-banner.svg" alt="foo" width="360"></a></p>

<h1 align="center">foo Shell</h1>

Shell para Wayland (niri primero) pensada para personas y agentes de IA, sobre Arch Linux. Se instala con un comando y deja listos el compositor con sus atajos, los agentes de IA que elijas, su memoria con [engram](https://github.com/Gentleman-Programming/engram) y los **foodies**: mascotas animadas que muestran qué está haciendo cada agente.

```sh
curl -fsSL https://oarvyn.github.io/foo-shell/install.sh | sh
```

Instala los paquetes ya compilados y firmados del repositorio `[foo]`; en tu máquina no se compila nada. Otras formas (sobre un Arch que ya tenés, un pendrive, el sistema completo): [Instalar foo](site/guide/install.md).

> **Estado: v0.1.1.** Todo está probado con pruebas automáticas, hojas sin sesión y Quickshell de verdad en un niri aislado, pero **todavía no en una instalación real de punta a punta**: el comando de una línea en una máquina limpia, una contraseña real al desbloquear o al iniciar sesión, varios monitores y Hyprland. Lo que falta probar está en cada [ADR](docs/adr/) y en [docs/todo.md](docs/todo.md).

![Ajustes de foo: la página Barra](docs/media/settings/settings-bar.png)

## Qué trae

La interfaz es la de un diseño Material 3 (oscuro y verde por defecto; el violeta del diseño sigue como tema `foo`; Roboto Flex) copiado medida por medida ([ADR 0009](docs/adr/0009-identical-to-design.md)):

- **Barra** con notch: módulos y estilos configurables, calendario con el clima, música, red, Bluetooth, sonido y sistema ([docs/bar.md](docs/bar.md)).
- **Ajustes** con 14 páginas: barra, pantalla y luz nocturna, temas, fondo, dock, red, Bluetooth, sonido, notificaciones, launcher, energía, bloqueo, atajos y el equipo ([docs/settings.md](docs/settings.md)).
- **Launcher**: aplicaciones, emojis, paquetes (instala con polkit sin salir) y el historial del portapapeles ([docs/launcher.md](docs/launcher.md)).
- **Notificaciones** y OSD, **dock**, **capturas**, **pantalla de bloqueo** con inactividad, **menú de energía** e **inicio de sesión** (tema de SDDM).
- **Foodies**: un foodie por agente de IA que está trabajando, con crías para los subagentes. Hoy se conectan solos Claude Code (hooks) y OpenCode (plugin); Codex y Gemini CLI reciben las skills, pero sus foodies todavía no ([docs/agents.md](docs/agents.md)).
- **Temas** que también pintan GTK, Qt, kitty y foot ([docs/themes.md](docs/themes.md)).
- En **español (rioplatense) e inglés**.

## Para personas y agentes

- **Todo pasa por `foo`**, con `--json`: lo que hace la UI se puede hacer desde la terminal o desde un agente.
- El repo trae **skills** para que un agente sepa instalar, usar, diagnosticar y desarrollar foo. Leé [AGENTS.md](AGENTS.md); la entrada es **`foo-orchestrator`**.

## Programas

| Nombre | Qué es |
|---|---|
| `foo` | El CLI (todo con `--json`) |
| `food` | El daemon: estado en memoria y socket en `$XDG_RUNTIME_DIR/foo/food.sock` |
| `foo-shell` | La UI en Quickshell |
| `fooos` | El instalador (`fooos setup` en un Arch existente, `fooos install` desde el live ISO) |

## Más

- **Página del proyecto y guía:** <https://oarvyn.github.io/foo-shell/>
- **Decisiones:** [docs/adr/](docs/adr/) · **Plan:** [PLAN.md](PLAN.md) · **Cambios:** [CHANGELOG.md](CHANGELOG.md)
- **Publicar una versión:** [docs/release.md](docs/release.md)
- La instalación en una línea toma la idea de Serpantinum y lo de pensar primero en agentes, la de Omarchy (solo las ideas: foo es MIT).

## Licencia

MIT. Ver [LICENSE](LICENSE).
