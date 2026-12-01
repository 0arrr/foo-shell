# Pantalla y luz nocturna

Lo que necesita la página «Pantalla» de Ajustes: la distribución de los monitores, el modo, la escala y la rotación de cada uno, el aviso «¿Mantener esta configuración?» y la luz nocturna. La UI solo dibuja: todo pasa por `foo display` y `foo night`. Decisiones: [ADR 0012](adr/0012-display-settings-and-night-light.md).

## `foo display`

```sh
foo display [--json]                                  # monitores y luz nocturna
foo display set <monitor> enabled on|off
foo display set <monitor> scale 1.25                  # o 125%  (0.5 a 4)
foo display set <monitor> mode 2560x1440@143.981      # o 2560x1440 (el actual, el preferido o el de más Hz)
foo display set <monitor> transform 90                # normal 90 180 270 flipped flipped-90 flipped-180 flipped-270
foo display set <monitor> position 1920 0             # coordenadas lógicas; también 1920,0
foo display revert                                    # vuelve a como estaba antes del último set
foo display keep                                      # confirma (descarta lo guardado para revert)
```

Los cambios son **temporales**, como los de `niri msg output`: duran hasta que el compositor recarga su configuración o se reinicia. Antes de cada `set` se guarda cómo estaban todos los monitores en `$XDG_RUNTIME_DIR/foo/display-revert.json`; `revert` lo aplica (primero enciende, después modo, escala, rotación y posición, y al final apaga, así nunca queda la sesión sin pantalla) y lo borra. Nunca se apaga el último monitor encendido (error, código 2). Un monitor apagado primero se enciende: los demás ajustes, después.

El flujo de la UI: `set` → aviso de 15 s → `keep` si se confirma, `revert` si no.

### JSON de `foo display --json`

```json
{
  "compositor": "niri",
  "outputs": [
    {
      "name": "DP-1", "make": "Dell Inc.", "model": "DELL S2721DGF", "description": "Dell Inc. DELL S2721DGF",
      "enabled": true, "x": 0, "y": 0, "width": 2048, "height": 1152,
      "refresh": 143.981, "scale": 1.25, "transform": "normal",
      "primary": true, "focused": true,
      "modes": [
        { "width": 2560, "height": 1440, "refresh": 59.951, "preferred": true, "current": false },
        { "width": 2560, "height": 1440, "refresh": 143.981, "preferred": false, "current": true }
      ]
    }
  ],
  "night": {
    "available": true, "tool": "wlsunset", "enabled": false, "temperature": 4500, "auto": false,
    "latitude": -34.6, "longitude": -58.4, "location_source": "weather"
  }
}
```

| Campo | Significado |
|---|---|
| `compositor` | `niri`, `hyprland`, `umbriel` o `none` (sin compositor: `outputs` vacío). |
| `x`, `y` | Posición en el espacio lógico. |
| `width`, `height` | Tamaño **lógico** (modo ÷ escala, girado si la rotación es de 90° o 270°): lo que ocupa en el dibujo de la distribución. `0` si está apagado. Las resoluciones físicas están en `modes`. |
| `refresh` | Hz del modo actual (tres decimales); `0` apagado. |
| `transform` | Uno de los ocho nombres de arriba (antihorario, como niri y Hyprland). |
| `primary` | Convención de foo: el encendido que está en (0, 0) o, si ninguno, el de más arriba a la izquierda. |
| `modes[].preferred` | El que el monitor anuncia como preferido. En Hyprland, el primero de `availableModes`. |
| `night` | Igual que `foo night --json` (abajo). |

### JSON de `set`, `revert` y `keep`

```json
{ "ok": true, "output": "DP-1", "setting": "scale", "value": 1.5, "previous": 1.25 }
{ "ok": true, "reverted": [ { "output": "DP-1", "setting": "scale", "value": 1.25 } ] }
{ "ok": true, "discarded": true }
```

`value` y `previous` tienen la misma forma: booleano (`enabled`), número (`scale`), `"2560x1440@143.981"` (`mode`), nombre (`transform`) u objeto `{ "x", "y" }` (`position`). `revert` sin nada guardado: error `invalid_argument`, código 2.

### Por compositor

| | niri | Hyprland |
|---|---|---|
| Leer | pedido `Outputs` (lo mismo que `niri msg --json outputs`) y `FocusedOutput` | `j/monitors all` (`hyprctl monitors all -j`), incluye los apagados |
| Cambiar | `niri msg output <nombre> on\|off`, `scale`, `mode`, `transform`, `position set -- X Y` | `keyword monitor <nombre>,<modo>,<X>x<Y>,<escala>,transform,<0-7>` (la regla completa) o `<nombre>,disable`; encender uno apagado: `<nombre>,preferred,auto,1` |

## `foo night`

```sh
foo night [--json]          # estado
foo night on|off|toggle
foo night temp 3500         # 2500 a 6500 K
foo night auto on|off       # del atardecer al amanecer
```

Cambia `night.*` en la configuración ([config.md](config.md#luz-nocturna)); `food` se entera solo (mira la configuración cada segundo) y arranca, cambia o termina la herramienta. JSON:

```json
{ "available": true, "tool": "wlsunset", "enabled": true, "temperature": 3500, "auto": true,
  "latitude": -34.6, "longitude": -58.4, "location_source": "night" }
```

`available: false` y `tool: null` si no hay ninguna instalada. `latitude`/`longitude` son las que se usan (`location_source`: `night`, `weather` o `null`).

### Qué corre `food`

| Herramienta | Fija | Automática con ubicación | Automática sin ubicación |
|---|---|---|---|
| `wlsunset` (preferida) | `-t T -T T+1 -S 06:00 -s 18:00` | `-t T -T 6500 -l LAT -L LON` | `-t T -T 6500 -S 07:00 -s 19:00` |
| `gammastep` | `-l 0:0 -t T:T -r` | `-l LAT:LON -t 6500:T` | `-l 0:0 -t T:T -r`, solo de 19:00 a 7:00 (lo decide `food`) |
| `hyprsunset` (solo Hyprland) | `-t T` | `-t T`, solo del atardecer al amanecer (lo calcula `food`) | `-t T`, solo de 19:00 a 7:00 |

El proceso muere con `food`, y al cerrarse el compositor vuelve los colores a la normalidad. Si la herramienta se cierra en menos de 10 s, `food` espera 30 s antes de probar de nuevo. Mover el control deslizante reinicia la herramienta: la UI debería mandar la temperatura al soltarlo.
