# Energía: apagar, reiniciar, suspender y cerrar sesión

`foo power` abre una ventana con cuatro botones y también hace cada cosa directo, para atajos y agentes. Nada de esto es de un compositor: apagar, reiniciar y suspender son de `systemd` y cerrar sesión es de `logind`, así que anda igual en niri y en Hyprland.

```sh
foo power                  # abre (o cierra) la ventana: Apagar, Reiniciar, Suspender, Cerrar sesión
foo power menu open|close|toggle
foo power off              # systemctl poweroff
foo power reboot           # systemctl reboot
foo power suspend          # systemctl suspend
foo power logout           # loginctl terminate-session $XDG_SESSION_ID
```

**Los comandos directos no preguntan nada**: `foo power off` apaga ya. La confirmación es la ventana. La ventana necesita `food` y la UI; los comandos directos no.

## La ventana

Una tarjeta en el monitor enfocado, encima de todo. Con el teclado: `←` `→` eligen, `Enter` ejecuta, `1` a `4` ejecutan directo y `Esc` cierra. Con el mouse, un clic en un botón ejecuta y un clic afuera cierra. Usa la animación del visor de fondos (`animations.wallpaper_picker`).

## El atajo

`Mod+Esc` (Super+Esc en Hyprland). En niri está en `compositors/niri/foo-binds.kdl`, que dejan `fooos setup` y `fooos install`. La configuración por defecto de niri ya usa `Mod+Escape` para otra cosa (`toggle-keyboard-shortcuts-inhibit`), igual que cualquier atajo tuyo en esa tecla: `fooos` lo comenta en tu `config.kdl` con `// foo:` (con copia en `config.kdl.foo-backup`), porque niri no deja repetir una tecla. En Hyprland está en `compositors/hyprland/foo.conf`.

## Códigos de salida

`0` hecho, `1` si `systemctl` o `loginctl` fallaron (por ejemplo, otra sesión activa que pide permiso) o no hay `food`, `2` si el uso es incorrecto. Con `--json` imprime `{"ok": true, "action": "off"}`.
