# Probar foo en la sesión real

`tools/try-foo.sh` reemplaza un rato a otra shell (por defecto, Taurus) por foo, **con vuelta atrás**, para probar foo en el escritorio de todos los días sin instalar nada.

```sh
cargo build --release                 # una vez (y cada vez que cambie el código)
tools/try-foo.sh start              # pide confirmación; --yes la saltea
tools/try-foo.sh status             # qué está corriendo y quién tiene las notificaciones
tools/try-foo.sh stop               # para foo y vuelve a arrancar la otra shell
```

## Qué hace

- **`start`**: detiene la otra shell (`taurus kill`, que la cierra limpio), espera a que las notificaciones queden libres (solo un programa puede ser el servidor), arranca `food` y la shell de foo (con los binarios de `target/release`), y comprueba que ambos respondan. **Si algo falla, lo deshace solo** y vuelve a arrancar la otra shell.
- **`stop`**: para foo y relanza la otra shell como lo hace el autostart de la sesión (`taurusd start`). Si la otra shell no estaba corriendo al empezar, no la arranca.
- No toca ni borra nada de la otra shell. Los registros quedan en `~/.local/state/foo-prueba/` (`food.log`, `shell.log`, `otra.log`).
- Si te quedás sin barra: abrí una terminal con el teclado y corré `tools/try-foo.sh stop` (o, sin el script, `env TAURUS_DIR=~/.cache/taurus-installer/src taurusd start`). Cerrar la sesión y volver a entrar también deja todo como antes: el autostart del compositor relanza la otra shell.

## Mientras foo corre

Se van con la otra shell: su barra, sus notificaciones, su bloqueo por inactividad y su fondo de pantalla. Para el fondo: `foo wallpaper set ~/Pictures/Wallpapers` (y, si querés los colores del fondo, `foo theme auto on`).

Si el compositor no es niri ni Hyprland (Umbriel, por ejemplo), foo corre en **modo sin compositor** ([ADR 0029 de Fu](https://github.com/0x0ar/fu/blob/main/docs/adr/0029-modo-sin-compositor.md)): no hay espacios de trabajo ni ventanas, pero sí todo lo demás. El lanzador se abre con `foo launcher toggle`: asignalo a una tecla en la configuración de tu compositor (foo no la toca).

## Qué conviene probar

1. La barra aparece, con la hora y el calendario (clic en el reloj).
2. Una notificación real: `notify-send "Hola" "mundo"`, y alguna aplicación de verdad (el navegador, un chat).
3. Música: reproducí algo (Spotify, el navegador) y mirá la pastilla y el panel; probá pausa, siguiente y la barra.
4. El panel de ajustes rápidos: volumen, brillo (si tu pantalla lo permite), Wi-Fi y Bluetooth.
5. CPU y memoria: las pastillas y el panel.
6. El lanzador (`foo launcher toggle`): aplicaciones, archivos, emojis y paquetes.
7. Un monitor externo: `foo brightness displays` (necesita `ddcutil`, el módulo `i2c-dev` y el grupo `i2c`).
8. La bandeja del sistema, con alguna aplicación que ponga ícono.
9. Los temas: `foo theme list`, `foo theme set nord`, y los colores del fondo.

Lo que no ande o se vea raro, anotalo con la salida de `tools/try-foo.sh status`, el final de `shell.log` y de `food.log`.
