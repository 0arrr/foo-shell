# 0029 — Separación de 8 px entre ventanas en niri

- Estado: aceptada
- Fecha: 2026-12-02

## Contexto

La separación entre ventanas de niri era de 4 px ([ADR 0005](0005-niri-config-from-this-machine.md), traída de la máquina de desarrollo). La persona pidió un poco más de aire entre ventanas.

El número estaba escrito en dos lugares: en `compositors/niri/foo-layout.kdl` y en el `niri.kdl` que genera `foo theme export` (`crates/foo-config/src/export.rs`). Este último se incluye al final de la config de niri, así que es el que manda: cambiar solo el `.kdl` del repo no habría hecho nada.

## Decisión

- La separación pasa a **8 px** (`gaps 8`): el doble de antes, y la mitad de los 16 que trae niri por defecto.
- El valor vive en la constante `NIRI_GAPS` de `foo-config`, que usa el export. `foo-layout.kdl` lo repite (niri no tiene variables) con un comentario que apunta a la constante, y una prueba de `foo-config` exige que coincidan.

## Consecuencias

- Quien actualiza recibe los 8 px cuando `foo` vuelve a escribir el `export/niri.kdl`: al arrancar `food` en niri o al cambiar el tema. No hace falta `fooos setup` ni tocar su `config.kdl`. La copia vieja de `foo-layout.kdl` en `~/.config/niri/` sigue diciendo 4, pero el export va después y la pisa.
- Cada columna es unos píxeles más angosta.

## Cómo se probó

- Pruebas de `foo-config`: el export escribe `gaps 8` (con y sin anillo de foco) y `foo-layout.kdl` coincide con `NIRI_GAPS`.
- `niri validate` con los tres archivos de foo.
- En un **niri anidado** con dos kitty, lado a lado: la separación entre ventanas y contra la barra pasó de 4 a 8 px (captura comparada con la de antes).
- **No se probó:** la actualización en una sesión real (que `food` reescriba el export y niri lo tome sin reiniciar) ni cómo se ve con varios monitores o con una pantalla chica.
