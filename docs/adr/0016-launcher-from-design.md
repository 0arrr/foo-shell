# 0016 — El lanzador es el de los artboards «Launcher» y «LauncherInstall»

- Estado: aceptada
- Fecha: 2026-11-30

## Contexto

La persona pidió que la UI sea **idéntica** a los artboards (ADR 0009). El lanzador que venía de Fu era otro: una tarjeta de 620 px con cinco pestañas en píldoras (Aplicaciones, Ventanas, Archivos, Emojis, Paquetes), íconos de aplicaciones, prefijos `w ` `f ` `e ` `p ` `>`, emojis en 8 columnas, e instalar un paquete pedía la contraseña en la ventana suelta de polkit. Los artboards muestran otra cosa:

- «Launcher» (880×640): tarjeta de 640×560, radio 28; campo de 56 con un cartelito de prefijos (`:` emojis, `!` paquetes); tres pestañas (Aplicaciones, Emojis, Paquetes) con ícono e indicador; aplicaciones con una inicial de color; emojis en 10 columnas; paquetes con su repositorio, «Instalado» + «Quitar» o «Instalar»; un pie con qué hace Enter y «Ctrl+1/2/3 cambia de pestaña · Esc cierra».
- «LauncherInstall» (880×760): una cuarta pestaña, Portapapeles (cliphist), y la instalación **adentro** del lanzador: espera la autorización, pide la contraseña de polkit en la tarjeta (con error y temblor si es incorrecta), muestra el avance y las últimas líneas de pacman, y termina con «Listo».

Además, la pestaña Archivos se quedaba en «Indexando archivos…» para siempre.

## Decisión

- **UI.** `shell/launcher/LauncherContent.qml` (sin Quickshell, para probarlo offscreen) dibuja los artboards: medidas, radios, colores del tema, textos y orden. `LauncherJob.qml` es la tarjeta de la instalación y `LauncherButton.qml` los botones. `Launcher.qml` queda como la ventana (capa, foco, fondo atenuado, animación). Con tres pestañas rigen las medidas de «Launcher» (tarjeta fija de 560, pestañas de 64, íconos de 24, filas de paquetes de 72); con cuatro o más, las de «LauncherInstall» (la tarjeta se ajusta al contenido hasta 560, pestañas de 60, íconos de 22, filas de 68). Con una instalación la tarjeta crece (380 ms, la curva enfatizada) y sube para entrar en la pantalla.
- **Colores.** Las iniciales usan cinco tonos; dos no son roles de M3, así que se sumaron al tema `cyan_container`/`on_cyan_container`, `olive_container`/`on_olive_container` y `success` (el verde de «se instaló correctamente»), con los valores del diseño en oscuro y en claro para todos los temas (`foo-config/src/theme.rs`, `Theme.qml`).
- **Prefijos.** Los del diseño: `:` emojis, `!` paquetes, `;` portapapeles (sin espacio). Escribirlos salta a la pestaña.
- **Lo que foo tenía y el diseño no** queda detrás de `launcher.extras` (apagado): las pestañas Ventanas y Archivos, los prefijos `w ` `f ` `e ` `p ` y `>`/`>>`, los íconos reales de las aplicaciones, y la información de un paquete instalado con Enter. Los avisos de food (falta la fuente de emojis, el AUR no está) se ven solo cuando no hay resultados: el diseño no tiene un lugar para ellos.
- **Portapapeles.** `foo-apps::clipboard` lee `cliphist list`, reconoce texto, código (dirección, ruta o una línea que empieza con un programa del `PATH`), colores e imágenes; `foo clipboard list|copy|delete`. La pestaña aparece si `launcher.clipboard` (prendido) y cliphist está instalado. Clave nueva: `launcher.clipboard`.
- **Instalar adentro del lanzador.** `foo package install` deja el estado en `install-<nombre>.state` (`running <pid>`, `done`, `failed`, `cancelled`) y la primera línea del registro es el comando (`$ pkexec …`). `foo package status [--remove] <nombre> --json` da estado, avance estimado (por las etapas `(i/n)` de pacman) y las últimas 6 líneas. `PackageJob.qml` (uno para toda la shell) lanza el trabajo, pregunta cómo va y le pasa al lanzador el pedido de polkit: mientras el lanzador está abierto con una instalación, `AuthDialog` no se muestra (`handledElsewhere`) y la contraseña va del campo de la tarjeta a `flow.submit`, sin pasar por food ni por foo. Con el lanzador cerrado, sale la ventana de siempre.
- **Quitar.** `foo package remove [--flatpak] <nombre>` (`pkexec pacman -R --noconfirm`, `apt-get remove -y`, `dnf remove -y`, `zypper remove`, `flatpak uninstall -y`), con la misma tarjeta.
- **Configuración que se lee:** `launcher.tab` (también `clipboard`, y `windows`/`files` con extras), `launcher.emoji` (`copy`: Enter copia; `type`: copia y escribe; la acción del resultado pasa a ser `emoji copy` o `emoji paste`), `launcher.results`, `launcher.terminal` (aplicaciones de terminal y `--terminal`), `launcher.packages.aur|flatpak|min_chars` (ahora sí: food y `foo package search` los usan).
- **`foo launcher toggle|open [pestaña]`**: abre en esa pestaña (food reenvía `tab` en el evento).
- **El error de Archivos:** food armaba el índice solo si la búsqueda traía el prefijo `f `, pero la UI saca el prefijo y manda la pestaña; con la pestaña Archivos el índice nunca se armaba. Ahora food decide con `launcher::mode_for(query, tab, extras)`.
- JSON (solo se suman campos): cada resultado puede traer `secondary`, `package` y `clip`; la salida, `total`; `kind` suma `clip`.

## Consecuencias

- Por defecto el lanzador tiene tres pestañas (cuatro con cliphist) y no muestra íconos de aplicaciones ni las pestañas Ventanas y Archivos.
- Diferencias con el artboard que quedan, y por qué:
  - El portapapeles no dice «hace 2 min»: cliphist no guarda cuándo se copió; una imagen se llama «Imagen PNG de 241 KiB» porque cliphist no guarda el nombre del archivo.
  - En Paquetes el pie dice «Enter instala · se autoriza con polkit» (de «LauncherInstall») y no «Enter instala en una terminal» (de «Launcher»): la instalación es la de «LauncherInstall».
  - «Quitar» aparece también en «LauncherInstall», que no lo muestra (sí «Launcher»).
  - Con el campo vacío Paquetes no muestra nada (el artboard muestra «android» de ejemplo) y Portapapeles tiene texto de ayuda en el campo.
  - El avance es una estimación (pacman no da un porcentaje sin terminal); con yay o flatpak avanza por líneas. Un trabajo que no es de pacman puede pedir la contraseña en medio de la instalación: se muestra igual en la tarjeta.
  - Los emojis van en 33 px: el navegador dibuja Noto Color Emoji a 28 px bastante más grande que Qt.
  - La letra: Roboto Flex no está instalada en la máquina de prueba; el artboard y la hoja caen en la misma de respaldo.
  - Un fallo de instalación no está en el diseño: se muestra la misma tarjeta con el título «No se pudo instalar…», la barra en `error` y «Listo».
- No hay atajos propios para Emojis (Super+.) ni Portapapeles (Super+V) como sugiere la página Atajos del diseño: en la config de niri que trae foo esas teclas ya están usadas (ventana flotante y expulsar ventana). `foo launcher toggle emoji|clipboard` está listo para asignarlos.

## Cómo se probó

- `tools/launcher-sheet.sh`: once estados en qml6 offscreen con los datos de ejemplo de los artboards (aplicaciones, búsqueda, emojis, paquetes, instalar, esperando, contraseña, contraseña incorrecta, instalando, instalado, portapapeles; más «falló» y extras), comparados lado a lado con los artboards renderizados en el mismo estado con zen-browser headless: `docs/media/launcher/compare-*.png` (izquierda foo, derecha el artboard).
- Quickshell de verdad en un niri anidado y aislado (HOME, XDG_RUNTIME_DIR y D-Bus propios, una copia fija de `shell/`), con `pkexec`, `pacman`, `cliphist`, `yay`, `flatpak` y `sudo` **de mentira**: aplicaciones, emojis, portapapeles, búsqueda de paquetes, instalar con Enter (esperando → instalando 59 % con las líneas → instalado, y la fila pasa a «Instalado» + «Quitar») y la pestaña Archivos con `launcher.extras` (el índice se arma y aparecen los archivos): `docs/media/launcher/real-*.png`.
- `cargo test --workspace`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo fmt --check`. Pruebas nuevas: prefijos del diseño y `extras`, `mode_for` (el error de Archivos), portapapeles (lectura, clasificación, filtro, copiar y borrar con un cliphist de mentira), `launcher.packages.*`, estado y avance de los trabajos, quitar.
- **No se probó:** el pedido de contraseña de polkit de verdad adentro del lanzador (en la máquina de desarrollo ya hay un agente de polkit registrado para la sesión —el de Fu— y polkit rechaza el de foo; además no se instala nada de verdad acá): la parte de polkit se probó solo en la hoja, con una instalación de mentira. Falta probarla en la VM (`tools/vm-test.sh`). Tampoco: «Quitar» y «Cancelar» con clics en la sesión real, cliphist de verdad, Supr en el portapapeles, el idioma `en-XA` y derecha a izquierda.

## Después: el historial del portapapeles

La persona pidió que foo arranque el historial. `packaging/systemd/foo-clipboard.service` corre `wl-paste --watch cliphist store` en la sesión gráfica; se saltea sin `cliphist` o si ya hay otro `wl-paste --watch … cliphist store` del mismo usuario (para no guardar todo dos veces). `fooos` instala `cliphist` entre los recomendados y habilita la unidad con `food.service` y `foo-shell.service`; el paquete lo pone en `optdepends`. Se probó con `systemd-analyze --user verify` y la condición a mano; **no** se probó la unidad corriendo (cliphist no está instalado en la máquina de desarrollo).

## Confirmado por la persona (2026-11-30)

Los íconos reales de las aplicaciones quedan detrás de `launcher.extras` (por defecto, las iniciales del diseño) y «Quitar» se muestra en los dos estados del launcher.
