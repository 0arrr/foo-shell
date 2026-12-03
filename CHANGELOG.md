# Cambios

## Sin publicar

- **Atajos nuevos** ([docs/keybindings.md](docs/keybindings.md), [ADR 0025](docs/adr/0025-personal-keybindings.md)):
  - `Ctrl+Mod+Space` abre el lanzador y la aplicación elegida va al lado de la ventana con foco, las dos con la mitad del ancho.
  - `Mod+T` cambia el modo de la ventana: en mosaico → flotante → pantalla completa.
  - `Mod+F` abre el navegador por defecto.
  - `Mod+C`, `Mod+V` y `Mod+X` copian, pegan y cortan (en los terminales, con `Ctrl+Shift`).
- **Atajos que cambian de tecla**: los ajustes pasan de `Mod+H` a `Mod+S`, el menú de energía de `Mod+Esc` a `Mod+Supr`, centrar la columna de `Mod+C` a `Mod+Shift+C`, y `Mod+H` ahora va a la columna de la izquierda (como `Mod+L` a la derecha). Dejan de existir `Mod+F` para pantalla completa (queda `Mod+Shift+F`), `Mod+V` para flotante (lo hace `Mod+T`) y `Mod+S` para apilar (quedan `Mod+[` y `Mod+]`). Si instalaste con `fooos setup`, tus atajos son una copia en `~/.config/niri/`: volvé a correr `fooos setup` para tener los nuevos.
- **Comandos nuevos**: `foo window cycle`, `foo browser`, `foo edit copy|paste|cut`, `foo launch <aplicación> --beside` y `foo launcher toggle|open --beside`.

## 0.1.1 — 2026-12-01

Lo que entró a `main` después de la 0.1.0. Ninguna migración: si ya guardaste la configuración, tu fondo y tu tema no cambian. Sin probar: el fondo, el verde y los diálogos de GTK en una sesión real, y la actualización desde la 0.1.0 con `foo update` en una VM.

- **Config de niri para quien no tiene una**: el paquete instala `/etc/niri/config.kdl` con los archivos de foo (layout, reglas y atajos). niri la usa cuando no hay `~/.config/niri/config.kdl`, así el primer inicio ya tiene los atajos de foo y no muestra la lista de atajos de niri. **Si niri ya creó su config de fábrica** (por ejemplo, con la 0.1.0), esa sigue mandando: corré `fooos setup` para que incluya los archivos de foo. [ADR 0022](docs/adr/0022-niri-system-config.md).
- **Fondo**: foo dibuja el fondo por defecto (`wallpaper.enabled` en `true`). Sin imagen elegida es el de la bienvenida: las luces que flotan sobre el color base del tema. Si ya guardaste la configuración alguna vez, no cambia nada; si nunca lo hiciste y **usás otro programa de fondos** (`swww`, `swaybg`...), apagá el de foo con `foo wallpaper off`. [ADR 0023](docs/adr/0023-welcome-wallpaper-by-default.md).
- **Verde por defecto**: el tema por defecto pasa a ser `foo-green` (antes `foo`, violeta), también en el inicio de sesión, el anillo de foco de niri y las luces del fondo. Si ya guardaste la configuración, sigue el tema que tenías; el violeta queda en Ajustes › Tema o con `foo theme set foo`. [ADR 0024](docs/adr/0024-green-by-default.md).
- **Sin barras de título**: los diálogos de GTK 3 y 4 ya no tienen barra de encabezado arriba (`gtk-dialogs-use-header=false` en `/etc/xdg`).

## 0.1.0 — 2026-11-30

La primera versión publicada de foo Shell: la continuación de Fu, con la UI de los artboards del diseño Material 3.

- **Núcleo** (`food`, `foo`): el modelo común de compositor (niri primero; Hyprland y Umbriel), configuración, temas con colores para GTK, Qt, kitty y foot, clima de Open-Meteo, pantalla y luz nocturna, red, Bluetooth, sonido por aplicación, notificaciones, energía, atajos, dock, capturas, bloqueo e inactividad. Todo con `--json`.
- **UI** (Quickshell): barra con notch y módulos configurables, ajustes (14 páginas), launcher con emojis, paquetes y portapapeles, notificaciones y OSD, dock, barra de capturas, pantalla de bloqueo, menú de energía, inicio de sesión de SDDM y los foodies (las mascotas de los agentes de IA).
- **Idiomas**: español (rioplatense) e inglés.
- **Instalación**: `fooos` (sobre un Arch instalado o desde el live ISO) y el comando de una línea con el repositorio `[foo]` de paquetes firmados.

Las decisiones están en `docs/adr/`; lo que falta probar, en cada ADR y en `docs/todo.md`.
