# compositors

La configuración que foo deja en cada compositor. La de niri la escriben `fooos setup` y `fooos install` ([ADR 0005](../docs/adr/0005-niri-config-from-this-machine.md)); la de Hyprland es un fragmento para pegar a mano.

| Archivo | Para qué |
|---|---|
| `niri/foo-layout.kdl` | El layout: separación de 4 px, columnas de 1/3, 1/2 y 2/3 (por defecto 1/2), **una sola ventana en una workspace centrada en el medio**, anillo de foco de 1 px sin borde, `hotkey-overlay` y la ruta de las capturas. |
| `niri/system-config.kdl` | La config de niri para quien no tiene una propia: el paquete la instala en `/etc/niri/config.kdl` y solo incluye los tres archivos de foo (sin la lista de atajos al iniciar). [ADR 0022](../docs/adr/0022-niri-system-config.md). Como no puede incluir los colores de cada persona, `food` crea `~/.config/niri/config.kdl` (la misma más los colores) cuando no hay una ([ADR 0026](../docs/adr/0026-food-creates-the-niri-config.md)). |
| `niri/foo-rules.kdl` | `prefer-no-csd` (ventanas sin la barra de título de las aplicaciones) y las reglas de ventanas: esquinas de 12 px, WezTerm con su ancho, el Picture-in-Picture de Firefox flotando y los gestores de contraseñas fuera de las capturas. |
| `niri/foo-binds.kdl` | Todos los atajos (la tabla está en [docs/keybindings.md](../docs/keybindings.md)): los de la shell (`Mod+Space` lanzador, `Mod+Return` terminal en tmux, `Mod+H` ajustes, `Mod+F` archivos, `Mod+Ctrl+F` navegador, `Mod+W` fondos, `Mod+Supr` energía, `Mod+S` flotante, `Mod+T` modo de la ventana, `Mod+C/V/X` copiar, pegar y cortar, `Mod+Ctrl+C/O` Claude Code y OpenCode, `Mod+Ctrl+P` paquetes; volumen, brillo y música llaman a `foo`, con el OSD) y los de niri que se conservan. Probado con niri 26.04. |
| `hyprland/foo.conf` | Los mismos atajos de la shell con `Super`, y las teclas de volumen, brillo y música llaman a `foo` (con el OSD). Los de ventanas y workspaces van con `hyprctl dispatch` y **no se probaron**. Hyprland 0.57 lee su config como Lua (probado con 0.57.2); el archivo trae también la sintaxis clásica para versiones anteriores, sin probar. |

## niri

`fooos setup` copia los tres archivos a `~/.config/niri/` y los incluye **al final** de `config.kdl`, en ese orden, seguidos de `~/.config/foo/export/niri.kdl` (los colores del tema). Si no hay `config.kdl`, parte del de niri por defecto (`/usr/share/doc/niri/default-config.kdl`). En `config.kdl`:

- comenta con `// foo:` los atajos cuyas teclas define `foo-binds.kdl` (niri no arranca con una tecla repetida), también los de varias líneas;
- comenta `spawn-at-startup "waybar"` (foo trae su barra) y los `include` viejos (`foo.kdl`, `foo-windows.kdl`, `foo-power.kdl`);
- guarda el original en `config.kdl.foo-backup` (la primera vez). Correrlo de nuevo no cambia nada.

`fooos install` hace lo mismo sobre la config por defecto de niri, para el usuario nuevo. `tools/check-niri.py` lo comprueba y lo valida con `niri validate` sin tocar la config de la máquina.

`~/.config/foo/export/niri.kdl` **no está en este repositorio: lo genera `foo`** (`foo theme export`) con los colores del tema o del fondo de pantalla: el color del anillo de foco y el radio de las esquinas (`theme.radius`, 12 px por defecto). Va **al final**, con la ruta completa (niri no expande `~`), para que pise lo de arriba:

```kdl
include "/home/tu-usuario/.config/foo/export/niri.kdl"
```

Los atajos no se cambian a mano en `~/.config/niri/foo-binds.kdl`: una actualización lo pisa. Para eso está la skill `foo-niri-config`.

El atajo del lanzador ejecuta `foo launcher toggle`, que necesita `food` y la UI corriendo. Las teclas de volumen y brillo ejecutan `foo volume` y `foo brightness`, que andan sin `food`; con `food` y la UI aparece además el OSD.
