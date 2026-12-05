<p align="center"><a href="https://0arrr.github.io/foo-shell/"><img src="branding/foo-banner.svg" alt="foo" width="360"></a></p>

<p align="center"><b>Una shell para Wayland, hecha para personas y para agentes de IA.</b></p>

<p align="center">
  <a href="https://0arrr.github.io/foo-shell/">Página y guía</a> ·
  <a href="site/guide/install.md">Instalar</a> ·
  <a href="docs/adr/">Decisiones</a> ·
  <a href="CHANGELOG.md">Cambios</a> ·
  <a href="install/README.md">fooos</a>
</p>

foo es una shell para Wayland (niri primero) sobre Arch Linux: barra, lanzador, notificaciones, calendario, fondos, temas, bloqueo e inicio de sesión. Todo lo que hace la interfaz lo hace también el comando `foo`, siempre con salida `--json`, así que lo maneja igual una persona que un agente. Deja listos el compositor con sus atajos, los agentes de IA que elijas, su memoria con [engram](https://github.com/Gentleman-Programming/engram) y los **foodies**: mascotas animadas que muestran qué está haciendo cada agente.

## Instalar

Sobre un Arch Linux o CachyOS que ya tenés:

```sh
curl -fsSL https://0arrr.github.io/foo-shell/install.sh | sh
```

Instala los paquetes ya compilados y firmados del repositorio `[foo]`; en tu máquina no se compila nada. Pregunta antes de instalar, y con `-- --dry-run` al final solo muestra qué haría.

Para instalar el **sistema completo** desde el live ISO (particiona el disco, instala el sistema y le pone foo) está `fooos install`, el instalador de foo (`install/fooos`): funciona en Arch y CachyOS, `fooos install --dry-run` muestra el plan y `fooos install` abre el asistente. El instalador viejo de CachyOS en bash (foo-installer) quedó archivado. Todas las formas, con sus riesgos, en [Instalar foo](site/guide/install.md).

> **Estado: 0.2.0.** Probado con pruebas automáticas, hojas sin sesión y Quickshell de verdad en un niri aislado. El instalador se probó en una máquina virtual con la ISO de CachyOS: termina con la shell instalada y aparece el inicio de sesión de foo. **Todavía no se vio la sesión de niri en esa VM** (la pantalla quedó negra: sin un dispositivo de gráficos que niri pueda usar) **ni en hardware real**, y falta probar una contraseña real al desbloquear, varios monitores y Hyprland. Lo que falta probar está en cada [ADR](docs/adr/) y en [docs/todo.md](docs/todo.md).

![Ajustes de foo: la página Barra](docs/media/settings/settings-bar.png)

## Qué trae

La interfaz es la de un diseño Material 3 (oscuro y verde por defecto; el violeta del diseño sigue como tema `foo`; Roboto Flex) copiado medida por medida ([ADR 0009](docs/adr/0009-identical-to-design.md)):

- **Barra** con notch, apagable y en cualquier borde de la pantalla: módulos y estilos configurables, calendario con el clima, música, red, Bluetooth, sonido y sistema ([docs/bar.md](docs/bar.md)).
- **Ajustes** con 14 páginas: barra, pantalla y luz nocturna, temas, fondo, dock, red, Bluetooth, sonido, notificaciones, launcher, energía, bloqueo, atajos y el equipo ([docs/settings.md](docs/settings.md)).
- **Launcher**: aplicaciones, emojis, paquetes (instala con polkit sin salir) y el historial del portapapeles ([docs/launcher.md](docs/launcher.md)).
- **Notificaciones** y OSD, **dock**, **capturas**, **pantalla de bloqueo** con inactividad, **menú de energía** e **inicio de sesión** (tema de SDDM que sigue al fondo del escritorio).
- **Foodies**: un foodie por agente de IA que está trabajando, con crías para los subagentes. Hoy se conectan solos Claude Code (hooks) y OpenCode (plugin); Codex y Gemini CLI reciben las skills, pero sus foodies todavía no ([docs/agents.md](docs/agents.md)).
- **Temas** que también pintan GTK, Qt, kitty y foot ([docs/themes.md](docs/themes.md)).
- En **español (rioplatense) e inglés**.

## Para personas y agentes

- **Todo pasa por `foo`**, con `--json`: lo que hace la interfaz se puede hacer desde la terminal o desde un agente. La salida `--json` es un contrato: se pueden sumar campos, nunca quitarlos ni cambiarlos sin una decisión escrita.
- **Tres capas separadas**: la interfaz (`shell/`, QML) solo dibuja; el núcleo (`crates/`, Rust) hace; lo de cada compositor vive en su adaptador.
- El repo trae **skills** para que un agente sepa instalar, usar, diagnosticar y desarrollar foo. Leé [AGENTS.md](AGENTS.md); la entrada es **`foo-orchestrator`**.

## Programas

| Nombre | Qué es |
|---|---|
| `foo` | El CLI (todo con `--json`) |
| `food` | El daemon: estado en memoria y socket en `$XDG_RUNTIME_DIR/foo/food.sock` |
| `foo-shell` | La UI en Quickshell |
| `fooos` | El instalador sobre un Arch existente (`fooos setup`) y el del live ISO (`fooos install`) |

## El logo

La palabra `foo` y la manito son los del instalador. Salen de los mismos píxeles: `python3 tools/make-logo.py` regenera `branding/*.svg` y las imágenes de la página ([ADR 0038](docs/adr/0038-rebrand-logo-and-site.md)).

## Más

- **Página del proyecto y guía:** <https://0arrr.github.io/foo-shell/>
- **Decisiones:** [docs/adr/](docs/adr/) · **Plan:** [PLAN.md](PLAN.md) · **Cambios:** [CHANGELOG.md](CHANGELOG.md)
- **Publicar una versión:** [docs/release.md](docs/release.md)
- La instalación en una línea toma la idea de Serpantinum y lo de pensar primero en agentes, la de Omarchy (solo las ideas: foo es MIT).

## Licencia

MIT. Ver [LICENSE](LICENSE).
