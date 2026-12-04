# 0041 — Una sola ventana centrada en el medio de la pantalla

- Estado: aceptada
- Fecha: 2026-12-04

## Contexto

`compositors/niri/foo-layout.kdl` fijaba `center-focused-column "never"`, que es el comportamiento por defecto de niri: al enfocar una columna no se centra nada especial. Con **una sola ventana** abierta en una workspace, eso la dejaba pegada al borde de la pantalla (al inicio) en vez de en el medio.

La persona pidió que, si es una sola ventana la que está en pantalla, esta salga centrada en el medio.

## Decisión

- Agregar `always-center-single-column` al bloque `layout` de `compositors/niri/foo-layout.kdl`, junto a `center-focused-column "never"` (que se mantiene: el flag centra «a secas», sin importar ese setting).
- Con **varias columnas** visibles (columnas con `preset-column-widths`, `Mod+Ctrl+Space` del lanzador con `--beside`, expulsar/columnas) no hay centrado especial: cada columna ocupa su lugar como antes.

## Consecuencias

- Una sola ventana en una workspace → centrada en el medio de la pantalla, al abrirla o al enfocarla.
- Quien ya tenía `~/.config/niri/config.kdl` creada por `food` no la pisa con la nueva versión: hay que borrarla o re-correr `fooos setup` (mismo camino que el cambio de los 8 px, ADR 0029).
- Quien actualiza desde `fooos setup` / `fooos install` recibe el archivo nuevo en el include.

## Cómo se probó

- `niri validate` con `always-center-single-column` en un config de prueba: válido (niri 26.04).
- `tools/check-niri.py`: sin teclas repetidas y los tres archivos validan, incluida la config de sistema.

**No se probó:**

- La posición real en una sesión: no se tocó la sesión de la persona (regla del repo) ni se armó un niri anidado para mirarla.
- Cómo se ve con varias columnas o al cambiar de workspace con una sola ventana.
- `cargo test`: no se puede correr en esta máquina (no hay `cargo`; la corre la CI).
