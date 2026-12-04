# 0039 — Una segunda tipografía, monoespaciada, para las terminales y el código

- Estado: aceptada
- Fecha: 2026-12-03

## Contexto

`theme.font` es la letra de **toda la UI de foo** (Roboto Flex por defecto, [ADR 0007](0007-material-3-base.md)) y es proporcional. Se pidió poder elegir una fuente en Ajustes y que «quede establecida en todos lados», sobre todo en kitty y en neovim. Una proporcional no sirve ahí: una terminal dibuja una grilla de celdas del mismo ancho, y neovim dentro de la terminal usa la letra que le dé la terminal.

Lo que ya había: foo escribe un archivo suyo por app (`kitty/foo-theme.conf`, `foot/foo-theme.ini`, GTK y Qt) que la configuración de la persona incluye, y nunca toca esa configuración ([ADR 0010](0010-colors-for-gtk-qt-and-terminals.md)).

## Decisión

- **Dos tipografías, no una.** `theme.font` sigue siendo la de la UI. Se suma **`theme.mono_font`**, la monoespaciada de las terminales y el código. Se eligió esto antes que «una sola para todo» porque la misma letra no puede ser a la vez la de la UI y la de una terminal.
- **Por defecto está vacía**: foo no opina y cada app sigue con la suya. Así actualizar foo no le cambia la letra a nadie ni escribe el nombre de una familia que quizá no esté instalada.
- **Qué recibe la tipografía, si está elegida:**
  - **Kitty**: una línea `font_family` en `foo-theme.conf` (el archivo que ya se escribe y se recarga solo). No se escribe `font_size`: el tamaño sigue siendo el de `kitty.conf`.
  - **Neovim con interfaz gráfica** (Neovide, nvim-qt): `~/.config/foo/export/nvim.lua`, un archivo de la carpeta de foo, que el `init.lua` carga con `pcall(dofile, …)`. Fija `guifont` y **conserva el tamaño** que ya tuviera (`:h14`); sin tamaño usa 12. Con la tipografía vacía el archivo queda solo con comentarios, así que el `dofile` puede quedar siempre.
  - **Neovim dentro de una terminal** no recibe nada: usa la letra de la terminal, o sea la de kitty.
- **Un destino nuevo, `theme.targets.nvim`**, prendido por defecto. A diferencia de foot (apagado porque su archivo vive en `~/.config/foot`), este archivo vive en `~/.config/foo/export/` y no ensucia nada hasta que se lo carga. Sigue valiendo que `theme.apps` apagado no escribe ningún destino.
- **Qué no recibe, por ahora:** foot (su `font=` lleva el tamaño dentro, que foo no maneja), GTK, Qt y Zen. Se dejan afuera a propósito; no hay ninguna tipografía escrita «a medias».
- **El CLI**: `foo theme mono-font` muestra la actual, `mono-font list` las monoespaciadas instaladas (`fc-list :spacing=100`, sin emoji ni `Symbols`), `mono-font <familia>` la elige y `mono-font reset` vuelve a «sin elegir». Con `--json`: `{"mono_font": "…"}` y `{"fonts": […]}` (campos nuevos: el contrato no cambia). Un nombre raro (`a;b`) es un error y no se guarda; es la misma validación que `theme.font`, más el vacío.
- **Ajustes › Tema**: la fila «Tipografía de terminal y código», junto a «Tipografía», con un desplegable de «Sin elegir» más lo que dice `foo theme mono-font list` (así aparecen las Nerd Font que tenga la persona, sin una lista fija en el QML), y el interruptor «Neovim» en «Otras apps».
- **Textos**: ids nuevos en `es` y `en` (`settings-theme-mono-typeface*`, `settings-theme-nvim*`, `cli-*-mono-font*`, `config-theme-mono-font-invalid`). Los comentarios del archivo generado son de desarrollo, no interfaz, y van como los del resto de los archivos de `export`.

## Consecuencias

- Quien actualiza no ve ningún cambio hasta que elige una tipografía. Quien la elige ve kitty cambiar al instante (las kitty abiertas se recargan) y, para neovim gráfico, tiene que cargar una vez el archivo desde su `init.lua`.
- `theme.targets` pasa de cinco a seis claves; un archivo de configuración viejo toma `nvim: true`.
- `foo theme reset` también vuelve la tipografía monoespaciada a «sin elegir» (resetea todo `theme`).
- Para que se vean los íconos de los plugins de neovim hace falta una **Nerd Font**. foo no la instala ni la pide: `fooos install` sigue sin traer ninguna monoespaciada (la lista depende de lo que tenga la máquina).
- `kitty_conf` ahora recibe la tipografía (`kitty_conf(colors, mono_font)`).

## Cómo se probó

- `cargo test -p foo-config -p foo-cli -p foo-i18n`, con una casa temporal (nunca la real):
  - `theme.mono_font` por defecto vacía, `foo config set/get`, un nombre raro (`a;b`, salto de línea, comillas, 65 caracteres, no texto) da error y no se guarda, y poner la monoespaciada no toca `theme.font`;
  - `parse_mono_families`: sin repetidas, ordenada sin distinguir mayúsculas, sin emoji ni `Symbols`, sin nombres inválidos;
  - sin tipografía no hay `font_family` ni `guifont`; con tipografía kitty recibe `font_family` (y nunca `font_size`) y neovim `guifont`; una segunda pasada no cambia nada; vaciarla la saca de los dos archivos;
  - cada app recibe la tipografía solo si su destino está prendido; con todo prendido se escriben 12 archivos (antes 11), y con otro acento se reescriben 11 (`nvim.lua` no lleva colores);
  - los archivos de la persona (`kitty.conf`, `gtk.css`…) siguen byte por byte iguales;
  - los textos: catálogos completos en `es` y `en`, ningún texto en español suelto en el Rust, `catalogs.js` al día.
- El binario `foo` de verdad, con `HOME`, `XDG_CONFIG_HOME`, `XDG_RUNTIME_DIR` y `FOO_CONFIG` en una carpeta temporal: `mono-font list` (con y sin `--json`), elegir `Adwaita Mono`, un nombre inválido (sale con error y no cambia nada) y `reset`; los archivos que escribe y que `reset` los deja sin la tipografía.
- **Neovim real** (NVIM v0.12.7; `nvim --headless --clean`): `nvim.lua` se ejecuta sin errores; sin `guifont` previo deja `Adwaita Mono:h12`, con `Otra:h14` previo deja `Adwaita Mono:h14`, y cargado con `pcall(dofile, …)` como pide el `init.lua` también funciona.
- **Kitty real** (0.51.1; su propio cargador: `kitty +runpy`, sin abrir ventanas): un `kitty.conf` con `font_size 12` e `include foo-theme.conf` da `font_family = Adwaita Mono`, `font_size = 12.0` y los colores del tema.

- **La UI de verdad** (`food` y la shell dentro de un niri anidado y aislado, con el `foo` de desarrollo y una casa temporal): Ajustes › Tema muestra la fila «Tipografía de terminal y código» (en «Sin elegir») y el interruptor «Neovim» sin cortes ni solapes, en español y con el pseudo-idioma `en-XA` (ahí la descripción de la fila nueva se trunca con «…», como la de «Tipo de esquema»); el desplegable abierto lista «Sin elegir» y las monoespaciadas de `foo theme mono-font list` (`Adwaita Mono`, `FreeMono`).

**No se probó:**
- **Elegir una fuente desde el desplegable de Ajustes** y ver que llegue a `config.json` y a los archivos: el niri anidado no permite mover el mouse, así que el desplegable se abrió con el teclado y no se confirmó ninguna opción. Lo que sí se probó es la misma orden por el CLI (`foo theme mono-font <familia>`), que es lo que el selector ejecuta. Tampoco se miró el modo claro.
- Una kitty abierta recibiendo el `SIGUSR1` y cambiando de letra en pantalla (regla del proyecto: no se le manda nada a una kitty real). Se probó qué archivo se escribe y cómo lo lee kitty, no el redibujado.
- Neovide ni nvim-qt (no están instalados): se probó que Neovim acepta y conserva `guifont`, no cómo lo dibuja cada interfaz.
- Una Nerd Font de verdad: en la máquina de desarrollo solo hay `Adwaita Mono` y `FreeMono`.
