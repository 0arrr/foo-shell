# Música (MPRIS)

foo maneja los reproductores de música y video por **MPRIS** (`org.mpris.MediaPlayer2`): Spotify, el navegador con una pestaña que suena, `mpv`, VLC, `mpd` con `mpDris2`... Cualquiera que aparezca en el bus de la sesión. Decisiones: [ADR 0024 de Fu](https://github.com/0x0ar/fu/blob/main/docs/adr/0024-control-de-musica.md).

## Desde la terminal

```
foo media                       qué suena (el reproductor activo)
foo media players               todos los reproductores
foo media play | pause | play-pause | stop | next | previous
foo media seek <segundos>       adelanta; con signo menos, atrasa (foo media seek -10)
foo media position <segundos>   salta a ese punto de la pista
foo media shuffle on|off|toggle aleatorio
foo media repeat none|track|playlist|cycle   repetición (cycle: nada, lista, pista)
foo media volume <0-100|+N|-N>  volumen del reproductor (no el del sistema)
foo media raise                 trae la ventana del reproductor al frente
```

Todas aceptan `--player NOMBRE` (el `id` de `foo media players`, el nombre para mostrar o un pedazo único de cualquiera) y `--json`. Sin `--player` se usa el **reproductor activo**: el primero que suena, si no el primero en pausa, si no el primero.

Anda **sin `food` ni la UI**: habla directo con el bus de la sesión, así las teclas de medios del compositor (`compositors/niri/foo-binds.kdl`, `compositors/hyprland/foo.conf`) funcionan siempre. Si `food` corre, se le avisa al terminar para que la UI lo vea enseguida.

Si el reproductor dice que no puede (sin «anterior», sin saltos, sin aleatorio, repetición ni volumen, sin traer la ventana), el error lo dice y no se le manda nada.

## `--json`

`foo media --json` y `foo media players --json` dan lo mismo:

```json
{ "available": true, "active": "spotify",
  "players": [{ "id": "spotify", "name": "Spotify", "desktop_entry": "spotify",
                "state": "playing", "title": "…", "artist": "Ana, Beto", "album": "…",
                "art_url": "https://…", "length_us": 215000000, "position_us": 83000000,
                "rate": 1.0, "can_play": true, "can_pause": true, "can_next": true,
                "can_previous": false, "can_seek": true,
                "shuffle": false, "loop_status": "none", "volume": 0.5, "can_raise": true }] }
```

`shuffle`, `loop_status` (`none`, `track` o `playlist`) y `volume` (0 a 1) son `null` si el reproductor no los admite. `state` es `playing`, `paused` o `stopped`. `length_us` es `null` si la pista no dura algo conocido (una transmisión en vivo; los navegadores mandan 2^32 segundos en ese caso y se descarta). `art_url` solo deja pasar `file://`, `http://` y `https://`. Los textos se cortan a 300 caracteres. Una orden con `--json` responde `{"ok":true,"player":"<id>"}`.

## En la UI

Una pastilla en la barra (la nota si suena, la pausa si no) con qué suena y **la carátula de fondo**, oscurecida para que se lea (más si está en pausa); sin carátula usa el color de acento. Si no hay reproductores, no aparece. Al apretarla se abre el reproductor: carátula, título, artista, álbum, barra de progreso (se arrastra para saltar), anterior, reproducir o pausar y siguiente, y si hay varios reproductores, fichas para elegir cuál manejar. Los botones que el reproductor no admite se ven apagados; el aleatorio, la repetición y la barra de volumen del reproductor solo aparecen si los admite, y un clic en la carátula trae su ventana al frente. Todo pasa por `food` y `foo media`.
