# Atajos de teclado

Los deja `fooos setup` en niri (`compositors/niri/foo-binds.kdl`, [ADR 0005](adr/0005-niri-config-from-this-machine.md)). `Mod` es la tecla Super (la de Windows). `Mod+Shift+/` muestra la lista dentro de niri.

## foo

| Atajo | Qué hace |
|---|---|
| `Mod+Space` | Abre y cierra el lanzador |
| `Ctrl+Mod+Space` | El lanzador para abrir una aplicación **al lado** de la ventana con foco: las dos quedan con la mitad del ancho (`foo launcher toggle --beside`) |
| `Mod+Return` | Abre una terminal |
| `Mod+F` | Abre el navegador por defecto (`foo browser`, el de `xdg-settings get default-web-browser`) |
| `Mod+S` | Abre los ajustes |
| `Mod+R` | Abre el gestor de archivos |
| `Mod+W` | El visor de fondos de pantalla |
| `Mod+Supr` | Apagar, reiniciar, suspender, cerrar sesión |
| `Mod+C` · `Mod+V` · `Mod+X` | Copiar, pegar y cortar en la ventana con foco (`foo edit`): manda `Ctrl+C/V/X` con `wtype`, y en los terminales `Ctrl+Shift+C/V/X` |
| Teclas de volumen, micrófono, brillo y música | `foo volume`, `foo mic`, `foo brightness`, `foo media` (andan con la pantalla bloqueada) |

## Ventanas

| Atajo | Qué hace |
|---|---|
| `Mod+Q` | Cerrar la ventana |
| `Mod+T` | Cambia el modo de la ventana: en mosaico → flotante → pantalla completa → en mosaico (`foo window cycle`) |
| `Mod+Shift+F` | Pantalla completa |
| `Mod+M` | Maximizar hasta los bordes |
| `Mod+Shift+V` | Pasar el foco entre flotantes y el espacio |
| `Mod+[` · `Mod+]` | Apilar con la ventana de al lado (y sacarla) |
| `Mod+,` · `Mod+.` | Meter en la columna / sacar de la columna |

## Moverse

| Atajo | Qué hace |
|---|---|
| `Mod+←/→` · `Mod+H/L` | Columna de la izquierda / derecha (en los extremos se queda) |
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
| `Mod+Shift+C` · `Mod+Ctrl+C` | Centrar la columna / las visibles |
| `Impr` · `Ctrl+Impr` · `Alt+Impr` | Captura (`foo screenshot`): región, pantalla, ventana. Se copia y se guarda en `~/Imágenes/Capturas` ([screenshots.md](screenshots.md)) |
| `Mod+Shift+S` | La barra de capturas del diseño (`foo screenshot`) |
| `Mod+Alt+L` | Bloquear la pantalla (`foo lock`, [lock.md](lock.md)) |
| `Mod+A` | Ir a la terminal del agente que más te necesita (`foo agent focus`, [agents.md](agents.md)) |
| `Super+Alt+S` | Lector de pantalla (Orca) |
| `Mod+Shift+P` | Apagar los monitores |
| `Mod+Shift+E` · `Ctrl+Alt+Supr` | Salir de niri |

`Mod+T` deduce la pantalla completa porque la ventana ocupa el monitor entero (niri no lo informa): una ventana maximizada hasta los bordes en un monitor sin barra cuenta como pantalla completa y el siguiente `Mod+T` la devuelve al mosaico.

Se sacaron de la config por defecto de niri `Mod+D` (fuzzel), `Super+Alt+L` (swaylock) y `waybar`: foo trae su lanzador, su barra y su pantalla de bloqueo (`Mod+Alt+L` es la misma tecla que tenía swaylock).

## Para la UI: `foo keys`

`foo keys --json` da los atajos **de foo** que tiene el compositor, para la página «Atajos» de Ajustes ([ADR 0012](adr/0013-settings-core-data.md)):

```json
[{ "group": "modules", "action": "launcher", "label": "Lanzador de aplicaciones", "combo": "Super + Espacio" },
 { "group": "media", "action": "volume-up", "label": "Subir el volumen", "combo": "Tecla de volumen +" },
 { "group": "screenshots", "action": "screenshot-region", "label": "Captura de una región", "combo": "Impr Pant" }]
```

- **De dónde salen:** en niri, `~/.config/niri/foo-binds.kdl` (el que instaló `fooos`); si no está, el del paquete (`/usr/share/foo/compositors/niri/`) o el del repositorio. En Hyprland, `hyprctl binds -j`. Solo se leen.
- **Cuáles:** los que lanzan un comando `foo …` conocido y las capturas de niri (`screenshot`, `screenshot-screen`, `screenshot-window`). Los de ventanas y espacios no aparecen. Nunca se inventa uno: si no está en el archivo, no sale.
- `group`: `modules`, `screenshots` o `media`. `action`: `launcher`, `launcher-beside`, `browser`, `emoji`, `clipboard`, `terminal`, `files`, `wallpaper`, `settings`, `power-menu`, `lock`, `bar-layout`, `notification-center`, `screenshot-region|screen|window|tool`, `volume-up|down|mute`, `mic-mute`, `brightness-up|down`, `media-play-pause|play|pause|stop|next|previous`.
- `label` y `combo` vienen en el idioma de la interfaz (`Super + Espacio`, `Shift + Impr Pant`). `Mod` de niri se muestra como Super.
- `emoji`, `clipboard`, `bar-layout`, `notification-center`, `lock` y las capturas de foo se reconocen por los comandos que se espera que tengan (`foo launcher toggle emoji|clipboard`, `foo bar style toggle`, `foo notify center`, `foo power lock` o `foo lock`, `foo screenshot region|screen|window|tool`). Desde el ADR 0018 `foo-binds.kdl` usa los de las capturas y `foo lock`; los demás, todavía no. Quien sume uno de esos comandos o atajos revisa la tabla de `crates/foo-compositor/src/keys.rs`.
