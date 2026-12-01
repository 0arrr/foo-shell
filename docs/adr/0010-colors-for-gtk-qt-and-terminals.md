# 0010 — Los colores de foo para GTK, Qt, kitty y foot, uno por uno

- Estado: aceptada
- Fecha: 2026-11-30

## Contexto

foo ya escribía sus colores para otras apps (`crates/foo-config/src/export.rs`): el borde y las esquinas de las ventanas de niri (`~/.config/foo/export/niri.kdl`), el prompt de las shells y Zen Browser, todo detrás de un solo interruptor, `theme.apps`.

El artboard de Ajustes (`Settings.dc.html`, página «Temas») tiene una tarjeta «Otras apps» con un interruptor general, «Aplicar a GTK, Qt y terminal», y uno por destino: «GTK 3 y 4 (libadwaita)» (Archivos, Configuración de GNOME, apps GTK), «Qt 5 y 6» (necesita qt5ct / qt6ct), «Kitty» (se recarga sola), «Foot» y «Bordes de ventanas» (el anillo de la ventana activa con el color primario). Faltaban GTK, Qt y las terminales, y no había forma de elegir a cuáles.

La regla de siempre ([ADR 0005](0005-niri-config-from-this-machine.md) y el `niri.kdl`): foo no pisa la configuración de la persona; escribe archivos suyos y la persona los incluye.

## Decisión

- **`theme.apps` es el interruptor general** (no cambia: `true` por defecto). Apagado, no se escribe nada fuera de la carpeta de foo, tampoco lo de `theme.targets`.
- **`theme.targets`**, un interruptor por destino, con `foo config get/set` como cualquier clave: `gtk` (`true`), `qt` (`true`), `kitty` (`true`), `foot` (`false`: es menos común y así no aparece un archivo que nadie incluye) y `borders` (`true`). Un archivo de configuración viejo, sin `targets`, toma estos valores; uno a medias completa el resto. Una clave desconocida adentro es un error (como en el resto de la configuración).
- **Un archivo de foo por app**, con los roles de Material 3 ya resueltos (los que el tema no trae se calculan):
  - **GTK**: `~/.config/gtk-3.0/foo.css` y `~/.config/gtk-4.0/foo.css`, con los colores con nombre de libadwaita (`window_bg_color`, `view_bg_color`, `headerbar_*`, `sidebar_*`, `card_*`, `dialog_*`, `popover_*`, `accent_*`, `destructive_*`, `success_*`, `warning_*`, `error_*`…) en `@define-color`. El de GTK 4 repite los mismos como variables de CSS (`:root { --window-bg-color: … }`), porque libadwaita 1.6 (GTK 4.16) pasó a leer variables. El de GTK 3 suma los nombres viejos de Adwaita (`theme_bg_color`, `theme_selected_bg_color`, `borders`…), que usan `adw-gtk3` y muchas apps. Reparto: ventana = `base` (M3 `surface`), vista = `surface_container_lowest` (como Adwaita, más oscura en oscuro y blanca en claro), barra de título y tarjetas = `surface_container`, barra lateral = `surface_container_low`, diálogos y menús = `surface` (M3 `surface_container_high`), acento = `primary`/`on_primary`, destructivo y error = `error`/`on_error`; éxito y aviso salen del verde y el amarillo de la paleta de la terminal (el tema no trae esos colores). La persona agrega `@import 'foo.css';` a su `gtk.css`.
  - **Qt**: un esquema de colores de qt5ct y qt6ct, `~/.config/qt5ct/colors/foo.conf` y `~/.config/qt6ct/colors/foo.conf` (`[ColorScheme]` con `active_colors`, `disabled_colors` e `inactive_colors`, un `#aarrggbb` por rol de `QPalette` en su orden: 21 en Qt 5, 22 en Qt 6 con `Accent`). Deshabilitado = el texto a media opacidad, como M3. La persona lo elige en qt5ct/qt6ct (Paleta personalizada › `foo`), que es quien escribe `qt5ct.conf`.
  - **Kitty**: `~/.config/kitty/foo-theme.conf` (texto, fondo, selección = `primary_container`, cursor y enlaces = `primary`, pestañas = `secondary_container`, bordes y `color0`–`color15`). La persona agrega `include foo-theme.conf` a `kitty.conf`.
  - **Foot**: `~/.config/foot/foo-theme.ini`, solo la sección `[colors]` (sin `#`, como quiere foot; el cursor queda el de foot, que invierte texto y fondo). La persona agrega `include=~/.config/foot/foo-theme.ini` en `[main]` de `foot.ini`.
- **Los 16 colores de terminal** salen del tema: grises de las superficies y el texto (en claro, al revés), rojo = `danger`, y verde, amarillo, azul, magenta y cian con su tono de siempre (para que `ls`, `git` o `diff` signifiquen lo mismo), la saturación del acento (entre 0.45 y 0.8) y un 12 % de su color; cada uno se corre hacia el blanco (o el negro, en claro) hasta tener contraste 4.5 sobre el fondo. Los brillantes, un 25 % más hacia el blanco (o el negro).
- **`borders` apagado** saca de `niri.kdl` el `border { off }` y el `focus-ring`, y deja la separación y las esquinas: foo deja de opinar sobre los bordes y quedan los de la configuración de niri de la persona (si no dice nada, los de niri). No se escribe `focus-ring { off }` porque eso también sería pisarle la configuración.
- **Kitty se recarga sola**: después de escribir de verdad (`export::apply`, que llaman `food`, `foo theme …` y `foo wallpaper …`, y `foo theme export`) y solo si su archivo cambió, foo le manda `SIGUSR1` (con `kill -s USR1`) a los procesos `kitty` cuyo entorno dice que leen la configuración de esa misma carpeta (`KITTY_CONFIG_DIRECTORY`, si no `$XDG_CONFIG_HOME/kitty`, si no `~/.config/kitty`). Así una casa de prueba nunca toca una kitty real, ni al revés, y los procesos de otra persona no se pueden leer. El informe de `foo theme export --json` suma el campo `reloaded` (`["kitty"]`): agregar un campo no rompe el contrato.
- **El esquema claro/oscuro de GNOME** (`org.gnome.desktop.interface color-scheme`, que leen libadwaita y los portales) es una preferencia del escritorio: foo **no** la cambia al cambiar los colores. La cambia `foo theme color-scheme` (`prefer-dark` o `prefer-light`, según qué tan oscuro es `base`, con `gsettings`), un comando que corre la persona. Sale en `--json` como `{"color_scheme": …}`.
- **El código**: el contenido de cada archivo está en `crates/foo-config/src/export/apps.rs` (funciones puras: `gtk_css`, `qt_conf`, `kitty_conf`, `foot_ini`, `ansi`, más `kitty_pids` sobre una carpeta `/proc` cualquiera); `export.rs` decide qué se escribe (`sync`, que no recarga nada) y qué se hace de verdad (`apply`/`export_now`, que además recargan kitty).

## Consecuencias

- Quien ya tenía foo ve aparecer, la próxima vez que cambien los colores, los archivos de GTK, Qt y kitty (los tres vienen prendidos). No cambian nada hasta que los incluye; [themes.md](../themes.md#otras-apps) dice cómo.
- Las kitty abiertas cambian de colores al instante. Si la persona tiene otro tema en `kitty.conf` después del `include`, gana el suyo.
- Las apps GTK y Qt toman los colores al abrirse de nuevo (no hay recarga en caliente).
- `foo theme export` ahora respeta `theme.targets` (sigue escribiendo aunque `theme.apps` esté apagado, porque se pide a mano).
- La UI de Ajustes (la tarjeta «Otras apps») lee y escribe `theme.apps` y `theme.targets.*` con `foo config`; la hace otro cambio, en `shell/`.

## Cómo se probó

- `cargo test --workspace`: con un `Env` que apunta a una casa temporal (nunca la real):
  - los valores por defecto de `theme.targets`, `foo config set/get theme.targets.*`, una clave desconocida o un valor que no es booleano dan error, y un archivo viejo o a medias se completa;
  - con todo prendido se escriben los seis archivos (más `niri.kdl` y los prompts), una segunda vez no cambia nada y con otro acento se reescriben todos;
  - los archivos de la persona (`gtk.css`, `kitty.conf`, `foot.ini`, `qt6ct.conf`) quedan byte por byte iguales y no se crean si no existían;
  - un destino apagado no escribe nada (ni crea su carpeta); foot viene apagado; `theme.apps` apagado no hace nada;
  - `borders` apagado: `niri.kdl` sin `border` ni `focus-ring`, con la separación y las esquinas;
  - el contenido: los nombres de libadwaita con los colores exactos del tema `foo` (y del claro), las variables de CSS solo en GTK 4, los nombres viejos solo en GTK 3; 21/22 colores `#ffrrggbb` en qt5ct/qt6ct con los roles en su lugar; kitty y foot con los 16 colores y foot sin `#`;
  - los colores de terminal de **todos** los temas que vienen con foo tienen contraste ≥ 4.5 sobre el fondo;
  - `kitty_pids` sobre un `/proc` de mentira: elige solo los `kitty` cuya configuración es esa carpeta (por `HOME`, `XDG_CONFIG_HOME` o `KITTY_CONFIG_DIRECTORY`), no otros procesos ni otras casas.
- `foo theme export` (el binario) con `HOME`, `XDG_CONFIG_HOME` y `FOO_CONFIG` en una carpeta temporal: escribió los 11 archivos ahí, una segunda vez `"written": []`, y `"reloaded": []` (ninguna kitty real coincide con esa casa).
- `kitty.conf` temporal con `include foo-theme.conf`, cargado con el propio cargador de kitty (`kitty +runpy`, sin abrir ventanas): sin errores, con los colores esperados.
- `foo.css` de GTK 3 cargado con el analizador de CSS de GTK 3 (`gtk_css_provider_load_from_path`, un programa de prueba): 0 errores.

**No se probó:**
- Ninguna app de verdad con los colores: ni GTK 4 / libadwaita (no están instalados en la máquina de desarrollo; tampoco se pudo comprobar que libadwaita 1.6+ tome las variables desde `gtk.css` ni que las versiones anteriores ignoren sin quejarse el bloque `:root`), ni apps GTK 3, ni qt5ct/qt6ct (no instalados: el formato y la cantidad de colores siguen el formato conocido de sus esquemas, sin haberlos cargado; en particular, que un qt6ct compilado con Qt anterior a 6.6 acepte 22 colores), ni foot (no instalado).
- La recarga de kitty de verdad: no se le mandó ninguna señal a una kitty real (regla del proyecto); solo se probó qué procesos se elegirían.
- `foo theme color-scheme`: no se corrió `gsettings` (cambiaría el escritorio real).
- La tarjeta «Otras apps» de Ajustes (la hace otro cambio).
