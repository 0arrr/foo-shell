# Atajos de teclado

Los deja `fooos setup` en niri (`compositors/niri/foo-binds.kdl`, [ADR 0005](adr/0005-niri-config-from-this-machine.md)). `Mod` es la tecla Super (la de Windows). `Mod+Shift+/` muestra la lista dentro de niri.

## foo

| Atajo | Qué hace |
|---|---|
| `Mod+Space` | Abre y cierra el lanzador |
| `Mod+Return` | Abre una terminal |
| `Mod+H` | Abre los ajustes |
| `Mod+R` | Abre el gestor de archivos |
| `Mod+W` | El visor de fondos de pantalla |
| `Mod+Esc` | Apagar, reiniciar, suspender, cerrar sesión |
| Teclas de volumen, brillo y música | `foo volume`, `foo brightness`, `foo media` (andan con la pantalla bloqueada) |

## Ventanas

| Atajo | Qué hace |
|---|---|
| `Mod+Q` | Cerrar la ventana |
| `Mod+F` · `Mod+Shift+F` | Pantalla completa |
| `Mod+M` | Maximizar hasta los bordes |
| `Mod+T` · `Mod+V` | Flotante / en el espacio |
| `Mod+Shift+V` | Pasar el foco entre flotantes y el espacio |
| `Mod+S` · `Mod+[` · `Mod+]` | Apilar con la ventana de al lado (y sacarla) |
| `Mod+,` · `Mod+.` | Meter en la columna / sacar de la columna |

## Moverse

| Atajo | Qué hace |
|---|---|
| `Mod+←/→` · `Mod+L` | Columna de la izquierda / derecha (en los extremos se queda) |
| `Mod+↑/↓` | Ventana de arriba / abajo y, en el borde, el espacio de arriba / abajo |
| `Mod+J/K` | Ventana de abajo / arriba |
| `Mod+Inicio/Fin` | Primera / última columna |
| `Mod+rueda` | Columnas (←/→) y espacios (↑/↓) |
| `Mod+Ctrl+flechas` · `Mod+Ctrl+H/J/K/L` | Mover la columna o la ventana |
| `Mod+Shift+flechas` · `Mod+Shift+H/J/K/L` | Foco a otro monitor (`+Ctrl`: mover la columna) |

## Espacios de trabajo

| Atajo | Qué hace |
|---|---|
| `Mod+O` | Vista general |
| `Mod+1…9` | Ir al espacio (`+Ctrl`: mover la columna ahí) |
| `Mod+Re Pág/Av Pág` · `Mod+U/I` | Espacio de arriba / abajo (`+Ctrl`: mover la columna; `+Shift`: mover el espacio) |

## Tamaños, capturas y sesión

| Atajo | Qué hace |
|---|---|
| `Mod+-` · `Mod+=` | Columna 10 % más angosta / ancha (`+Shift`: alto de la ventana) |
| `Mod+Shift+R` · `Mod+Ctrl+Shift+R` · `Mod+Ctrl+R` | Anchos y altos prefijados, volver al alto |
| `Mod+Ctrl+F` | Columna al ancho disponible |
| `Mod+C` · `Mod+Ctrl+C` | Centrar la columna / las visibles |
| `Impr` · `Ctrl+Impr` · `Alt+Impr` | Captura: elegir, pantalla, ventana |
| `Super+Alt+S` | Lector de pantalla (Orca) |
| `Mod+Shift+P` | Apagar los monitores |
| `Mod+Shift+E` · `Ctrl+Alt+Supr` | Salir de niri |

Se sacaron de la config por defecto de niri `Mod+D` (fuzzel), `Super+Alt+L` (swaylock) y `waybar`: foo trae su lanzador y su barra.
