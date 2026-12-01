---
titulo: Sonido, red y música
nav: Sonido, red y música
orden: 6
resumen: Volumen, brillo, batería, Wi-Fi, Bluetooth y el control de música, desde la barra y desde la terminal.
---

# Sonido, red y música

foo no reemplaza a las herramientas del sistema: habla con las que ya tenés (`wpctl` de PipeWire, `nmcli` de NetworkManager, BlueZ, `/sys/class/backlight`). Si falta una, ese módulo queda como no disponible en vez de fallar.

## Volumen y brillo

```sh
foo volume                   # el volumen y si está en silencio
foo volume up 5              # también down, set 0-150, mute, unmute y toggle-mute
foo brightness               # el brillo de la pantalla
foo brightness up 10         # también down y set 1-100 (nunca baja de 1 %: la pantalla no se apaga)
foo brightness displays      # monitores externos con brillo regulable por DDC/CI (necesita ddcutil)
foo brightness set 40 --display 1
foo audio                    # salidas, entradas y el volumen de cada aplicación que suena
foo audio default <id>       # usa esa salida o entrada
foo audio app <id> volume 40 # el volumen de una aplicación (también mute, unmute y toggle-mute)
```

Al cambiarlos con las teclas del teclado aparece un cartel (el OSD). La batería está en `foo battery`.

## Wi-Fi y Bluetooth

```sh
foo network                          # la conexión en uso
foo network wifi list                # redes a la vista
foo network wifi connect MiRed --password-stdin     # la contraseña se lee de la entrada, no va en un argumento
foo network wifi disconnect
foo network airplane on              # modo avión (off deja todo como estaba)
foo network saved                    # redes guardadas
foo network forget <nombre>          # olvida una

foo bluetooth                        # estado y dispositivos conectados
foo bluetooth devices                # los emparejados
foo bluetooth scan                   # busca dispositivos cerca
foo bluetooth pair <nombre|dirección>
foo bluetooth connect <nombre|dirección>
foo bluetooth discoverable on        # visible para otros dispositivos (unos minutos)
```

En la barra, las pastillas de red y Bluetooth abren paneles para hacer lo mismo con el mouse.

## Música

foo controla cualquier reproductor que hable **MPRIS** (Spotify, el navegador, mpv, VLC, `mpd` con su puente...). La barra muestra lo que suena con la carátula de fondo.

```sh
foo media                          # qué suena
foo media play-pause               # también play, pause, stop, next y previous
foo media seek 30                  # adelanta 30 segundos (con signo menos, atrasa)
foo media shuffle toggle
foo media volume 60                # el volumen del reproductor, no el del sistema
foo media next --player spotify    # un reproductor en particular
```

Las teclas de música del teclado quedan conectadas con el fragmento de tu compositor ([primeros pasos](first-steps.md)).

> Se probó con reproductores de mentira, con `playerctl` como referencia y leyendo un navegador real. Spotify, mpv, VLC y `mpd` reales están sin probar: está en [qué falta](../../docs/todo.md).

## Más detalle

[Audio, red, Bluetooth, batería y brillo](../../docs/system.md) · [Música](../../docs/music.md)
