# Inicio de sesión (SDDM)

foo trae un tema para SDDM idéntico al artboard **«Inicio de sesión — m3-greeter»** del canvas de diseño ([ADR 0019](adr/0019-greeter-from-design.md)): el fondo de pantalla de foo (imagen, GIF o video; o, sin fondo, las cinco luces que flotan, igual que en el escritorio) con un velo negro al 38 %, el reloj grande y la fecha arriba, y en el centro una tarjeta con las iniciales del usuario, su nombre, «Cambiar de usuario», la contraseña con el botón de entrar, el mensaje y la sesión (niri, Hyprland...). Abajo, la máquina y el tipo de sesión («archlinux · Wayland») y los botones de suspender, reiniciar y apagar, que piden un **segundo clic** para confirmar (3 s). Si la contraseña falla, el borde se pone del color de error, aparece «Contraseña incorrecta» y la tarjeta se sacude; al entrar dice «Iniciando niri…».

Robotín (el foodie principal) parado sobre la tarjeta, reaccionando (saluda, piensa mientras se comprueba la contraseña, se asusta si falla y festeja al entrar), no está en el artboard: va con `foodie=true` en `theme.conf.user` (apagado por defecto).

## Instalar y activar

Con el paquete `foo-shell` (y `sddm` instalado):

```sh
foo-sddm enable      # instala el tema «foo», lo pone en SDDM y le copia tus colores (pide sudo)
foo-sddm status      # qué tema tiene SDDM
foo-sddm sync        # vuelve a copiar los colores si cambiaste el tema de foo
foo-sddm disable     # vuelve al tema que había antes
```

`fooos install` lo pregunta en el asistente («Pantalla de inicio de sesión (SDDM)», por defecto «No»; también `fooos install --sddm`). `fooos setup --sddm` hace las dos cosas: instala `sddm` y corre `foo-sddm enable`. También habilita `sddm.service` (con `-f`, así reemplaza a otro gestor de inicio de sesión que hubiera) para que arranque al reiniciar; con `--skip-units` no lo hace desde `fooos setup`, pero `fooos install` lo habilita igual dentro del sistema nuevo.

Desde el repositorio, sin el paquete, `sudo sh packaging/bin/foo-sddm enable` usa `sddm/foo/`. El cambio se ve en el próximo inicio de sesión (o al reiniciar `sddm`).

## Los colores, el fondo y el idioma

SDDM corre como otro usuario y no puede leer `~/.config/foo`. Por eso el tema trae en `theme.conf` los colores del tema de foo (los seis de `foo theme` y los roles de Material 3 con sus nombres de matugen: `surface_container_low`, `primary_container`, `on_primary`...; los del verde, el tema por defecto), y `foo greeter sync` copia **tu** tema (también el que sale del fondo de pantalla), la tipografía y el fondo a `theme.conf.user`, que SDDM lee encima. `foo-sddm sync` copia solo los colores. **Se actualiza solo**: `food` corre `foo greeter sync --auto` al arrancar y cada vez que cambia el fondo de pantalla (también uno que rota solo o un archivo que se reemplaza), el tema, la tipografía o las animaciones ([ADR 0035](adr/0035-greeter-follows-the-desktop-wallpaper.md)).

En `theme.conf` también están los colores que el artboard trae fijos y no son roles de M3: el texto sobre el fondo (`on_wallpaper`) y los de las iniciales del tercer usuario (`avatar_3`, `on_avatar_3`; el primero usa `primary_container` y el segundo, el rol `cyan_container` del tema). Las demás claves: `font`, `background` (relativo a la carpeta del tema, por ejemplo `user/background.mp4`; vacío, las luces), `background_kind` (`image`, `animated` o `video`), `background_fit` (`fill`, `fit`, `stretch` o `center`, el `wallpaper.fit` del escritorio), `animations` (`false`: las luces quedan quietas) y `foodie`.

### El fondo animado y cómo se actualiza sin contraseña

El fondo es el del escritorio (`shell/wallpaper/Wallpaper.qml`): sin imagen, las cinco luces del color de acento sobre el color base, con los mismos tamaños, velocidades y opacidades; con un GIF, se anima; con un video, se repite sin sonido (el tema usa el mismo `WallpaperVideo.qml` que la shell, un enlace a `shell/wallpaper/`, y necesita `qt6-multimedia`: si falta, o el video no carga, se ven las luces). Un fondo de más de 256 MiB no se copia. A diferencia del escritorio, un video no se pausa con la computadora a batería, porque el inicio de sesión no sabe cuál es la energía de tu sesión.

Para no pedir una contraseña en cada cambio, `foo-sddm enable` deja `theme.conf.user` y la carpeta `user/` (donde va el fondo copiado) **a nombre de tu usuario**: el que corrió `sudo` o `pkexec`, o el de `FOO_SDDM_OWNER` (un nombre o un uid; lo usa el instalador, que corre como root). El resto del tema (`Main.qml`…) sigue siendo de root. Con un tema instalado antes, la primera `foo greeter sync` pide la contraseña (`pkexec`) y los deja a tu nombre; desde ahí, `foo greeter sync --auto` escribe sin root. Si no puede, no hace nada y no pregunta.

Los textos salen de los mismos catálogos que la shell (`i18n/*/greeter.ftl`, ids `greeter-*`; el tema lleva `i18n/catalogs.js`, que en el repositorio es un enlace a `shell/i18n/catalogs.js` y el paquete copia). El idioma es el del sistema (`LANG` de `/etc/locale.conf`, que SDDM hereda).

## Cómo cambia la configuración de SDDM

- Escribe `/etc/sddm.conf.d/10-foo.conf` con `Current=foo`.
- Si `/etc/sddm.conf` ya fija un `Current=` (el archivo principal gana sobre `conf.d`), lo cambia ahí y guarda el tema anterior en `/etc/sddm.conf.d/10-foo.previous` para `disable`.
- No toca nada más (compositor del greeter, sesión por defecto, usuarios).

## Desde `foo` (para Ajustes)

```sh
foo greeter          # --json: {"installed", "active", "sddm_running", "current"}
foo greeter test     # abre el greeter en modo de prueba con el tema de foo, en una ventana
foo greeter sync     # copia colores, tipografía y fondo al tema de SDDM (pide la contraseña con pkexec)
```

- `installed`: está `/usr/share/sddm/themes/foo/Main.qml`. `active`: el `Current=` de la sección `[Theme]` que gana en la configuración de SDDM (`/usr/lib/sddm/sddm.conf.d/*.conf`, `/etc/sddm.conf.d/*.conf` y al final `/etc/sddm.conf`) es `foo`; `current` es ese valor (`null` si no hay). `sddm_running`: hay un proceso `sddm` (se mira `/proc`, no se lanza nada).
- `test` corre `sddm-greeter-qt6 --test-mode --theme <carpeta>` (o `sddm-greeter`): la carpeta instalada, la del paquete (`/usr/share/foo/sddm`) o la del repositorio. Abre una ventana en la sesión donde se corre.
- `sync` escribe en `theme.conf.user` los seis colores y los roles de Material 3 del tema resuelto, la tipografía (`theme.font`), si las luces se mueven (`animations.enabled`) y el fondo de pantalla (`wallpaper.enabled` y `wallpaper.image`: imagen, GIF o video, con su `wallpaper.fit`). El fondo queda como `user/background.<ext>` en la carpeta del tema y `theme.conf.user` lo nombra con `background=`. Si el tema ya es de tu usuario se escribe directo; si no, todo se copia con **un solo** `pkexec` (las rutas van como argumentos de `sh`, nunca dentro del script). Con `FOO_SDDM_ROOT` escribe en esa raíz, sin `pkexec`.
- `sync --auto` es lo mismo sin pedir nada (lo corre `food`; no imprime nada): si hace falta root, no hace nada.

## Probarlo sin reiniciar ni tocar el sistema

```sh
tools/greeter-sheet.sh <carpeta> [idioma] [estados…]
```

Saca capturas con `qml6` offscreen y un SDDM **de mentira** (`sddm/greeter-sheet.qml` imita `sddm`, `userModel`, `sessionModel` y `config` con los datos de ejemplo del artboard): `chosen` (usuario elegido), `typing`, `error`, `ok`, `busy`, `users` (menú de usuarios), `sessions` (menú de sesiones) y `confirm` (apagar esperando el segundo clic). `GREETER_BG=<imagen, GIF o video>` prueba el fondo (`GREETER_BG_KIND=image|animated|video`, `GREETER_BG_FIT=fill|fit|stretch|center`), `GREETER_ANIMATIONS=false` deja quietas las luces y `GREETER_FOODIE=true` prende a Robotín. Un video no se ve en las capturas offscreen (QtMultimedia no dibuja ahí). Nunca inicia sesión ni apaga nada.

Con el greeter de verdad: `sddm-greeter-qt6 --test-mode --theme sddm/foo` abre una ventana, así que corrélo dentro de un niri anidado y aislado (como `tools/nested-session.sh`), nunca en la sesión de todos los días. En modo de prueba SDDM no da el nombre de la máquina ni deja suspender, reiniciar o apagar: abajo queda solo «Wayland», sin botones.

Las comparaciones contra el artboard están en [media/greeter/](media/greeter/) (a la izquierda el artboard renderizado, a la derecha el tema). `foo-sddm` también se puede ensayar sin tocar el sistema con `FOO_SDDM_ROOT=/tmp/raiz`.

## Código

`sddm/foo/` (`Main.qml`, `theme.conf`, `metadata.desktop`, `i18n/catalogs.js` y `WallpaperVideo.qml` (enlaces a `shell/`), y `Foodie.qml` y `FoodieDraw.js`: una copia del motor de los foodies de `shell/foodies/`, porque SDDM carga la carpeta sola; una prueba de `foo-config` avisa si se desfasan), `sddm/greeter-sheet.qml`, `tools/greeter-sheet.sh` y `packaging/bin/foo-sddm`.
