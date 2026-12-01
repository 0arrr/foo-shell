# Pantalla de bloqueo e inactividad

foo trae su pantalla de bloqueo, la del artboard «Dock, capturas y bloqueo»: la hora grande, la fecha, la inicial del usuario, el campo de la contraseña, el mensaje y «Desbloquear». La dibuja la shell con el **protocolo de bloqueo de sesión de Wayland** (`ext-session-lock-v1`, `WlSessionLock` de Quickshell) y la contraseña la comprueba **PAM**. Decisión: [ADR 0018](adr/0018-dock-screenshots-lock.md).

## Cuándo se bloquea

- `foo lock` (o `Mod+Alt+L` en niri).
- `foo power lock` y `loginctl lock-session`: `food` escucha la señal `Lock` de logind.
- Antes de suspender, con `lock.before_sleep` (por defecto sí): `food` tiene un inhibidor «delay» de logind y demora la suspensión hasta que la UI avisa que el bloqueo quedó puesto (3 s como mucho).
- Por inactividad, con `idle.lock` (ver abajo).

`foo lock status [--json]` dice si está puesta.

## Desbloquear

Escribís la contraseña y Enter (o «Desbloquear»). Si no es, el campo se pone del color de error, se sacude y dice «Contraseña incorrecta»; al escribir de nuevo vuelve a «Escribí tu contraseña». La comprobación usa el servicio de PAM `foo-lock` (`/etc/pam.d/foo-lock`, que instala el paquete: `auth include login`); si no está, el servicio `login`. Varios intentos fallidos esperan lo que diga `pam_faillock`.

Si la shell se cae con la pantalla bloqueada, el compositor la deja bloqueada (así es el protocolo): volvé a levantar la shell (`systemctl --user restart foo-shell` desde una consola, Ctrl+Alt+F2) y desbloqueá.

## Cómo se ve

| Clave | Qué hace |
|---|---|
| `lock.theme` | Las dos manchas de color del tema (primaryContainer y tertiaryContainer) sobre el fondo |
| `lock.blur` | El fondo de pantalla desenfocado (si foo dibuja el fondo, `wallpaper.enabled`, y es una imagen). Si no, un color del tema |

## Inactividad

Con el protocolo de inactividad de Wayland (`ext-idle-notify-v1`, `IdleMonitor` de Quickshell). En minutos, 0 es nunca:

| Clave | Por defecto | Qué hace |
|---|---|---|
| `idle.dim` | 4 | Atenúa la pantalla como aviso (una capa negra al 50 % que no recibe el mouse; al moverlo se va) |
| `idle.lock` | 5 | Bloquea |
| `idle.off` | 10 | Apaga los monitores (`foo display off`; al volver, `foo display on`) |
| `idle.suspend` | 30 | Suspende (`foo power suspend`) |
| `idle.media_inhibit` | sí | No suspende mientras suena algo (un reproductor MPRIS en «playing»); si deja de sonar después, suspende entonces |

Los programas que piden no apagar la pantalla (un video en el navegador, mpv) se respetan siempre: mientras lo piden no se atenúa, ni se bloquea, ni se apaga, ni se suspende.

## Qué hace falta

Un compositor con `ext-session-lock-v1` y `ext-idle-notify-v1` (niri y Hyprland), Quickshell con su módulo de PAM y logind (systemd) para lo de antes de suspender. Ver [packaging/README.md](../packaging/README.md).

## Para probar

**Nunca** en tu sesión real. La pantalla se prueba con la hoja offscreen (`tools/dock-lock-sheet.sh`, comparada con el artboard en `docs/media/dock-lock/cmp-lock-*.png`) y en un niri anidado y aislado, con `FOO_NO_LOGIND=1` en `food` (así no escucha ni inhibe nada de logind de la máquina).

`tools/lock-screens.sh <carpeta>` lo hace solo: arma el niri anidado, abre y cierra la barra de capturas y el menú de energía, bloquea con `foo lock`, manda Enter con el campo vacío (el error, sin llamar a PAM) y escribe cuatro letras sin Enter. Como niri no deja capturar una pantalla bloqueada, la shell guarda lo que dibuja cada 3 s si tiene `FOO_TEST_SHOTS=<carpeta>` (Lock.qml). Nunca prueba una contraseña.
