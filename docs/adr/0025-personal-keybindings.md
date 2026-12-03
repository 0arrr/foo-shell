# 0025 — Los atajos de la persona: modo de ventana, navegador, copiar y pegar, abrir al lado

- Estado: aceptada; las teclas, reemplazadas por el [ADR 0030](0030-default-keybindings-and-tmux.md) (los comandos siguen)
- Fecha: 2026-12-01

## Contexto

La persona pidió que foo instale los atajos que usa (con `Mod` = Super):

| Atajo | Qué hace |
|---|---|
| `Mod+Space` | Lanzador |
| `Mod+Return` | Terminal |
| `Mod+Supr` | Menú de energía |
| `Mod+W` | Fondos de pantalla |
| `Mod+T` | Cambiar el modo de la ventana: en mosaico, flotante, pantalla completa |
| `Mod+F` | Navegador |
| `Ctrl+Mod+Space` | Elegir una aplicación en el lanzador y abrirla al lado de la ventana con foco |
| `Mod+C` · `Mod+V` · `Mod+X` | Copiar, pegar, cortar |
| `Mod+S` | Ajustes |

Varios pisaban atajos que ya traía foo (`Mod+H` ajustes, `Mod+Esc` energía, `Mod+F` pantalla completa, `Mod+T` y `Mod+V` flotante, `Mod+S` apilar, `Mod+C` centrar). niri no tiene una acción que recorra modos de ventana, ni una para copiar o pegar en la aplicación, ni una forma de abrir una aplicación con un ancho dado.

## Decisión

Lo que eligió la persona entre las opciones que se le ofrecieron:

- **`Mod+T` recorre los modos** en mosaico → flotante → pantalla completa → en mosaico: `foo window cycle`, un método nuevo del trait `Compositor` (`cycle_window_mode`). En niri usa `MoveWindowToFloating`, `MoveWindowToTiling` y `FullscreenWindow` con el id de la ventana. **niri no informa si una ventana está en pantalla completa**: se deduce de que su mosaico mide lo mismo que el monitor con foco (tamaño lógico).
- **`Ctrl+Mod+Space` abre una aplicación al lado, mitad y mitad**: `foo launcher toggle --beside` abre el lanzador marcado (`food` reenvía `beside` a la UI), y la aplicación que se elija se lanza con `foo launch <id> --beside`. Ese comando anota las ventanas que hay, lanza la aplicación, espera hasta 10 s a que aparezca una ventana nueva y les pone a las dos el 50 % del ancho con `SetWindowWidth` (método `place_beside`). niri ya abre la ventana nueva en una columna a la derecha de la que tiene foco.
- **`Mod+C/V/X` mandan `Ctrl+C/V/X` a la aplicación con `wtype`** (`foo edit copy|paste|cut`); si la ventana con foco es un terminal conocido (por su `app_id`), mandan `Ctrl+Shift+C/V/X`, para que `Mod+C` no interrumpa el programa.
- **`Mod+F` abre el navegador por defecto** (`foo browser`): el `.desktop` de `xdg-settings get default-web-browser` o, si no dice nada, el que abre `https` según `xdg-mime`.
- **Los atajos pisados se reubican y se liberan**: centrar la columna pasa a `Mod+Shift+C`; apilar queda en `Mod+[`/`Mod+]`; flotante y pantalla completa los hace `Mod+T` (y `Mod+Shift+F` sigue siendo pantalla completa); `Mod+H` pasa a ser la columna de la izquierda, como `Mod+L` la de la derecha; `Mod+Esc` queda libre y vuelve a ser el de niri (`toggle-keyboard-shortcuts-inhibit`).
- `foo keys` suma las acciones `launcher-beside` y `browser` (campos nuevos del contrato `--json`, no cambia ninguno).

Hyprland no cambia: no implementa `cycle_window_mode` ni `place_beside` (contesta que no se puede) y su `foo.conf` sigue con sus atajos.

## Consecuencias

- Quien instaló con `fooos setup` tiene una **copia** de `foo-binds.kdl` en `~/.config/niri/`: los atajos nuevos le llegan al volver a correr `fooos setup`. No hay migración automática porque `foo update` (que correría `migrations/`) todavía no existe; el aviso está en el CHANGELOG.
- `Mod+T` sobre una ventana maximizada hasta los bordes en un monitor sin barra la toma por pantalla completa y la devuelve al mosaico.
- `wtype` pasa a ser necesario para copiar y pegar con los atajos (ya lo era para pegar emojis; `fooos setup` lo instala).
- `tools/check-niri.py` no reconocía los atajos con un `hotkey-overlay-title` con espacios, así que no revisaba si esas teclas se repetían. Se corrigió la expresión: ahora cuenta 130 teclas en vez de 116.

## Cómo se probó

- `cargo fmt`, `cargo clippy -D warnings` y `cargo test --workspace` (pruebas nuevas: el modo de una ventana leído de un `FocusedWindow` de niri 26.04, los pedidos del ciclo y de «al lado», los argumentos de `wtype`, los terminales, `foo keys` con el archivo del repositorio y los usos del CLI).
- `tools/check-niri.py`: 130 teclas sin repetir, `niri validate` de los archivos solos, de la config de sistema y de la config por defecto de niri con foo.
- En un **niri 26.04 anidado y aislado** (HOME, `XDG_RUNTIME_DIR` y config propios) con kitty: tres `foo window cycle` dieron flotante, pantalla completa (el mosaico pasó a medir el monitor) y en mosaico; con la primera ventana al 33 %, `foo launch kitty --beside` abrió la segunda en la columna de al lado y dejó las dos con el mismo ancho (951 px de 1914).
- **No se probó:** los atajos apretados de verdad (en particular, si la aplicación recibe `Ctrl+C` limpio mientras `Super` sigue apretado al usar `Mod+C`); `foo edit` contra una aplicación real; el lanzador de la UI abierto con `Ctrl+Mod+Space` eligiendo una aplicación (solo el comando `foo launch --beside`); `foo browser` con un navegador real (en esta máquina `xdg-settings` da `zen.desktop`); varios monitores; una aplicación que tarda más de 10 s en abrir su ventana o que abre una ventana que no es la suya (se acomoda la primera ventana nueva que aparezca).
