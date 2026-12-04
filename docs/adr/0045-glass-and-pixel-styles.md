# 0045 — Estilos visuales: vidrio y pixel art, aparte de los colores

- Estado: aceptada
- Fecha: 2026-12-04

## Contexto

La persona pidió dos estilos nuevos para toda la UI, **liquid glass** y **pixel art**, que se puedan elegir y que cambien todo el escritorio de una vez, como hace Omarchy con sus temas (de Omarchy, ideas y nunca código). No había ninguna decisión anterior sobre esto, ni en el repo ni en las notas. El canvas de diseño ya tenía una versión «Liquid Glass» de cada artboard (`*Glass.dc.html`), con una paleta propia: fondo de degradados, texto blanco, desenfoque de 28 px y radios de 28 a 36. Del pixel art no había nada.

La persona aprobó esta propuesta (2026-12-04):

1. un eje nuevo, `theme.style`, aparte del color;
2. artboards de pixel art en el canvas, para revisarlos antes de pasarlos a código;
3. todos los módulos menos el greeter (SDDM) y el dibujo de los foodies.

## Decisión

- **`theme.style`: `material` (por defecto), `glass` o `pixel`.** Es una clave de la configuración (`ThemeStyle` en `foo-config`) y no es un tema de colores: los colores siguen saliendo de `theme.name` o del fondo de pantalla, así que «vidrio + Nord» o «pixel art + verde» valen. Un estilo que no existe es un error y no se guarda.
- **Por terminal:**
  - `foo theme style [list | material | glass | pixel | reset]`, con `--json` (`{"style": …}`; `list` da `{"styles": […], "current": …}`).
  - `foo theme --json` suma el campo `style`. Solo se suma: el contrato no cambia.
- **En Ajustes › Tema › Apariencia:** «Estilo», un control segmentado (Material · Vidrio · Pixel art) que corre `foo theme style`.
- **En la UI**, un singleton nuevo, `shell/Style.qml`, que `shell.qml` alimenta con `theme.style`. Todo pasa por él:
  - **Esquinas:** cada `radius` de la UI pasa por `Style.r(px)`. En pixel art da 0; en vidrio, ×1,25 (el artboard de vidrio usa 36 donde Material usa 28). Las orejas cóncavas del notch no se dibujan en pixel art.
  - **Superficies translúcidas (vidrio):** `Theme.qml` les baja la opacidad a `surface` y a sus containers. La calcula color por color (`glassy`): es la más baja, desde 0,6, que deja el texto secundario (`dim`) y el acento con contraste ≥ 4,5:1 en el peor caso, con blanco puro detrás de una superficie oscura o negro puro detrás de una clara.
    - Con los temas de foo da entre 0,72 y 0,86 en oscuro y entre 0,86 y 0,98 en claro.
    - Los colores de texto, el acento y los containers de color quedan opacos.
  - **Desenfoque de lo de atrás (vidrio):** lo hace niri. niri 26.04 implementa `ext-background-effect-v1` y Quickshell 0.3.2 lo expone como `BackgroundEffect.blurRegion`.
    - Cada ventana de foo pide el desenfoque solo en sus paneles, con su radio: cápsulas, notch, franja y tarjeta de la barra; launcher; tarjetas de notificación; OSD; dock; barra de capturas; menú de energía; visor de fondos; bienvenida; polkit; ajustes (la ventana entera).
    - La mitad del notch contra el borde de la pantalla se suma recta, para que sus esquinas no queden sin desenfoque.
    - **La región se pone recién cuando el panel terminó de entrar.** Quickshell toma la posición del ítem en ese momento y no sigue las animaciones de entrada (`Translate`/`Scale`). En el niri anidado, con la región puesta desde el principio, quedaba corrida 12 a 30 px en el launcher, el menú de energía y las notificaciones. El OSD escondido no pide desenfoque.
    - **`compositors/niri/foo-rules.kdl` apaga «xray»** en las capas de foo (`layer-rule { match namespace="^foo-"; background-effect { xray false } }`). Con xray, que es lo que niri hace por defecto, el desenfoque muestra solo el fondo de pantalla; así muestra también las ventanas que quedan detrás, como el artboard. No hace falta un bloque `blur {}`: lo probamos con y sin él y se ve igual.
  - **Bordes y sombras:** el panel de afuera de cada módulo lleva `StyleEdge` y `StyleShadow`, y las sombras suaves se apagan en pixel art.
    - `StyleEdge` dibuja, en vidrio, 1 px blanco al 32 % y un reflejo arriba; en pixel art, 2 px de `outline`.
    - `StyleShadow` es la sombra dura del pixel art: la misma forma corrida 4 px, color `surfaceContainerLowest`, sin desenfoque.
  - **Letra:** en pixel art, **Pixelify Sans** (OFL, de google/fonts). No está en los repositorios de Arch, así que viene con foo: `packaging/fonts/pixelify-sans/` (la letra variable y su `OFL.txt`), y el paquete la instala en `/usr/share/fonts/foo/` con la licencia en `/usr/share/licenses/foo-shell/`. El `license` del PKGBUILD suma `OFL-1.1`. Si igual falta, `Fonts.qml` sigue con la de siempre y Ajustes lo avisa.
    - **Solo en los títulos y los números grandes, desde 20 px** (decisión de la persona, 2026-12-04). En chico sus dígitos se confunden (ver «Cómo se probó»), así que el resto del texto sigue con la letra de siempre (`theme.font`). Un texto que puede ser grande pide la letra por tamaño, `Fonts.face(px)`: los títulos de Ajustes (`m3/Label`), el reloj del bloqueo, los del menú de energía y la bienvenida, las letras de los íconos que faltan y el texto de la barra cuando es grande.
    - **El peso no pasa de Medium.** Es una letra variable y Qt 6.12 no elige su peso por número: de 600 para arriba la engrosa a la fuerza y le tapa los huecos. Con ella, `Fonts.weight(w, px)`/`Fonts.style(w, px)` usan sus estilos con nombre (Regular o Medium), y un `bold` grande pasa por `Fonts.strong(px)`/`Fonts.strongStyle(px)`.
    - **Sin ligaduras** (`Fonts.features(px)`): su «fi» es un solo dibujo que parece una «Ä».
    - Con cualquier otro estilo no cambia nada: las 90 hojas de Material dan las mismas imágenes, píxel por píxel (menos el reloj, que avanza).
    - `tools/style-sheets.sh` la lee de `packaging/fonts/` (con `tools/with-fonts.sh`), así las hojas la dibujan aunque foo no esté instalado.
  - **Íconos:** en pixel art, puntas y uniones rectas y sin suavizado.
  - **Movimiento:** lo que entra usa `Motion.easeIn`. En vidrio es un rebote corto (`OutBack`, como el artboard); en pixel art, lineal.
  - **Foco visible:**
    - vidrio: 3 px del color del texto, que se ve sobre cualquier cosa;
    - pixel art: 2 px del primario, sin redondeo;
    - Material: igual que antes.
    - Lo siguen los controles de Ajustes (`m3/Control`), el launcher, el dock, la barra de capturas, el menú de energía y el panel de agentes.
- **Las hojas de prueba toman el estilo:**
  - `FOO_STYLE=glass tools/<x>-sheet.sh …` corre cualquier hoja en ese estilo; `tools/style-sheets.sh <carpeta>` corre todas en los tres.
  - En vidrio y pixel art dibujan detrás un fondo de mentira (`shell/SheetStyle.qml`), con una franja blanca para ver el peor caso del contraste.
- **Pixel art en el canvas:** `MainPixel`, `LauncherPixel`, `TopbarPixel` y `SettingsPixel`, con los roles de `foo-green`, la grilla de 4 px, bordes de 2 px, sombra dura de 4 px, Pixelify Sans, barras segmentadas, lo seleccionado en `primary` y `steps(3)`. La persona los aprobó (2026-12-04) y la UI los sigue:
  - **Esquinas escalonadas** en los paneles grandes: un escalón de 4 px en cada esquina (`Style.stepped()`), con el borde de 2 px y la sombra de 4 px siguiendo la misma forma. Un Rectangle no puede recortar sus esquinas, así que en pixel art el panel queda transparente y su fondo lo dibuja `StyleShadow` (`fill`), con un `Shape` sin suavizado. Van así las tarjetas de Ajustes, el launcher, el menú de energía, las notificaciones, el OSD, el dock, la barra de capturas, los menús contextuales, el visor de fondos, la bienvenida, el polkit y el notch (este sin escalón del lado de la pantalla). Las cápsulas de la barra y los botones quedan rectos, con sombra de 2 px.
  - **Barras en bloques** (`PixelBlocks`): bloques separados por 2 px en el volumen y el micrófono (20), el uso del sistema (25), el progreso de la música (30), los deslizadores de Ajustes, la barra de cada aplicación en Sonido, la vista previa de Temas y el OSD. Sin tirador.
  - **Lo elegido en `primary` lleno**, con su texto en `onPrimary`: la fila, la celda y la pestaña del launcher, la página de Ajustes y los botones segmentados. Con el mouse encima, lo no elegido pasa a `secondaryContainer` en Ajustes y en los segmentados; en el launcher sigue transparente.
  - **El hundido al apretar** (`Style.press()`): los botones de Ajustes (`m3/Control`, con sombra de 2 px que se va al apretar), los del launcher, la barra, las notificaciones, los mosaicos y botones del menú de energía y los mosaicos rápidos se corren 2 px abajo y a la derecha mientras se aprietan.
  - **`steps(3)` y 120 ms**: en pixel art, `Motion.emphasized` y `Motion.curve` son una curva de tres saltos (tramos casi verticales de `Easing.BezierSpline`) y `Motion.cap()` topea en 120 ms lo que pasa por `Motion` (con `animations.speed` por debajo de 100, `Motion.ms()` lo estira igual que siempre). Lo que entra y sale (launcher, menús, polkit, menú de energía, visor, bienvenida) usa esa curva. Excepción: la bienvenida entra en `Motion.welcomeMs * 2` (240 ms a velocidad normal) y su cambio de página sigue con `InCubic`/`OutCubic`, sin saltos.

## Consecuencias

- Un solo control cambia toda la UI y se combina con cualquier tema de colores. El cambio se ve en vivo, sin reiniciar nada.
- **El vidrio en los temas claros es casi opaco** (0,86–0,98): con negro detrás, más transparencia deja el texto gris por debajo de 4,5:1. En los oscuros se nota mucho más.
- Cinco temas que no son de foo (`nord`, `gruvbox`, `rose-pine`, `tokyo-night` y `catppuccin-mocha`) ya tienen el texto secundario por debajo de 4,5:1 **sin vidrio** (de 3,3 a 4,4 sobre `surface`). En vidrio esas superficies quedan opacas, así que no empeoran, pero el problema de esos temas sigue ahí.
- Los menús contextuales (dock y launcher) no tienen su propia región de desenfoque: se desenfoca lo que queda debajo del panel que los contiene.
- En pixel art, niri igual redondea las ventanas, porque `theme.radius` es aparte del estilo.
- Mientras un panel entra animado no tiene desenfoque: aparece cuando termina de entrar (220 a 340 ms).
- Un `radius` nuevo en la UI tiene que pasar por `Style.r()`. Si no, ese elemento queda redondo en pixel art.
- El greeter (SDDM) y el dibujo de los foodies no cambian con el estilo.

## Cómo se probó

- `cargo test` de `foo-config`, `foo-cli` y `foo-i18n`:
  - sin configuración, el estilo es `material`;
  - `glass` y `pixel` se guardan;
  - `neon` es un error y no se guarda;
  - `get("theme.style")`, y el id de cada estilo, ida y vuelta por JSON;
  - los catálogos y el módulo QML al día.
- **En un niri anidado y aislado** (subagente `foo-screenshots`), con food, foo y foo-shell del worktree y una kitty detrás de los paneles.
  - En vidrio, niri desenfoca lo que está detrás de las cápsulas, el notch, el launcher, el OSD, el dock y los ajustes; en Material, los mismos paneles son opacos.
  - Ahí aparecieron los desfasajes de la región durante la entrada y el OSD escondido que seguía desenfocando, y se corrigieron.
  - No hubo errores de QML en el log, tampoco al cambiar de estilo con el launcher abierto.
  - Las capturas de cada módulo en los tres estilos están en `docs/media/styles/<estilo>/`. El menú de energía y el bloqueo salen de las hojas offscreen: el de la sesión muestra el usuario y la máquina de verdad, y niri no guarda capturas con la sesión bloqueada.
- `niri validate` y `tools/check-niri.py` con la regla nueva.
- Pixelify Sans en las hojas de pixel art y en el niri anidado: se dibuja en todos los módulos, con tildes, «ñ», «¿» y «¡», sin textos cortados.
  - **En todos los textos, la letra se leía mal en chico.** En el niri anidado, a los tamaños de la barra y de los paneles (11 a 15 px), el 2 y el 5 se leían como 8 y la C como O: el reloj «14:43» parecía «14:48», el OSD «62 %», «68 %», y «CPU», «OPU». Con el negrito que inventa Qt era peor, y bajar el peso a Medium no alcanzó. Recién desde unos 20 px se distinguen: por eso va solo en los títulos.
  - En las hojas, con el cambio: «Configuración» y «Temas» en Pixelify Sans, sin la ligadura, y el resto en Roboto Flex.
  - En el niri anidado, con el cambio: el reloj, el calendario, la campana, el OSD, «CPU» y «Ctrl+1/2/3» se leen bien; «Configuración» y «Temas» van en Pixelify Sans. Esas capturas de pixel art se sacaron con el bus del sistema cortado (para que el agente de polkit de la shell anidada no intente registrarse en el de la sesión real), así que su barra no muestra la red ni el Bluetooth.
- **Los artboards de pixel art en la UI:**
  - Las hojas en los tres estilos: 90 por estilo, sin errores ni advertencias de QML (también los binding loops). Las de Material dan las mismas imágenes que antes, píxel por píxel (menos el reloj, que avanza).
  - En el niri anidado: escalones de 4 px con borde y sombra que los siguen en el launcher, las notificaciones, el OSD, el dock, la barra de capturas, el notch (sin escalón del lado de la pantalla) y las tarjetas de Ajustes; las cápsulas rectas con sombra de 2 px; lo elegido en `primary` con texto legible; el OSD en bloques de 2 px de separación. Con un puntero virtual, el botón del launcher apretado se corre exactamente 2 px abajo y a la derecha.
- Las seis hojas de prueba (menú de energía, launcher, barra, notificaciones y OSD, dock/capturas/bloqueo y ajustes), offscreen con `qml6`, en los tres estilos (`tools/style-sheets.sh`): 90 capturas por estilo, sin errores ni advertencias de QML.
- **Contraste del vidrio:** una copia en Python de `glassy` sobre los 17 temas que vienen con foo, para los seis roles translúcidos, con blanco o negro puro detrás.
  - Todos los temas de foo dan ≥ 4,6:1 para `dim` y para el acento.
  - Los cinco temas de terceros quedan opacos, por lo de «Consecuencias».

**No se probó:**
- Con capturas, el salto de `steps(3)`: es movimiento, y las capturas son quietas.
- En el niri anidado, el volumen y el micrófono del notch, el menú de uso del sistema, el progreso de la música y los menús contextuales en pixel art (en las hojas sí).
- El desenfoque en la sesión real (solo en el niri anidado) y lo que cuesta en GPU sin «xray».
- El bloqueo en vidrio dentro de niri (se ve con la hoja offscreen).
- Pixelify Sans instalada por el paquete en una máquina: se probó con las hojas, que la leen de `packaging/fonts/`, y con `makepkg` (que el paquete la trae), no con `pacman -U`.
- La transición en vivo de un estilo a otro con la UI abierta.
- Un monitor con escala fraccionaria (los bordes de 2 px y la grilla de 4 en pixel art pueden quedar borrosos).
- Que la región siga bien cuando el launcher cambia de alto al cambiar de pestaña.

## Pendiente

- En pixel art, las animaciones con una duración escrita a mano (`duration: 200`, unas 30, sobre todo cambios de color al pasar el mouse y los foodies) no pasan por `Motion.cap()`: las que usan otra curva siguen suaves, y las que usan `Motion.emphasized` van a saltos pero con su duración de siempre (el launcher, 380 y 200 ms; la barra, 320 ms; el cambio de fondo de pantalla en `Wallpaper.qml`, 650 ms).
- El escalón del notch cuando la barra va a la izquierda o a la derecha: hoy se escalonan todas sus esquinas, también las del lado de la pantalla.
