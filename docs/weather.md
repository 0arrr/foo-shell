# Clima

El clima de [Open-Meteo](https://open-meteo.com): sin clave, sin cuenta y **apagado por defecto**. Decisión: [ADR 0012](adr/0013-settings-core-data.md).

```sh
foo weather search Madrid       # busca la ciudad (--json: [{name, admin1, country, latitude, longitude}])
foo weather set-city Madrid     # elige la primera que encuentra, guarda ciudad y coordenadas y lo enciende
foo weather                     # Madrid: 6°C, Despejado (máx. 12°C, mín. 5°C)   (--json)
foo config set weather.units fahrenheit
foo config set weather.enabled false
```

Al instalar el sistema con `fooos install`, la ciudad se toma de la zona horaria elegida (`America/Argentina/Buenos_Aires` → `Buenos Aires`) y se configura sola con `foo weather set-city`; con `UTC` no se toca.

## Qué sale de la máquina

- `foo weather search` y `set-city` mandan **el texto que escribiste** a `geocoding-api.open-meteo.com`, con el idioma de la interfaz (`es`, `en`) para que los nombres vengan traducidos («España»).
- El pronóstico manda **la latitud y la longitud** de la ciudad configurada (con 4 decimales) a `api.open-meteo.com`, y las unidades si son Fahrenheit.
- Nada más: no se ubica por IP ni se manda ningún dato tuyo. Con `weather.enabled` en `false` o sin coordenadas, no se pide nada.

Se hace con `curl` (`-q`: sin leer tu `~/.curlrc`; solo `https`; 12 s como máximo).

## JSON

```json
{ "available": true, "city": "Madrid", "units": "celsius",
  "temperature": 6.4, "apparent": 4.9, "code": 0, "icon": "clear", "description": "Despejado", "is_day": false,
  "high": 12.0, "low": 5.3,
  "daily": [ { "date": "2026-11-30", "code": 2, "icon": "partly", "high": 12.0, "low": 5.3 }, … 7 días ],
  "updated": 1796076971 }
```

- `available: false` (y el resto en `null` o vacío) si está apagado, sin ciudad o si nunca se pudo pedir.
- `code`: el código WMO que manda Open-Meteo. `icon` es uno de `clear`, `partly`, `cloudy`, `fog`, `drizzle`, `rain`, `snow` o `storm` (0 → clear; 1-2 → partly; 3 → cloudy; 45, 48 → fog; 51-57 → drizzle; 61-67 y 80-82 → rain; 71-77, 85, 86 → snow; 95-99 → storm).
- `description`: el estado en palabras, **en el idioma de la interfaz** (es lo único traducido; para lógica, usá `code` o `icon`).
- `apparent`: la sensación térmica. `is_day`: si es de día en la ciudad. `high` y `low`: los de hoy.
- `units`: `celsius` o `fahrenheit`, como `weather.units`. `updated`: cuándo se pidió, en segundos desde 1970.

## En `food` y en la UI

`food` lo pide cada `weather.refresh_minutes` (30 por defecto) y lo pone en el estado del sistema, en `system.weather` (el mismo objeto): la UI lo recibe con `system_changed` como el resto. Mira la configuración cada 5 segundos: al cambiar de ciudad o de unidades lo pide enseguida, y `foo weather set-city` además le avisa (`{"request":"weather_refresh"}`). Si Open-Meteo no contesta queda lo último que hubo y se reintenta a los 5 minutos.

`foo weather` y `food` comparten el caché `~/.cache/foo/weather.json` (`$XDG_CACHE_HOME`): mientras sea más nuevo que `refresh_minutes` y de la misma ciudad y unidades, nadie vuelve a preguntar.

## Configuración

Ver [config.md](config.md#clima): `weather.enabled`, `weather.city`, `weather.latitude`, `weather.longitude`, `weather.units`, `weather.refresh_minutes`.
