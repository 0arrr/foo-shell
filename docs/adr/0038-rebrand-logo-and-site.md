# 0038 — Nueva identidad: «foo» y la manito, y la página al estilo de omarchy.org

- Estado: aceptada
- Fecha: 2026-12-03
- Sustituye el ícono 福 de la página; la página del proyecto (`site/`) sigue construyéndose con `site/build.py` y publicándose con `.github/workflows/pages.yml`.

## Contexto

El instalador de foo para CachyOS ([cachyos-min-install](https://github.com/0x0ar/cachyos-min-install), `tui-foo.sh`) ya tenía una marca propia: la palabra `foo` en píxeles de dos columnas, con degradado azul → violeta, y una manito de píxeles 🤘 con degradado naranja → rosa. foo, en cambio, usaba el ícono 福 sobre un cuadrado verde azulado, que ya no tenía que ver con el nombre. La persona pidió usar **la misma marca en todos los lugares donde foo muestre un logo** y dejar la página «parecida a la de Omarchy».

## Decisión

1. **El logo es el del instalador**, sin retocar: los mismos píxeles y los mismos colores (`#7aa2f7` → `#bb9af7` para la palabra; `#ff9e64` → `#f7768e` con contorno `#1b0e12` y sombra `#5a3040` para la manito). Lo genera `tools/make-logo.py` a SVG (sin dependencias) en `branding/` (`foo-logo.svg`, `foo-mark.svg`, `foo-banner.svg`) y en `site/assets/` (logo, favicon y el fondo de cuadraditos de la portada). Si cambia el dibujo, se cambia en `tui-foo.sh` y acá.
2. **La página toma ideas de omarchy.org, no su código ni sus textos**: siempre oscura (como el instalador), tipografía monoespaciada en la barra y los títulos, una portada con el logo grande sobre un campo de cuadraditos, una pastilla de novedades, los botones de instalar y el comando `curl` a la vista, y secciones cortas (capturas, la terminal, los caminos de instalación, las decisiones). El texto largo de la guía queda en una tipografía sin serifa para leerse cómodo. Los colores son los del logo (Tokyo Night), no el verde de omarchy.
3. **La portada deja de ser la introducción de la guía**: `index.html` la arma `home()` en `site/build.py`; la introducción pasa a `guide/index.html`. El resto de las páginas (guía, referencia, ADR) comparten la barra de arriba y los colores nuevos.
4. **El tema por defecto de la shell no cambia** (verde, ADR 0024): este cambio es de marca y de página, no de los colores de la interfaz.

## Consecuencias

- Todos los logos salen de un solo script y de los píxeles del instalador; no hay PNG a mano.
- El fondo de cuadraditos y el favicon son SVG: la página sigue sin JavaScript obligatorio ni dependencias en el navegador.
- Se pierde el modo claro de la página (antes seguía al sistema).
- La portada copia cuatro capturas de `docs/media/` a `assets/shots/`: si se renombran allá, `build.py` falla en vez de publicar sin imágenes.
- Queda sin usar la marca dentro de la shell (QML): la bienvenida, el inicio de sesión (SDDM) y «Acerca de» no muestran un logo hoy; sumarlo es otro cambio.

## Cómo se probó

- `python site/build.py --check`: 81 páginas, ningún enlace roto; la portada se probó a mano y los destinos de sus enlaces existen en `_site/`.
- La portada, una página de la guía y el pie, vistos en el navegador del panel (ancho angosto) contra un servidor local.
- Los SVG se rasterizaron con `rsvg-convert` y se compararon a ojo con la salida del instalador.

**Qué no se probó:** la página ya publicada en GitHub Pages (el flujo corre al fusionar), el aspecto en anchos grandes y en celulares reales, Safari, impresión, y el logo sobre un fondo claro (el del README lleva su propio fondo oscuro).
