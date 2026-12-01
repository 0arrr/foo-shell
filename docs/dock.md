# El dock

Una barra de íconos abajo y al centro de cada monitor, como el artboard «Dock, capturas y bloqueo» del canvas de diseño. Decisión: [ADR 0018](adr/0018-dock-screenshots-lock.md).

- Primero las aplicaciones **fijadas** (`dock.pinned`), en orden; después una línea y las **abiertas** que no están fijadas (`dock.running`), en el orden en que se abrieron.
- Debajo de cada ícono, un puntito si tiene ventanas abiertas: ancho si tiene varias y del color primario si una de ellas es la enfocada.
- Al pasar el mouse el ícono sube y crece (180 ms, la curva del diseño) y arriba aparece su nombre con cuántas ventanas tiene.
- **Clic:** si no está abierta, se abre (`foo launch <id>`); si está abierta, se enfoca su ventana (`foo focus window <id>`); si ya estaba enfocada y tiene varias, pasa a la siguiente.
- **Clic derecho:** un menú de Material 3 con «Fijar en el dock» o «Quitar del dock» (`foo dock pin|unpin <id>`) y, si está abierta, «Nueva ventana» (`foo launch <id>`). Se cierra al elegir, con otro clic en el dock o cuando el mouse se va. En el launcher, el clic derecho en una aplicación tiene el mismo «Fijar en el dock».
- Si el tema de íconos no tiene el de la aplicación, se dibuja su inicial sobre un cuadrado de `secondaryContainer` (lo que muestra el diseño).

## Configuración

Se cambia en Ajustes › Dock o con `foo config set` ([config.md](config.md)):

| Clave | Qué hace |
|---|---|
| `dock.enabled` | Mostrarlo |
| `dock.autohide` | Se esconde hacia abajo; vuelve al llevar el mouse al borde de abajo (una franja de 4 px) y se va 0,4 s después de sacarlo |
| `dock.exclusive` | Reserva su lugar (las ventanas no lo tapan). Con `autohide` no reserva |
| `dock.running` | Mostrar las abiertas que no están fijadas |
| `dock.size` | El lado de los íconos (32 a 72; 48 en el diseño). Lo demás (radios, puntito, separación) sigue igual |
| `dock.pinned` | Las fijadas |

## CLI

```sh
foo dock                 # los íconos, como los dibuja la UI (* = fijada, entre paréntesis las ventanas)
foo dock --json          # [{ id, name, icon, pinned, launchable, windows, focused }]
foo dock pin firefox     # fija (por id del .desktop o por nombre)
foo dock unpin firefox
```

`foo dock` le pregunta a `food` (pedido `dock`, [food-protocol.md](food-protocol.md)), que tiene en memoria las aplicaciones y las ventanas.

## Qué ventana es de qué aplicación

Por el `app_id` de la ventana (`class` en Hyprland), sin distinguir mayúsculas, contra: el id del `.desktop` (`kitty`), su última parte (`org.mozilla.firefox` → `firefox`), el nombre (`Firefox`) y el programa de `Exec=`. Una ventana que no coincide con ninguno aparece con su `app_id` como nombre y como ícono. `StartupWMClass` todavía no se mira.

## Cómo se prueba

- `tools/dock-lock-sheet.sh <carpeta>`: el dock en qml6 offscreen con los datos de ejemplo del artboard (normal, mouse encima, escondido y con íconos de 64).
- Comparación con el artboard: `docs/media/dock-lock/cmp-dock*.png` (arriba el artboard, abajo foo).
