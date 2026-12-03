# 0022 — El paquete trae la config de niri para quien no tiene una

- Estado: aceptada (completada por el [ADR 0026](0026-food-creates-the-niri-config.md): `food` crea la config del usuario, con los colores del tema, cuando no hay una)
- Fecha: 2026-12-01

## Contexto

Al instalar foo solo con el paquete (por ejemplo con `cachyos-min-install`, que hace `pacstrap` y agrega `foo-shell` del repo `[foo]`), nadie corre `fooos setup`, que es el que arma `~/.config/niri/config.kdl` con los archivos de foo. En el primer inicio de sesión niri no encuentra config, crea la suya de fábrica y muestra la lista de atajos («Important Hotkeys»). Además quedan los atajos de niri de fábrica en vez de los de foo, y las ventanas con la barra de título de las aplicaciones. La persona pidió que ese cartel no aparezca.

## Decisión

- El paquete instala `/etc/niri/config.kdl` (`compositors/niri/system-config.kdl`): solo incluye los tres archivos de foo de `/usr/share/foo/compositors/niri/` (layout con `hotkey-overlay { skip-at-startup }`, reglas de ventanas y atajos). niri usa `/etc/niri/config.kdl` cuando no existe `~/.config/niri/config.kdl`, y entonces no crea la suya de fábrica.
- Va en `backup` del PKGBUILD: si alguien la edita, pacman no la pisa.
- Quien ya tiene `~/.config/niri/config.kdl` no cambia nada. `fooos setup` sigue armando la config del usuario como siempre (la de niri de fábrica más los archivos de foo).
- `tools/check-niri.py` valida también la config de sistema.

## Consecuencias

- Instalar el paquete alcanza para tener la sesión de foo completa en niri: sin el cartel, con los atajos de foo y sin barras de título.
- Lo que el usuario quiera cambiar va en su propio `~/.config/niri/config.kdl` (o con `fooos setup`); desde ese momento niri ignora la de sistema.
- Una cuenta que ya inició sesión antes de instalar foo tiene la config de fábrica que niri creó: hay que correr `fooos setup` (o borrarla, si no tiene cambios propios).

## Cómo se probó

- `niri validate` de la config de sistema con las rutas del repo (`tools/check-niri.py`).
- En una VM con CachyOS instalada con `cachyos-min-install` y `foo-shell 0.1.0` del repo `[foo]`: el primer inicio mostró el cartel y niri había creado `~/.config/niri/config.kdl` (27 KB). Con `/etc/niri/config.kdl` escrito igual al del paquete y esa config movida a un costado, al volver a entrar el cartel no apareció.
- **No se probó:** el paquete nuevo instalado de punta a punta (todavía no hay una versión publicada con este archivo), ni Hyprland.
