# 0030 — Los atajos por defecto, la terminal en tmux e ir al agente adentro de tmux

- Estado: aceptada
- Fecha: 2026-12-02
- Reemplaza las teclas del [ADR 0025](0025-personal-keybindings.md); sus comandos (`foo window cycle`, `foo browser`, `foo edit`, `--beside`) siguen.

## Contexto

La persona pidió que estos sean los atajos con los que viene foo al instalarse (`Mod` = Super):

| Atajo | Qué hace |
|---|---|
| `Mod+Space` | Lanzador |
| `Mod+H` | Ajustes |
| `Mod+Return` | kitty en una sesión de tmux |
| `Mod+W` | Fondos |
| `Mod+F` | Gestor de archivos |
| `Mod+Supr` | Menú de energía |
| `Mod+S` | Mosaico ↔ flotante |
| `Mod+C` · `Mod+V` · `Mod+X` | Copiar, pegar, cortar |
| `Mod+Ctrl+C` | Claude |
| `Mod+Ctrl+O` | OpenCode |
| `Mod+Ctrl+F` | Navegador |
| `Mod+Ctrl+P` | Lanzador con foco en paquetes |

Tres cosas no existían: abrir la terminal dentro de tmux, abrir un programa en una terminal desde un atajo, y encontrar un agente que corre adentro de tmux. Esto último importa porque «ir al agente» ([ADR 0028](0028-go-to-the-agent.md)) seguía la cadena de procesos del agente hasta una ventana, y adentro de tmux esa cadena termina en el servidor de tmux, que no tiene ventana. Con `Mod+Return` en tmux, casi todos los agentes abiertos desde la terminal quedaban sin encontrar.

Cuando se le preguntó, la persona eligió:
- que «Claude» sea Claude Code en una terminal, como OpenCode, y no la app de escritorio;
- una sesión de tmux nueva por cada terminal, y no todas enganchadas a la misma;
- resolver «ir al agente» con tmux en este mismo cambio.

## Decisión

- **`foo terminal [--tmux] [-- PROGRAMA [ARGUMENTOS…]]`.** Con `--tmux` la terminal (la de `launcher.terminal`, `$TERMINAL` o la primera que haya) corre `tmux new-session`. Si tmux no está instalado, abre una terminal común en vez de fallar. Con `-- programa` corre ese programa en vez de la shell, dentro de tmux si se pidió `--tmux`. Si el programa no está instalado, sale con un error y no abre una terminal que se cierra al toque. La lógica está en `foo_apps::launch::terminal_argv`.
- **Los atajos** de `compositors/niri/foo-binds.kdl` son los de la tabla. `Mod+Ctrl+C` corre `foo terminal -- claude` y `Mod+Ctrl+O` corre `foo terminal -- opencode`, sin tmux, para que se vea al toque qué agente se abrió. `Mod+Ctrl+P` corre `foo launcher toggle packages`. `Mod+S` es `toggle-window-floating` de niri. Se quedan los que no chocan: `Mod+T` (modo de la ventana), `Ctrl+Mod+Space` (abrir al lado), `Mod+A` (ir al agente) y `Mod+Alt+L` (bloquear).
- **Lo que se pisaba se reubica:**
  - `Mod+R` vuelve a ser el de niri (`switch-preset-column-width`), porque los archivos pasan a `Mod+F`.
  - `Mod+Ctrl+F` (columna al ancho disponible) pasa a `Mod+Ctrl+Shift+F`.
  - `Mod+Ctrl+C` (centrar las columnas visibles) pasa a `Mod+Ctrl+Shift+C`.
  - `Mod+H` deja de ser la columna de la izquierda: queda `Mod+←`.
  - Ninguna tecla de niri queda repetida: `tools/check-niri.py` cuenta 135 teclas.
- **Ir al agente adentro de tmux**, sin cambiar `food` ni el JSON. Si ningún proceso de la cadena del agente es dueño de una ventana, `foo agent focus` hace esto:
  1. Le pregunta al servidor por defecto de tmux por sus paneles (`list-panes -a`, con el proceso de cada uno) y sus clientes (`list-clients`).
  2. Busca el panel cuyo proceso está en la cadena del agente.
  3. Entre los clientes enganchados a esa sesión, toma el primero cuya cadena de procesos (`/proc`) llega a una ventana: es la terminal que muestra la sesión.
  4. Le pide a tmux que muestre ese panel (`select-window` y `select-pane`) y enfoca la ventana.
- `foo keys` suma las acciones `launcher-packages`, `agent-claude` y `agent-opencode`. Son campos nuevos del contrato `--json` y no cambia ninguno.
- **Paquetes:**
  - `fooos` suma `tmux` a lo recomendado, en `setup` y como opción del asistente.
  - El paquete lo suma a `optdepends`, junto con `claude-code` y `opencode`.

## Consecuencias

- Cada `Mod+Return` deja una sesión de tmux que sigue viva si se cierra la ventana: hay que salir con `exit` o recuperarla con `tmux attach`. Con muchas ventanas cerradas sin salir, quedan sesiones colgadas.
- Adentro de tmux, `Mod+C`/`Mod+V` siguen mandando `Ctrl+Shift+C/V` a kitty, que copia y pega con su portapapeles, no con el de tmux.
- `Mod+Ctrl+C` necesita el paquete `claude-code` (está en el repositorio `cachyos`). Sin él, el atajo no hace nada visible; `foo terminal` sale con «claude no está instalado».
- «Ir al agente» encuentra agentes en tmux solo con el servidor por defecto (sin `-L` ni `-S`) y solo si alguna terminal tiene enganchada esa sesión. screen, zellij y SSH siguen sin andar.
- Quien instaló con `fooos setup` tiene una copia de `foo-binds.kdl`: los atajos nuevos le llegan al volver a correrlo (está en el CHANGELOG).
- Hyprland no cambia.

## Cómo se probó

- `cargo test --workspace`. Pruebas nuevas:
  - la línea de comando de la terminal con y sin tmux, con un programa y con tmux no instalado;
  - que un programa que no está dé `NotFound`;
  - las opciones de `foo terminal`;
  - leer las salidas de tmux, con nombres de sesión con espacios;
  - elegir la terminal que muestra la sesión de tmux del agente: el cliente de otra sesión no cuenta, una sesión sin cliente no da ventana, un agente fuera de tmux no se confunde con un panel, y la ventana directa gana sobre tmux;
  - `foo keys` con el archivo del repositorio: `Super + H`, `Super + F`, `Super + Ctrl + F/P/C/O` y `Super + A`.
- `tools/check-niri.py`: 135 teclas sin repetir y `niri validate` de los archivos solos, de la config de sistema y de la config por defecto de niri con foo.
- `foo keys` con el `foo-binds.kdl` del repositorio lista las trece acciones de foo con sus teclas nuevas.
- En un **niri 26.04 anidado y aislado**, con `launcher.terminal` en kitty:
  - `foo terminal --tmux` sin tmux en el `PATH` abrió una kitty con bash;
  - `foo terminal -- opencode` abrió una kitty con `opencode` como hijo;
  - `foo terminal -- claude`, sin Claude Code instalado, salió con 1 y el mensaje, sin abrir ninguna ventana.
- **No se probó:**
  - nada con tmux de verdad: no está instalado en la máquina de desarrollo, y desde la sesión de prueba no se podía instalar;
  - los atajos apretados de verdad;
  - `Mod+Ctrl+C` con Claude Code instalado;
  - `Mod+C`/`Mod+V` adentro de tmux;
  - varios monitores y Hyprland.
