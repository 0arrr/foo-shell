# Energía: bloquear, suspender, hibernar, cerrar sesión, reiniciar y apagar

`foo power` abre el menú de energía y también hace cada cosa directo, para atajos y agentes. Nada de esto es de un compositor: suspender, hibernar, reiniciar y apagar son de `systemd`; bloquear y cerrar sesión, de `logind`. Así anda igual en niri y en Hyprland.

```sh
foo power                  # abre (o cierra) el menú de energía
foo power menu open|close|toggle
foo power info             # usuario@equipo · encendido hace …, y si se puede hibernar (--json)
foo power lock             # loginctl lock-session $XDG_SESSION_ID
foo power suspend          # systemctl suspend
foo power hibernate        # systemctl hibernate
foo power logout           # loginctl terminate-session $XDG_SESSION_ID
foo power reboot           # systemctl reboot
foo power off              # systemctl poweroff
```

## Perfil de energía

```sh
foo power profile                 # * balanced (--json: {"available", "current", "profiles"})
foo power profile set performance # power-saver, balanced o performance
```

Usa `powerprofilesctl` (de power-profiles-daemon, o de `tuned-ppd`). Sin él, `available` es `false`, `current` es `null` y `profiles` queda vacío. `profiles` trae solo los que ofrece el equipo (`performance` depende del hardware), de menos a más consumo. `set` con un perfil que no existe sale con código 2 sin llamar a nada; con uno que el equipo no ofrece, también. Decisión: [ADR 0012](adr/0013-settings-core-data.md).

## Confirmaciones

`power.confirm.hibernate`, `power.confirm.logout`, `power.confirm.reboot` y `power.confirm.poweroff` (todas `true` por defecto) dicen si el menú pide confirmación antes de cada una ([config.md](config.md)). Las lee la UI; los comandos directos nunca preguntan.

**Los comandos directos no preguntan nada**: `foo power off` apaga ya. La confirmación es el menú. El menú necesita `food` y la UI; los comandos directos no.

**Bloquear** le pide a logind que bloquee la sesión. La bloquea el programa que esté escuchando: la pantalla de bloqueo de foo (`food` escucha a logind, ver [lock.md](lock.md)) u otro (hyprlock con hypridle, swaylock con swayidle…; conviene quedarse con uno). `foo lock` bloquea con la de foo sin pasar por logind.

**Hibernar** necesita un swap con lugar para la memoria y que el sistema lo permita. Si logind dice que no se puede (`foo power info` lo muestra), el menú deja Hibernar apagado.

## El menú

Es el artboard «Main.dc.html» del diseño ([ADR 0008](adr/0008-power-menu.md)): una tarjeta en el monitor enfocado, encima de todo.

- **Encabezado:** arriba, el ícono, «Menú de energía» y `usuario@equipo · encendido hace 3 h 12 min`.
- **Acciones:** las seis en una grilla de 3 × 2. Apagar va en rojo.
- **Bloquear, Suspender e Hibernar:** muestran «Bloqueando la sesión…» (o lo que corresponda) un instante, cierran el menú y lo hacen.
- **Cerrar sesión, Reiniciar y Apagar** piden confirmación:
  - muestran un título, un texto y una barra que se llena durante la cuenta regresiva (`power.countdown`, 10 s por defecto, de 3 a 30);
  - al terminar la cuenta, o con el botón, se hace, y el menú queda en «Apagando…» (o lo que corresponda);
  - «Volver al menú» o Cancelar lo cortan.
- **Hibernar** también pide confirmación, pero cierra el menú antes de hibernar.

**Teclado:**
- La letra de cada acción: en español B · S · H · C · R · A; en inglés L · S · H · O · R · P.
- Las flechas recorren la grilla y se ve un anillo de foco.
- Enter elige o confirma.
- Esc vuelve al menú o lo cierra.

**Mouse:** el mosaico se redondea al pasar por encima y un clic afuera de la tarjeta la cierra.

Usa la animación del visor de fondos (`animations.wallpaper_picker`).

Para verlo sin sesión: `tools/power-sheet.sh <carpeta> [es|en|en-XA]` saca la tarjeta en cada fase con `qml6` offscreen y un `foo` de mentira que no ejecuta nada.

## El atajo

`Mod+Supr` en niri (Super+Esc en Hyprland).

- **niri:** está en `compositors/niri/foo-binds.kdl`, que dejan `fooos setup` y `fooos install`. Antes era `Mod+Esc`, pero la configuración por defecto de niri ya usa esa tecla para otra cosa (`toggle-keyboard-shortcuts-inhibit`), así que ahora queda para niri. Si tenés otro atajo tuyo en `Mod+Supr`, `fooos` lo comenta en tu `config.kdl` con `// foo:` (niri no deja repetir una tecla) y guarda una copia en `config.kdl.foo-backup`.
- **Hyprland:** está en `compositors/hyprland/foo.conf`.

## Códigos de salida

| Código | Cuándo |
|---|---|
| `0` | Hecho. |
| `1` | `systemctl` o `loginctl` fallaron (por ejemplo, otra sesión activa que pide permiso, o no se puede hibernar), o no hay `food`. |
| `2` | El uso es incorrecto. |

Con `--json` imprime `{"ok": true, "action": "off"}`. `foo power info --json` da `{"user", "host", "uptime_seconds", "can_hibernate"}`; `can_hibernate` es `null` si logind no contesta.
