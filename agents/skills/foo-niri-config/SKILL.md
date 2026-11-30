---
name: foo-niri-config
description: Atajos de teclado, reglas de ventanas y layout de niri en foo Shell: cambiarlos en el repo (compositors/niri/), o traer los que la persona usa en su máquina (~/.config/niri) y convertirlos en la configuración que instala foo, sin teclas repetidas y validado con niri validate. Usala para cualquier pedido sobre atajos, bindings, reglas de ventanas, gaps, columnas o la config de niri que deja foo.
---

# La configuración de niri de foo

## Cómo está armada

`compositors/niri/` trae archivos que el `config.kdl` de la persona incluye **al final**:

| Archivo | Qué tiene |
|---|---|
| `foo-binds.kdl` | Atajos: los de foo (`spawn "foo" …`) y los de niri que foo deja por defecto |
| `foo-rules.kdl` | Reglas de ventanas (`window-rule`) |
| `foo-layout.kdl` | Layout: gaps, columnas, foco |
| `~/.config/foo/export/niri.kdl` | Colores y radio de esquinas, **generado** por `foo theme export` (no va al repo) |

`docs/keybindings.md` tiene la tabla de atajos para personas. `fooos setup` (y `fooos install`, sobre la config por defecto de niri) copia los tres archivos a `~/.config/niri/`, comenta en `config.kdl` con `// foo:` las líneas cuyas teclas redefine foo y los `include` viejos, agrega los `include` al final y guarda copia en `config.kdl.foo-backup` (`install/fooos/src/niri.rs`).

## Traer la configuración de una máquina

1. **Leer sin tocar:** `~/.config/niri/config.kdl` y **todo lo que incluye**. Nunca escribas en la `~/.config/niri` real.
2. **Clasificar** cada `bind`, `window-rule` y bloque de `layout`:
   - **de foo:** atajos que lanzan `foo …` (o `fu …` en una máquina con Fu: se renombran);
   - **de la persona:** atajos de acciones de niri que eligió conservar, reglas de sus apps, su layout;
   - **restos de la config por defecto que chocan con foo:** `waybar`, `fuzzel`, `swaylock`, `mako` y otros que foo reemplaza (barra, lanzador, bloqueo, notificaciones). Se descartan y se listan en el informe.
3. **Escribir** los tres archivos en `compositors/niri/`, con un comentario corto por grupo, en español.
4. **Sin duplicados:** ninguna tecla dos veces entre los tres archivos ni contra la config por defecto de niri que deja `fooos`.
5. **Validar** en una carpeta temporal, con un `config.kdl` que los incluya: `niri validate -c <carpeta>/config.kdl`.
6. **Documentar:** actualizar `docs/keybindings.md` y decir qué se trajo, qué se descartó y por qué.

## Cambiar un atajo o una regla

- Editá el archivo del repo, nunca el instalado en `/usr/share/foo/` ni la casa de la persona.
- Si cambia una tecla que ya existía, es un cambio para quien actualiza: `migrations/` avisa o adapta.
- Después de tocar un `.kdl`: `niri validate` y **`foo-verifier`**.

## Trampas (de Fu)

- niri no arranca con una tecla repetida.
- `include` con ruta completa (niri no expande `~`) y al final: lo incluido después pisa lo anterior.
- `border { off }` en una línea es un error de KDL.
- Para el borde de la ventana activa se usa `focus-ring`, no `border`: se dibuja afuera y no le quita tamaño.
