---
titulo: Desarrollar y probar
nav: Desarrollar y probar
orden: 10
resumen: Cómo está organizado el repositorio de foo, cómo compilarlo y probarlo, cómo se probó el instalador en máquinas virtuales, y cómo se genera esta página.
---

# Desarrollar y probar

## El repositorio

```
crates/
  foo-compositor/   modelo común + adaptadores (niri, Hyprland, Umbriel)
  foo-config/       la configuración (~/.config/foo/config.json)
  foo-system/       audio, red, Bluetooth, batería, brillo, calendario y recursos
  foo-apps/         aplicaciones (.desktop), búsqueda, emojis y paquetes
  foo-notify/       el servidor de notificaciones
  foo-agent/        el estado de los agentes de código (los foodies)
  foo-cli/          el binario `foo`
  food/             el daemon `food`
shell/             la interfaz, en Quickshell (QML)
install/fooos/      el instalador
packaging/         el paquete de Arch y las unidades de systemd
compositors/       fragmentos de configuración para cada compositor
themes/            temas de colores
docs/              la documentación y las decisiones (docs/adr)
site/              esta página
```

## Las reglas

Están en [`AGENTS.md`](https://github.com/0x0ar/foo/blob/main/AGENTS.md) (la guía para personas y agentes que trabajan en foo):

- **Todo pasa por `foo`:** si existe en la interfaz, existe como comando con `--json`.
- **La salida JSON es un contrato:** agregar campos está bien; cambiarlos o quitarlos exige una decisión escrita.
- **Nada específico de un compositor fuera de su adaptador**, y **nada específico de una distro en el núcleo** (eso va en `install/` y `packaging/`).
- **Comentarios y documentación en español; identificadores en inglés.**
- **Una decisión de fondo, un ADR nuevo**, que incluya cómo se probó y qué quedó sin probar.

## Compilar y probar

```sh
cargo build
cargo test
cargo fmt --all
cargo clippy --all-targets -- -D warnings
```

La interfaz se prueba corriéndola: con el compositor que tengas, o sin instalar nada con [probar foo en la sesión real](../../docs/testing-in-real-session.md) (reemplaza un rato a otra shell, con vuelta atrás). Para probar una copia de desarrollo de la interfaz sin instalarla:

```sh
FOO_SHELL_DIR=~/proyectos/foo/shell foo-shell
```

## Cómo se prueba

El criterio del proyecto es **probar contra la cosa real y decir lo que no se pudo probar**. En la práctica:

- **Pruebas unitarias con herramientas de mentira.** Los módulos que hablan con el sistema (`pacman`, `ddcutil`, `ffmpeg`, `matugen`, `/proc`, `hwmon`, MPRIS...) se prueban contra programas y árboles de archivos simulados, para cubrir lo raro (fallos, archivos rotos, nombres con caracteres extraños) sin tocar la máquina.
- **Compositores reales.** El núcleo se valida contra niri y Hyprland de verdad (una máquina virtual con Hyprland y un niri anidado), con mouse y teclado reales inyectados.
- **El instalador, con las ISO oficiales.** `fooos install` se probó arrancando las ISO de Arch y de CachyOS en **QEMU con UEFI y KVM**, sobre un disco virtual: instala, apaga, arranca **desde el disco** y se entra al sistema por la consola serie para comprobar usuario, `sudoers`, red, kernel, repositorios y la sesión de foo. La prueba real encontró dos fallos que ninguna prueba con herramientas de mentira podía ver (un bucle infinito en el arranque de niri y un archivo que nadie leía). Todo está contado en el [ADR 0039 de Fu](https://github.com/0x0ar/fu/blob/main/docs/adr/0039-fuos-install.md).
- **Guardias contra la deriva.** Pruebas que fallan si la interfaz y el núcleo se desincronizan: por ejemplo, que todo ajuste con nombre esté en el buscador, o que los módulos de la barra de la UI coincidan con los de la configuración.

Lo que **no** se pudo probar queda escrito en [qué falta](../../docs/todo.md) y al final de cada ADR.

## Agregar un compositor

1. Crear `crates/foo-compositor/src/<nombre>.rs` que implemente `Compositor`.
2. Agregar la variante en `Kind` y la detección en `detect()`.
3. Tests de parseo con respuestas reales del compositor (copiadas como JSON).
4. Documentar las diferencias en [el modelo de compositor](../../docs/compositor-model.md).

## Generar esta página

La página es HTML estático generado desde el propio repositorio (este instructivo, la carpeta `docs/` y los ADR), sin dependencias en el navegador:

```sh
python3 -m venv .venv && .venv/bin/pip install -r site/requirements.txt
.venv/bin/python site/build.py --check     # escribe _site/ y falla si hay un enlace roto
```

Un flujo de GitHub Actions la reconstruye y la publica cada vez que cambia algo de `docs/`, `site/` o los README (y se puede lanzar a mano desde la pestaña Actions). Si hay un enlace roto, la publicación se frena. Por qué así: [ADR 0043 de Fu](https://github.com/0x0ar/fu/blob/main/docs/adr/0043-pagina-del-proyecto.md).
