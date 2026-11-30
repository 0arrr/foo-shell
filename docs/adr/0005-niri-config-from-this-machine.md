# 0005 — La config de niri de foo: tres archivos, con los atajos de la máquina de desarrollo

- Estado: aceptada
- Fecha: 2026-11-30

## Contexto

El plan pide que foo deje niri con los atajos y reglas de ventanas que usa la persona en su máquina. Fu traía `fu.kdl` (sus atajos) más `fu-windows.kdl` y `fu-power.kdl` sueltos, y el instalador solo decía qué agregar a mano. La config por defecto de niri trae casi las mismas teclas que foo, y niri no arranca con una tecla repetida.

## Decisión

- Tres archivos en `compositors/niri/`, incluidos **al final** de `~/.config/niri/config.kdl` y en este orden: `foo-layout.kdl` (layout, anillo de foco, `hotkey-overlay`, ruta de capturas), `foo-rules.kdl` (`prefer-no-csd` y reglas de ventanas) y `foo-binds.kdl` (todos los atajos). Después va `~/.config/foo/export/niri.kdl` (colores y radio del tema, generado).
- **Los atajos** son los de la máquina de desarrollo (`~/.config/niri/config.kdl` + `fu.kdl`): los de la shell (`Mod+Space` lanzador, `Mod+Return` terminal, `Mod+H` ajustes, `Mod+R` archivos, `Mod+W` fondos, `Mod+Esc` energía, volumen, brillo y música) y los de niri que conserva (overview, workspaces, columnas, monitores, tamaños, capturas, J/K/L…). 119 teclas.
- **Se descartan** `spawn-at-startup "waybar"`, `Mod+D` (fuzzel) y `Super+Alt+L` (swaylock): foo trae barra, lanzador y (más adelante) bloqueo.
- **Reglas:** esquinas de 12 px con `clip-to-geometry`, WezTerm con su ancho, el Picture-in-Picture de Firefox flotando y los gestores de contraseñas fuera de las capturas.
- **Layout:** `gaps 4`, columnas de 1/3, 1/2 y 2/3 (por defecto 1/2), anillo de foco de 1 px (el color lo pone el tema), sin borde.
- **`fooos setup` escribe la config** (antes solo avisaba): copia los tres archivos a `~/.config/niri/`, comenta en `config.kdl` los atajos (también los de varias líneas) cuyas teclas define `foo-binds.kdl`, el `waybar` y los `include` viejos de foo y de Fu, agrega los `include` y guarda una copia (`config.kdl.foo-backup`). Si no hay `config.kdl`, parte de la config por defecto de niri. `fooos install` hace lo mismo para el usuario nuevo. Las dos usan el módulo `niri` de fooos (`install/fooos/src/niri.rs`). `tools/check-niri.py` hace lo mismo sobre la config por defecto de niri y la valida.
- **Los títulos de la lista de atajos** (`hotkey-overlay-title`) van en inglés: la lista de niri no se traduce y estos archivos son estáticos.
- `foo.kdl`, `foo-windows.kdl` y `foo-power.kdl` (de Fu) se borraron cuando `fooos setup` y `fooos install` pasaron a usar los tres archivos nuevos. Un `config.kdl` que todavía los incluya queda con esos `include` comentados.

## Consecuencias

- Quien ya tiene atajos propios en esas teclas los pierde (comentados, no borrados) al instalar; la copia de `config.kdl` permite volver.
- Una tecla nueva en `foo-binds.kdl` es un cambio para quien actualiza: va con su migración.

## Cómo se probó

- `tools/check-niri.py`: 119 teclas sin repetir entre los tres archivos; `niri validate` (niri 26.04) de los archivos solos; y de la config por defecto de niri con 116 atajos comentados más los `include`: válida.
- Lo mismo sobre la config real de la máquina (sin sus `include` de Fu): 97 atajos comentados, válida.
- Las pruebas de `fooos` (`cargo test -p fooos`): `niri::merge` sobre la config por defecto de niri de la máquina con el `foo-binds.kdl` del repositorio, sin teclas repetidas, y `niri validate` del resultado con los tres archivos y un archivo de colores como el de `foo theme export` (en una carpeta temporal; se saltea si no está niri). `fooos setup` y `fooos install` con el ejecutor de mentira: copia, `include`, idempotencia y avisos.

**No se probó:** `fooos setup` de verdad sobre una casa real; en una sesión de niri real (anidada o en VM) que cada atajo haga lo que dice; la migración de una máquina con Fu (`include "fu.kdl"`) a foo.
