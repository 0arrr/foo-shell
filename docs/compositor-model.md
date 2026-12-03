# Modelo común de compositor

Lo que foo entiende por salida, workspace y ventana, y cómo se traduce desde cada compositor.

## Tipos

### `Output`
| Campo | Significado |
|---|---|
| `name` | Nombre del conector (`DP-1`, `eDP-1`). |
| `focused` | Es el monitor enfocado. |
| `description` | Marca/modelo, si el compositor lo da. |

### `Workspace`
| Campo | Significado |
|---|---|
| `id` | Identificador estable del compositor. Para referencias internas. |
| `idx` | El número que ve el usuario. `0` si no tiene. |
| `name` | Nombre, si el usuario le puso uno. |
| `output` | Monitor donde está. |
| `active` | Es el visible en su monitor. |
| `focused` | Es el activo del monitor enfocado. |
| `windows` | Cantidad de ventanas (derivada de la lista de ventanas). |
| `urgent` | Tiene una ventana pidiendo atención. |

### `Window`
`id`, `title`, `app_id`, `workspace_id`, `focused`, `floating` y `pid` (el proceso dueño de la ventana; niri e Hyprland lo dicen, Umbriel no y queda `null`).

### `Keyboard`
La distribución del teclado; en el `Snapshot`, el campo `keyboard` (un `food` viejo no lo manda).

| Campo | Significado |
|---|---|
| `layouts` | Las distribuciones configuradas, en orden. Niri da nombres largos (`"English (US)"`, `"Spanish"`); Hyprland, los códigos de xkb (`"us"`, `"es"`). Vacía si el compositor no las informa. |
| `current` | Índice de la activa en `layouts`. |
| `name` | Nombre largo de la activa (`"Spanish"`); vacío si no hay. |
| `short` | Código corto para la barra, en mayúsculas (`"ES"`, `"US"`); vacío si no hay. Sale del nombre largo: lo primero entre paréntesis si son dos letras (`English (US)` → `US`), una región conocida (`Portuguese (Brazil)` → `BR`, `Spanish (Latin American)` → `LA`), la lengua (`Spanish` → `ES`, `English (Dvorak)` → `US`) o, si no, las dos primeras letras. |

`foo keyboard` las lista (`--json`: el objeto de arriba) y `foo keyboard next` pasa a la siguiente.

### `DisplayOutput`
Un monitor con su modo, escala, rotación y posición, aparte de `Output` (no va en el `Snapshot` ni en los eventos): lo piden `foo display` y la página «Pantalla» con `Compositor::displays()`, y se cambia con `Compositor::configure_output()`. Campos, comandos y cómo se traduce en cada compositor: [display.md](display.md).

### `Event`
JSON con un campo `event`:

| `event` | Campos | Cuándo |
|---|---|---|
| `workspaces_changed` | `workspaces` | Se crearon, borraron, movieron o renombraron workspaces. Trae la lista completa. |
| `workspace_activated` | `id`, `focused` | Un workspace pasó a ser el visible en su monitor (y si `focused`, también el enfocado). |
| `windows_changed` | `windows` | Lista completa de ventanas. |
| `window_changed` | `window` | Se abrió una ventana o cambió (título, workspace, flotante). |
| `window_closed` | `id` | Se cerró una ventana. |
| `window_focused` | `id` (o `null`) | Cambió la ventana enfocada. |
| `outputs_changed` | `outputs` | Se conectó o desconectó un monitor. |
| `keyboard_layouts_changed` | `keyboard` | Cambiaron las distribuciones del teclado (al conectarse en niri, al recargar la configuración) o, en Hyprland, cualquier cambio de distribución. Trae el `Keyboard` completo. |
| `keyboard_layout_switched` | `current` | Se cambió de distribución (niri): el índice de la nueva en `keyboard.layouts`. |

## Traducción

| Concepto | Niri | Hyprland |
|---|---|---|
| Conexión | `$NIRI_SOCKET`, pedidos JSON por línea | `$XDG_RUNTIME_DIR/hypr/$HYPRLAND_INSTANCE_SIGNATURE/.socket.sock` (pedidos) y `.socket2.sock` (eventos) |
| `Workspace.id` | `id` de niri (u64) | `id` de Hyprland (i64; los nombrados pueden ser negativos) |
| `Workspace.idx` | `idx`: posición dentro de su monitor, empieza en 1 | el número del workspace (`id` si es positivo) |
| `Workspace.windows` | se cuenta desde `Windows` | `windows` de `j/workspaces` |
| `Window.id` | `id` (u64) | `address` hex convertida a u64 |
| `Window.app_id` | `app_id` | `class` |
| `Window.focused` | `is_focused` | `focusHistoryID == 0` |
| `foo focus workspace 3` | `FocusWorkspace { Index: 3 }` en el monitor enfocado | `dispatch workspace 3` |
| `foo focus window <id>` | `FocusWindow { id }` | `dispatch hl.dsp.focus({window="address:0x…"})` (Lua) o `dispatch focuswindow address:0x…` (clásica) |
| Eventos | `EventStream`; manda el estado completo al conectarse | `.socket2.sock`; no manda estado inicial |
| `Keyboard` | pedido `KeyboardLayouts` (`names`, `current_idx`); eventos `KeyboardLayoutsChanged` y `KeyboardLayoutSwitched` | `j/devices`: el teclado `main` (o el primero); `layout` separado por comas, `active_keymap` y, si viene, `active_layout_index` (si no, se busca el código con el mismo nombre corto). Eventos `activelayout` y `configreloaded`: se vuelve a pedir `j/devices` |
| `foo keyboard next` | `{"Action":{"SwitchLayout":{"layout":"Next"}}}` (`niri msg action switch-layout next`) | `switchxkblayout all next` (no es un `dispatch`) |
| `foo display` | pedidos `Outputs` y `FocusedOutput` | `j/monitors all` |
| `foo display set` | `niri msg output <nombre> …` | `keyword monitor <regla completa>` (sintaxis clásica) |

## Diferencias que importan

- **Niri** tiene workspaces dinámicos *por monitor*: siempre hay uno vacío al final, y el `idx` 2 de un monitor no es el mismo workspace que el `idx` 2 de otro. Dentro de cada workspace las ventanas van en columnas que se desplazan; eso no está en el modelo todavía.
- **Hyprland** tiene workspaces numerados *globales*: el 2 es el mismo en cualquier monitor. Los especiales (scratchpads, `special:*`) quedan fuera del modelo por ahora.
- **Estado inicial de eventos:** Niri manda el estado completo al suscribirse; Hyprland no. Los consumidores siempre deben pedir primero un `snapshot` y después aplicar eventos (`Snapshot::apply`). Así funciona igual en los dos.
- **Hyprland** no avisa cuando cambia la cantidad de ventanas de un workspace; por eso el conteo se recalcula a partir de las ventanas.
- **Los workspaces vacíos desaparecen en Hyprland** (verificado en Hyprland 0.57.2, 2026-11-28). Un workspace sin ventanas que deja de ser el visible se destruye: sale de `Workspaces`, y foo lo ve como un `workspaces_changed` con la lista sin él. Ejemplo: se abre `foot` en el workspace 2, se cierra, y el 2 deja de estar en el snapshot en cuanto se cambia a otro. Niri también borra los workspaces vacíos que no están enfocados, pero siempre deja uno vacío al final de cada monitor, y sus ids van creciendo (ver abajo). Consecuencias:
  - La lista de workspaces de Hyprland solo contiene los que tienen ventanas más el visible de cada monitor. Una barra que quiera mostrar "1 2 3 4 5" fijo no puede sacarlo de `Workspaces`: tiene que generar los números ella.
  - Un workspace puede desaparecer sin que se cierre ninguna ventana (basta con cambiar de workspace estando vacío), y `workspace_activated` puede apuntar a un `id` que todavía no estaba en el snapshot. Los consumidores deben tolerarlo.
  - **Decisión:** el modelo sigue reflejando lo que dice cada compositor; ver [ADR 0005 de Fu](https://github.com/0x0ar/fu/blob/main/docs/adr/0005-workspaces-vacios.md) (aceptada).

## Verificado en máquina real

Probado el 2026-11-28 en una VM Arch (QEMU, VGA estándar, renderizado por software) contra **Hyprland 0.57.2**:

- `foo status`, `outputs`, `workspaces`, `windows`, `snapshot` y `events` devuelven el modelo esperado, con `Virtual-1` como monitor.
- Eventos emitidos: `workspace_activated`, `window_changed` (el título pasa de `foot` a `foo@archlinux:~`), `window_focused`, `window_closed` y `workspaces_changed`. Al cerrar la última ventana llega `window_focused` con `id: null`.
- `food` mantiene el snapshot al día al abrir y cerrar ventanas, y los suscriptores reciben los mismos eventos.
- Hyprland repite eventos: `window_changed` y `window_focused` llegan dos veces al abrir una ventana (primero con el título `foot` y luego con el real), y `workspaces_changed` se repite alrededor de cada cambio de workspace. `Compositor::subscribe` los entrega tal cual; **`food` descarta los que no cambian el estado** (2026-11-28: la misma secuencia de prueba bajó de 15 a 10 eventos para los suscriptores). Los consumidores que lean eventos directo del compositor, sin `food`, tienen que tolerar repetidos.
- Los `id` de ventana de Hyprland son direcciones de puntero convertidas a u64 (por ejemplo `94432549773168`). Entran en un número JSON, pero un consumidor que use `f64` o JavaScript debe cuidar la precisión si el valor supera 2^53.

### Enfocar una ventana (`foo focus window <id>`)

Verificado el 2026-11-28 en niri 26.04 y en Hyprland 0.57.2: en los dos, enfocar una ventana de otro workspace cambia a ese workspace, y enfocar la que ya está enfocada no es un error. Niri acepta el pedido aunque la ventana no exista y no hace nada; por eso el adaptador comprueba que exista y devuelve un error de argumento inválido (código 2), igual que Hyprland.

### Niri 26.04 (anidado en el host, 2026-11-28)

Probado con niri corriendo como ventana dentro de la sesión Wayland del host (backend winit, monitor `winit`):

- `foo status`, `outputs`, `workspaces`, `windows`, `snapshot` y `events` devuelven el modelo esperado; `foo focus workspace 1` enfoca el workspace.
- `food` conecta ("conectado a niri"), mantiene el snapshot al abrir y cerrar ventanas, y los suscriptores reciben los eventos (14 en la secuencia de prueba).
- Los `id` de ventana y de workspace de niri son enteros chicos y crecientes (en la prueba, workspaces 2, 3 y 4; el primero no es el 1 porque niri se había reiniciado). No verifiqué si reutiliza el id de un workspace que se cerró, así que un consumidor no debe usar el `id` como posición: para eso está `idx`.
- Un workspace vacío no enfocado desaparece, y siempre queda uno vacío al final. Al abrir una ventana en el último, niri crea otro vacío detrás.
- Al abrir una ventana llegan tres `window_changed` seguidos (título `kitty`, `bash` y el definitivo). No llega un `window_focused` propio: el foco viene dentro de `window_changed` (`focused: true`). Cuando se cierra la ventana enfocada, llega `window_focused` con `id: null`.
- En la VM (renderizado por software) niri arranca pero no tiene monitores; esta prueba sí pasó en el host.

## Pendiente de verificar en máquina real

- Que los nombres de eventos de Hyprland usados (`workspacev2`, `focusedmonv2`, `activewindowv2`, `createworkspacev2`, `destroyworkspacev2`, `moveworkspacev2`, `openwindow`, `closewindow`, `movewindowv2`, `windowtitlev2`, `changefloatingmode`, `monitoradded`, `monitorremoved`) coincidan con la versión instalada.
- **Corregido (2026-11-28):** `foo focus workspace` falló en Hyprland 0.57.2 porque `dispatch` pasó a interpretar Lua y el comando clásico (`dispatch workspace 4`) devolvía `')' expected near '4'`. Ahora `hyprland.rs` envía `dispatch hl.dsp.focus({workspace="4"})` y, si el compositor no lo acepta, prueba la forma clásica. Verificado en la VM con `3`, `id:6` y `name:web`; en la sintaxis Lua el prefijo `id:` crearía un workspace *llamado* `id:N`, por eso `Index` e `Id` mandan el número solo. La lógica de respaldo (Lua primero, clásica si el compositor la rechaza, error si ambas fallan) está cubierta por tests con un socket falso. **Sin verificar contra un Hyprland < 0.57 real**: se asume que responde algo distinto de `ok` al dispatcher `hl.dsp.focus(...)`, que no conoce.
- **Corregido (2026-11-28):** en Hyprland 0.57.2 los workspaces nombrados no traen `id` numérico: ni en `j/workspaces`, `j/monitors` y `j/clients` (solo `address` y `name`, iguales entre sí), ni en los eventos (`workspacev2>>web,web`). Antes el JSON fallaba con `missing field id` y esos eventos se descartaban en silencio. Ahora `hyprland.rs` les asigna un **id sintético**: negativo, estable (hash FNV-1a del nombre) y con valor absoluto entre 2^40 y 2^53, para no chocar con los ids negativos reales ni perder precisión en JavaScript. Su `idx` es `0`. Verificado en la VM con una ventana abierta en `name:web`.
  - Límite conocido: el id sintético sirve para identificar el workspace en el modelo, pero no para enfocarlo. `foo focus workspace id:<sintético>` manda ese número a Hyprland y no encuentra nada; para esos workspaces hay que enfocar por nombre (`name:web`).
- Los campos exactos de `Workspaces`, `Windows` y `Outputs` en la versión de Niri instalada.
- **Teclado** (2026-11-30): en niri 26.04 se verificó la lectura (`KeyboardLayouts` y el `KeyboardLayoutsChanged` que llega al conectarse, con una sola distribución). **Sin probar:** `foo keyboard next` contra un niri o un Hyprland reales (no se cambia la distribución de la sesión de desarrollo), el evento `KeyboardLayoutSwitched` con dos distribuciones, y en Hyprland `j/devices`, el evento `activelayout` y si la versión instalada manda `active_layout_index` (cubiertos con un socket falso y JSON de ejemplo).

## Umbriel

Se detecta con `UMBRIEL_SOCKET` (o `FOO_COMPOSITOR=umbriel`). El adaptador (`umbriel.rs`) usa el comando de Umbriel, no su socket: `umbriel workspaces|windows|outputs --json` para listar, `umbriel subscribe workspaces,windows,outputs` para los eventos (una línea `{"event","data"}` con la lista completa cada vez) y `umbriel msg workspace-switch <nombre|número> [--output <monitor>]` o `window-focus <id>` para actuar. Decisiones: [ADR 0042 de Fu](https://github.com/0x0ar/fu/blob/main/docs/adr/0042-adaptador-de-umbriel.md).

- Los ids de Umbriel son texto (`DP-4:1`, 32 dígitos hexadecimales); el modelo usa números: el `id` del workspace es un hash estable (FNV-1a de 64 bits, positivo) de su texto y el de la ventana, sus primeros 16 dígitos. `idx` es el número que ve el usuario (`index`, dentro de su monitor).
- `name` solo viene si el usuario le puso uno (`named`); los demás se llaman «1», «2»... y salen sin nombre, como en Niri.
- Cada espacio de trabajo vive en un monitor, como en Niri.

## Sin compositor soportado

Si la sesión no es de niri, de Hyprland ni de Umbriel (ni `FOO_COMPOSITOR` dice uno), `food` no se cae: arranca en **modo sin compositor** (`Detached` en `foo-compositor`). El `Snapshot` queda vacío con `compositor: "none"` y no hay eventos, así que no hay espacios de trabajo ni ventanas en la barra ni en el lanzador; todo lo que no depende del compositor anda igual. Los comandos que sí necesitan uno (`foo workspaces`, `foo windows`, `foo workspace focus`...) siguen diciendo que no hay un compositor soportado. Ver [ADR 0029 de Fu](https://github.com/0x0ar/fu/blob/main/docs/adr/0029-modo-sin-compositor.md).
