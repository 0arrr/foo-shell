# 0026 — food crea la config de niri de la persona si no hay una

- Estado: aceptada
- Fecha: 2026-12-01

## Contexto

El borde de la ventana activa (el anillo de foco de niri) toma el color del tema y, con `theme.auto`, el del fondo de pantalla: foo escribe `~/.config/foo/export/niri.kdl` cada vez que cambian los colores y la config de niri lo incluye al final.

Quien no corrió `fooos setup` no tiene config de niri propia y usa la de sistema de foo, `/etc/niri/config.kdl` ([ADR 0022](0022-niri-system-config.md)). Esa config es la misma para todas las cuentas y **no puede incluir el archivo de colores**, porque está en la casa de cada persona y niri no expande `~` ni variables en los `include`. El anillo queda verde fijo (el de `foo-layout.kdl`) en vez de seguir al fondo. La persona pidió que el borde tenga el color del fondo, como el resto de los componentes.

Hasta ahora foo no tocaba la configuración del compositor: solo `fooos` la arma, y solo cuando se lo pide la persona.

## Decisión

- **`food`, al arrancar en niri, crea `~/.config/niri/config.kdl` si no existe** (`foo_config::export::ensure_niri_config`). Es la config de sistema de foo (los tres archivos de `/usr/share/foo/compositors/niri/`) más el `include` de los colores, con la ruta completa. Antes escribe los colores (`export::apply`), porque niri no carga una config con un `include` que falta. Si faltan los archivos de foo (una compilación sin instalar) o los colores (`theme.apps` apagado), no crea nada.
- **Nunca cambia una config que ya existe**, ni siquiera la que creó él. Solo la crea cuando falta. También cuenta como existente un enlace roto (dotfiles con stow o chezmoi que todavía no se aplicaron). El archivo se escribe aparte y se enlaza con `hard_link`, que falla si `config.kdl` apareció en el medio (por ejemplo, `fooos setup` corriendo a la vez): niri nunca ve un archivo a medias y nada se pisa. Con `NIRI_CONFIG` puesto (niri lee otro archivo) no hace nada.
- La primera línea dice quién la creó (`// foo: created by food`) y qué hacer para cambiarla, en inglés como todo lo que se escribe en los archivos de la persona. **`fooos setup` reconoce esa línea**: guarda una copia en `config.kdl.foo-backup` y rehace la config desde la de niri por defecto, como si no hubiera ninguna. La marca está escrita en dos lugares (`foo-config` y `fooos`, que no dependen uno del otro) y una prueba de `foo-config` comprueba que coincidan.

## Consecuencias

- Con solo instalar el paquete, el borde de la ventana activa sigue al fondo desde la primera vez que arranca `food`. niri pasa de `/etc/niri/config.kdl` a la config nueva **sin reiniciar**.
- Desde ese momento niri ya no usa la config de sistema para esa cuenta. Lo que se agregue a `/etc/niri/config.kdl` en una versión futura no le llega; los tres archivos de foo sí, porque se incluyen desde `/usr/share/foo`.
- La config creada no trae lo de fábrica de niri (teclado, touchpad, salidas), igual que la de sistema. `fooos setup` la rehace con eso incluido.
- foo pasa a escribir en `~/.config/niri/`, pero solo un archivo que no existía y que dice quién lo escribió.

## Cómo se probó

- Pruebas de `foo-config`: no se crea sin los colores ni sin los archivos de foo; se crea con los tres `include` y los colores al final; una config que ya está (aunque sea la de food) o un enlace roto no se tocan; no quedan temporales; la marca de `fooos` coincide.
- Prueba de `fooos`: una config con la marca se rehace desde la de niri por defecto, sin los `include` de `/usr/share`, y queda la copia.
- En un **niri 26.04 anidado** sin config propia (usando la `/etc/niri/config.kdl` de foo-shell 0.1.1), con el `food` de esta rama y una casa vacía: `food` escribió los colores y creó la config, y el registro de niri mostró `loaded config from "/etc/niri/config.kdl"` y, al momento, `loaded config from ".../niri/config.kdl"`.
- **No se probó:** una sesión real después de instalar el paquete (primer inicio de verdad), el cambio de fondo con la config creada (el anillo cambia de color), Hyprland (no aplica) ni varias cuentas en la misma máquina, ni la carrera con otro programa que crea `config.kdl` en el mismo instante (el `hard_link` se probó solo en el camino normal).
