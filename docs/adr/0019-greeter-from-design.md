# 0019 — El inicio de sesión (SDDM) es el artboard «m3-greeter»

- Estado: aceptada
- Fecha: 2026-11-30
- Reemplaza en parte a: el tema de SDDM anterior (tarjeta con Robotín, docs/sddm.md)

## Contexto

La persona pidió que la UI sea **idéntica** a los artboards (ADR 0009). El tema de SDDM de foo (`sddm/foo/`) era otro: una tarjeta de 400 px con Robotín, el título «foo», usuario y sesión con flechas ‹ ›, luces que flotaban y el reloj arriba a la derecha. No dibujaba el fondo que ya copiaba `foo greeter sync` (ADR 0013) y sus textos estaban fijos en español. El artboard «Inicio de sesión — m3-greeter» (`Greeter.dc.html`, 1440 × 860) es distinto: fondo con velo, reloj de 120 px centrado, tarjeta de 420 px con iniciales, «Cambiar de usuario», contraseña de 56 px con botón redondo, mensaje, botón de sesión con borde, menús de usuarios y sesiones, y abajo la máquina y tres botones de energía con confirmación de dos clics.

## Decisión

- `sddm/foo/Main.qml` se rehízo a partir del artboard, con sus medidas, radios, colores, textos, orden y estados: usuario elegido, escribiendo, ocupado (el botón gira), error (borde y texto de error, sacudón de 320 ms), «Iniciando…», menú de usuarios (y = 470), menú de sesiones (y = 650) y energía armada (3 s). El brillo del `:hover` (`brightness(1.15)`) se calcula sobre el color; el anillo de foco es `secondary` de 2 px a 2 px; todo se navega con el teclado (Tab, Enter, Espacio, Escape borra la contraseña).
- **Colores con los tokens del tema**: `theme.conf` trae los seis de `foo theme` y los roles de M3 que usa (con los nombres de matugen). `foo greeter sync` ahora escribe también los roles en `theme.conf.user`; `foo-sddm` los lee de `foo theme --json`. Lo que el artboard trae fijo y no es un rol (texto sobre el fondo, la tercera luz, los colores de las iniciales del segundo y tercer usuario) son claves propias de `theme.conf`. En QML los roles «on…» se llaman «…Ink»: un nombre `onX` es un manejador de señal.
- **Fondo**: si `background` nombra una imagen (la copia `foo greeter sync`), va la imagen; si no, las tres luces del diseño (degradados radiales calculados como en CSS, hasta la esquina más lejana). Encima, el velo negro al 38 %.
- **Textos**: catálogos `i18n/*/greeter.ftl` (ids `greeter-*`). El tema importa `i18n/catalogs.js`, un enlace a `shell/i18n/catalogs.js` que `cp -rL` (paquete y `foo-sddm enable`) copia como archivo. Las pruebas de i18n ahora recorren también `sddm/`.
- **Datos reales**: usuarios y sesiones de los modelos de SDDM (roles `name`, `realName`, `type`), la máquina de `sddm.hostName`, «Wayland»/«X11» del tipo de sesión, los botones de energía según `canSuspend`, `canReboot`, `canPowerOff`. Nada de los datos de ejemplo del artboard en el tema.
- Las sombras (`box-shadow`) y la del reloj (`text-shadow`) se dibujan en un `Canvas` con `shadowBlur` igual al blur del CSS: `MultiEffect` no dibuja sin GPU (la captura offscreen salía sin reloj) y `RectangularShadow` quedaba mucho más débil que el artboard.
- **Lo que foo tiene y el artboard no**: Robotín sobre la tarjeta, reaccionando, con `foodie=true` (apagado). Sin lista de usuarios (SDDM puede esconderlos) aparece un campo «Usuario» del mismo estilo que la contraseña: sin eso no se podría entrar.
- **Lo del artboard que no va**: «Demo: la contraseña es «demo»» y el aviso «(demo) systemctl …» son de la demo. El `title` (globo nativo del navegador) de los botones de energía va como `Accessible.name`, sin globo dibujado.

## Consecuencias

- Las pantallas que no miden 860 de alto centran verticalmente el bloque del artboard (reloj, tarjeta y menús); la barra de abajo y el fondo ocupan toda la pantalla.
- Con un tema de foo que no es el violeta, los tres colores fijos (luz y dos colores de iniciales) siguen siendo los del artboard hasta que alguien los cambie en `theme.conf.user`.
- Hojas de prueba nuevas: `sddm/greeter-sheet.qml` y `tools/greeter-sheet.sh`.

## Cómo se probó

- Capturas offscreen (`tools/greeter-sheet.sh`, qml6 con un SDDM de mentira) de los ocho estados en es y dos en en, contra el artboard renderizado con zen-browser headless con el `state` parcheado y la hora fija (09:41). Comparaciones en `docs/media/greeter/cmp-*.png`. Coinciden posiciones (tarjeta de 300 a 690, campo en 538), colores (muestras de píxeles de fondo y sombra con diferencias de 0 a 2 niveles) y tamaños.
- Con fondo y Robotín: `docs/media/greeter/greeter-background-foodie.png` (una captura cualquiera como imagen de fondo).
- `sddm-greeter-qt6 --test-mode` con el tema copiado con `cp -rL`, dentro de un niri anidado y aislado (HOME, XDG_RUNTIME_DIR y D-Bus propios): carga, lee los usuarios y sesiones de verdad, muestra el reloj, la fecha en español y la sesión niri (`docs/media/greeter/sddm-test-mode-nested.png`). Ahí se encontró y arregló que el reloj se cortaba (el ancho se calculaba antes de cargar la letra).
- `cargo test` de `foo-i18n`, `foo-config` y la prueba de `sync` de `foo-cli` (los roles van al `theme.conf.user`).
- **No se probó**: un inicio de sesión de verdad, SDDM corriendo como servicio, los botones de energía reales (en modo de prueba SDDM no los habilita; nunca se apretaron), `foo greeter sync` con `pkexec` ni `foo-sddm enable` sobre `/usr/share/sddm` (prohibido en esta máquina), varios monitores, ni con Roboto Flex instalada: no está en esta máquina, así que artboard y tema caen a FreeSans; Qt elige la negrita para el peso 500 (Firefox elige la normal) y el reloj queda unos 6 px más arriba por las métricas de esa letra.

## Confirmado por la persona (2026-11-30)

Las iniciales del segundo usuario usan el rol `cyan_container` / `on_cyan_container` del tema (el que sumó el launcher, ADR 0016) en vez de `avatar_2`, que se sacó de `theme.conf`. `foo greeter sync` ya copia ese rol con los demás. El tercero sigue con `avatar_3`.
