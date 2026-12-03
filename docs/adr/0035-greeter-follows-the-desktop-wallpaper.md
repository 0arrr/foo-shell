# 0035 — El inicio de sesión sigue al fondo del escritorio

- Estado: aceptada
- Fecha: 2026-12-03
- Cambia a [ADR 0019](0019-greeter-from-design.md) (el fondo del tema) y se apoya en [ADR 0023](0023-welcome-wallpaper-by-default.md).

## Contexto

El tema de SDDM pintaba tres luces **quietas** (el degradado del artboard) o, con un fondo, solo una imagen **quieta**: un GIF o un video no se copiaban, el ajuste de encaje (`wallpaper.fit`) tampoco, y las cinco luces que flotan en el escritorio no existían en el inicio de sesión (el comentario de `Wallpaper.qml` decía que eran «las mismas que en SDDM», pero no lo eran). Además, el fondo y los colores solo se copiaban al correr `foo greeter sync` a mano, con una contraseña de `pkexec`, así que cambiar el fondo del escritorio dejaba el inicio de sesión con el de antes.

La persona pidió que el inicio de sesión tenga la misma animación que el escritorio y que, si se cambia el fondo del escritorio (por una imagen o lo que sea), también cambie el inicio de sesión.

## Decisión

- **El fondo de `sddm/foo/Main.qml` es el de `shell/wallpaper/Wallpaper.qml`**: sin fondo, las cinco luces del color de acento sobre el color base (mismos tamaños, órbitas, duraciones y opacidades); con un fondo, imagen, GIF (`AnimatedImage`) o video (`WallpaperVideo.qml`, que el tema enlaza desde `shell/wallpaper/`). Si el fondo no carga, o falta `qt6-multimedia`, se ven las luces. Las luces se quedan quietas con `animations.enabled false`. Se sacan las tres luces del artboard (y la clave `glow`).
- **`foo greeter sync` copia todo eso**: imagen, GIF o video (hasta 256 MiB) a `user/background.<ext>`, y escribe `background=user/…`, `background_kind` (`image`, `animated`, `video`), `background_fit` (el `wallpaper.fit`) y `animations`. Un fondo por monitor no cuenta: el inicio de sesión usa `wallpaper.image`.
- **Se actualiza solo**: `food` (que ya vigila la configuración) corre `foo greeter sync --auto` al arrancar y cada vez que cambian el fondo (`enabled`, `image`, `fit`), el tema, la tipografía o las animaciones, o el contenido del archivo del fondo. Corre de a una copia, apartada del vigilante, y los pedidos juntos se juntan en uno.
- **Sin contraseña**: SDDM no lee `~/.config/foo` y la carpeta del tema es de root, así que una copia automática no podía pedir `pkexec` cada vez. `foo-sddm enable` deja **`theme.conf.user` y la carpeta `user/` a nombre de la persona** (quien corrió `sudo`/`pkexec`, o `FOO_SDDM_OWNER`); el resto del tema sigue siendo de root. `foo greeter sync` escribe directo cuando puede, y si no, con `pkexec` (que además los deja a nombre de la persona, para los temas instalados antes). `sync --auto` nunca pide nada: si hace falta root, no hace nada.

## Consecuencias

- Cambiar el fondo con `foo wallpaper set`, desde Ajustes, con el cambio automático o a mano en la configuración se ve en el próximo inicio de sesión, sin contraseña ni comandos.
- **Seguridad**: una persona (o un programa suyo) puede cambiar el fondo y los colores del inicio de sesión sin autenticarse. SDDM los lee con su propio usuario (no root) y son datos (imagen, GIF, video, colores), no código; `Main.qml` sigue siendo de root. En una máquina con varias personas, la que tenga el tema a su nombre decide el fondo de todas (la de quien corrió `foo-sddm enable`).
- Un video de fondo se copia entero a `/usr/share/sddm/themes/foo/user/` (hasta 256 MiB) y se vuelve a copiar solo si cambia de tamaño o de fecha.
- A diferencia del escritorio, el video no se pausa con la computadora a batería.
- El instalador (`cachyos-min-install`) corre `foo-sddm enable` como root: tiene que pasar `FOO_SDDM_OWNER=<usuario>` para que el primer inicio de sesión ya se actualice sin contraseña.
- El texto de Ajustes del botón «Copiar mi tema y fondo» (`settings-greeter-sync-desc`: «Pide tu contraseña») queda a medias: ya no la pide si el tema es de la persona. No se tocó para no mezclarlo con la limpieza de textos pendiente.

## Cómo se probó

- Capturas con `tools/greeter-sheet.sh` (qml6 offscreen): las luces, una imagen, un GIF, `fit` con franjas, las luces quietas; y con el tema instalado por `foo-sddm enable` en una raíz de mentira (`FOO_SDDM_ROOT`), con `background=user/background.gif` relativo, como lo lee SDDM.
- `sh -n` de `foo-sddm` y `foo-sddm enable` contra la raíz de mentira: crea `user/` y deja `WallpaperVideo.qml` y `catalogs.js` como archivos (no enlaces).
- Pruebas nuevas en `foo-cli` (plan con imagen, GIF, video, tope de tamaño y sin fondo; escritura directa, permisos 0644, no recopiar; `--auto`) y el `pkexec` con `PKEXEC_UID`. **Escritas pero no corridas** (esta máquina no tiene `cargo`): las corre el CI.

No se probó: un video de verdad en el greeter (QtMultimedia no dibuja en offscreen; es el mismo `WallpaperVideo.qml` que la shell); `foo greeter sync --auto` y `food` de verdad con un SDDM instalado; `pkexec` con `PKEXEC_UID`; `chown` de `foo-sddm enable` (solo se ensayó sin dueño); varios monitores; el efecto de las luces animadas en el SDDM real (rendimiento del greeter). Tampoco `cargo fmt`/`clippy`.
