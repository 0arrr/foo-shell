---
titulo: Primeros pasos
nav: Primeros pasos
orden: 2
resumen: El primer arranque de foo, cómo decirle a tu compositor que lo use, los atajos de teclado y qué mirar si no aparece la barra.
---

# Primeros pasos

Ya instalaste foo ([instalar](install.md)). Esto es lo que sigue.

## 1. Arrancarlo

**Si lo instalaste con `fooos install` y niri:** entrá con tu usuario en la **consola 1** y arranca todo solo: niri, `food` (el daemon) y la barra.

**Si lo instalaste en un sistema que ya tenías** (con `fooos setup` o `makepkg`), foo quedó instalado y sus unidades habilitadas. Se arranca con tu sesión gráfica:

```sh
systemctl --user enable --now food.service foo-shell.service
```

Eso necesita que tu compositor le pase su entorno a `systemd` (`niri-session` y `uwsm` lo hacen). Las unidades se **saltean en silencio**, sin fallar, si no hay una sesión gráfica. Si tu sesión no lo hace, arrancá `food` y después `foo-shell` desde el compositor.

## 2. Decirle a tu compositor que use foo

**niri** — `fooos setup` ya lo dejó configurado: copió `foo-layout.kdl`, `foo-rules.kdl` y `foo-binds.kdl` a `~/.config/niri/` y los incluyó al final de tu `config.kdl`, junto con los colores del tema (`~/.config/foo/export/niri.kdl`). Los atajos tuyos que usaban las mismas teclas que foo quedaron comentados con `// foo:` (niri no deja repetir una tecla), y tu `config.kdl` original está en `config.kdl.foo-backup`. Para volver atrás, copiá esa copia sobre `config.kdl`.

**Hyprland** — `fooos` no toca su configuración: pegá las líneas de `/usr/share/foo/compositors/hyprland/foo.conf` en tu configuración. (Hyprland 0.57 lee su configuración en Lua; el archivo trae también la sintaxis clásica para versiones anteriores, que no se probó.)

**Otro compositor, o ninguno:** foo corre en *modo sin compositor*: no hay espacios de trabajo ni ventanas en la barra, pero sí todo lo demás. Para Umbriel hay un adaptador propio (ver [su decisión](https://github.com/0x0ar/fu/blob/main/docs/adr/0042-adaptador-de-umbriel.md)).

## 3. Los atajos

Los principales (todos están en [la tabla de atajos](../../docs/keybindings.md); dentro de niri, `Mod+Shift+/` los muestra):

| Tecla | Qué hace |
|---|---|
| `Mod+Space` | Abre y cierra el lanzador |
| `Mod+H` | Abre los ajustes |
| `Mod+Return` | Abre un terminal, en una sesión nueva de tmux |
| `Mod+F` | Abre el gestor de archivos |
| `Mod+Ctrl+F` | Abre el navegador |
| `Mod+Q` | Cierra la ventana con foco |
| `Mod+Shift+F` | La ventana a pantalla completa |
| `Mod+S` | En niri, alterna la ventana entre flotante y en mosaico; en Hyprland, cambia el corte horizontal/vertical |
| `Mod+T` | En niri, recorre mosaico → flotante → pantalla completa |
| `Mod+Ctrl+C` · `Mod+Ctrl+O` | Abre Claude Code / OpenCode en un terminal |
| `Mod+←` `Mod+→` | La ventana de la izquierda o de la derecha (en los extremos se queda) |
| `Mod+↑` `Mod+↓` | La ventana de arriba o de abajo y, al llegar al borde, el workspace de arriba o de abajo (en Hyprland, el workspace) |
| `Mod+rueda` ← → | Entre las ventanas del mismo workspace (en los extremos se queda) |
| `Mod+rueda` ↑ ↓ | Entre workspaces |
| `Mod+W` | El visor de fondos de pantalla |
| Teclas de volumen y brillo | Cambian el valor y muestran el cartel (OSD) |
| Teclas de música | Controlan el reproductor que suena |

`Mod` es la tecla de Windows (`Super`) en los dos compositores. Desde una terminal sirve lo mismo para lo que es de foo: `foo launcher toggle`, `foo settings`, `foo terminal`, `foo files`, `foo wallpaper picker`, `foo volume up 5`, `foo media play-pause`.

## 4. Mirar y cambiar cosas

```sh
foo help                    # todos los comandos
foo status                  # compositor, monitor, workspace y ventana enfocados
foo settings                # la ventana de ajustes (con buscador)
foo config                  # toda la configuración (--json para scripts)
foo config set bar.position top
```

La ventana de ajustes ([el escritorio](desktop.md)) es lo más cómodo para empezar: los cambios se ven al instante.

## Si algo no aparece

| Síntoma | Qué mirar |
|---|---|
| No hay barra | `systemctl --user status food foo-shell` y `journalctl --user -u food -u foo-shell -b`. Si el compositor no le pasó el entorno a `systemd`, las unidades no arrancan: probá a mano con `food &` y `foo-shell`. |
| Los íconos de la barra son cuadros | Falta la fuente de símbolos: `sudo pacman -S ttf-nerd-fonts-symbols` (el paquete `foo-shell` la pide). |
| Otro programa ya muestra las notificaciones | Solo uno puede ser el servidor. Cerralo, o apagá lo de foo: `foo config set tray.enabled false`. |
| `foo launcher toggle` no hace nada | Necesita `food` y la barra corriendo. |
| Los videos de fondo no se ven | Falta el soporte de multimedia de Qt: `sudo pacman -S qt6-multimedia-ffmpeg ffmpeg`. |

> Si no ves nada y querés probar sin instalar nada ni tocar tu escritorio de todos los días, mirá [probar foo en la sesión real](../../docs/testing-in-real-session.md): reemplaza un rato a otra shell, **con vuelta atrás**.
