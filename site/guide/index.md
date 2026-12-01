---
titulo: foo
nav: Inicio
orden: 0
resumen: foo es una shell para escritorios Wayland, modular y pensada para que la manejen personas y agentes de IA. Instructivo de instalación y uso.
---

<div class="hero" markdown="1">

# foo <small>福</small>

<p class="lead">Una shell para escritorios Wayland: barra, lanzador, notificaciones, calendario, fondos y temas. Modular, y pensada para que la manejen tanto <strong>personas</strong> como <strong>agentes de IA</strong>.</p>

<div class="botones">
<a class="boton" href="install.md">Instalar foo</a>
<a class="boton sec" href="first-steps.md">Primeros pasos</a>
<a class="boton sec" href="https://github.com/0x0ar/foo">Código en GitHub ↗</a>
</div>

</div>

El nombre viene de los leones de foo, los guardianes de la cultura oriental. Este instructivo junta lo que hay que saber para **instalarlo, usarlo, configurarlo y entender por qué está hecho así**.

> **Estado:** en desarrollo, usable en Arch Linux y derivadas (CachyOS incluido). El núcleo está probado contra niri, Hyprland y Umbriel; el instalador, con las ISO oficiales de Arch y de CachyOS en una máquina virtual. Lo que **no** se probó con hardware o programas reales está dicho con todas las letras en [Qué falta](../../docs/todo.md).

## Por dónde empezar

<div class="tarjetas" markdown="1">

<div class="tarjeta"><a class="todo" href="install.md">
<h3>Instalar</h3>
<p>Tres caminos: sobre un Arch o CachyOS que ya tenés, un pendrive de instalación, o el sistema completo en un disco.</p>
</a></div>

<div class="tarjeta"><a class="todo" href="first-steps.md">
<h3>Primeros pasos</h3>
<p>El primer arranque, los atajos de teclado y qué hacer si no ves la barra.</p>
</a></div>

<div class="tarjeta"><a class="todo" href="desktop.md">
<h3>El escritorio</h3>
<p>Barra, ajustes, lanzador, notificaciones, bandeja y emojis.</p>
</a></div>

<div class="tarjeta"><a class="todo" href="wallpapers-and-themes.md">
<h3>Fondos y temas</h3>
<p>Un fondo por monitor, GIF y video, colores automáticos y tipografía.</p>
</a></div>

<div class="tarjeta"><a class="todo" href="calendar-and-resources.md">
<h3>Calendario y recursos</h3>
<p>Eventos con avisos, archivos <code>.ics</code>, CPU, memoria y temperatura.</p>
</a></div>

<div class="tarjeta"><a class="todo" href="sound-network-music.md">
<h3>Sonido, red y música</h3>
<p>Volumen, brillo, Wi-Fi, Bluetooth y el control de música.</p>
</a></div>

<div class="tarjeta"><a class="todo" href="cli-and-agents.md">
<h3>La terminal y los agentes</h3>
<p>Todo lo que hace la UI se hace con <code>foo</code>, y siempre con salida JSON.</p>
</a></div>

<div class="tarjeta"><a class="todo" href="security.md">
<h3>Seguridad</h3>
<p>Qué decisiones se tomaron para que instalar y usar foo no cueste un susto.</p>
</a></div>

</div>

## Las ideas de fondo

foo tiene tres capas, siempre separadas:

| Capa | Qué es | Qué hace |
|---|---|---|
| **UI** | `shell/`, QML con Quickshell | Solo **dibuja**. Nunca habla directo con un compositor: le pide todo a `food`. |
| **Núcleo** | `crates/`, Rust: `food` (el daemon) y `foo` (la terminal) | Lee y cambia el estado del sistema, guarda la configuración y sirve a la UI. |
| **Adaptadores** | `crates/foo-compositor/` | El único lugar con código específico de un compositor (niri, Hyprland, Umbriel). |

De ahí salen las reglas que lo hacen distinto:

- **Todo pasa por `foo`.** Si algo existe en la UI, existe como comando, con salida `--json`. Por eso un agente de IA (o un script) puede manejar el escritorio igual que vos.
- **La salida JSON es un contrato:** se pueden agregar campos, nunca quitarlos o cambiarlos sin una decisión escrita.
- **foo no pisa la configuración de tu compositor.** En niri suma sus archivos al final de tu `config.kdl` y comenta (no borra) lo que choca, con una copia del original; en Hyprland te da un fragmento para pegar.
- **Nada de una distro en el núcleo.** Lo específico de Arch vive en `packaging/` e `install/`.
- **Cada decisión importante tiene su ADR**, con lo que se probó y lo que no: están todas en [Decisiones](../../docs/adr/index.md).

## Lo que vas a encontrar acá

- **El instructivo** (el menú de la izquierda): de cero a un escritorio andando, y cómo usar cada parte.
- **La [referencia](../../docs/index.md)**: la documentación técnica del repositorio, página por página.
- **Las [decisiones de arquitectura](../../docs/adr/index.md)**: el porqué de cada cosa.
- **[Qué falta](../../docs/todo.md)**: lo pendiente y lo que todavía no se probó en la vida real.
