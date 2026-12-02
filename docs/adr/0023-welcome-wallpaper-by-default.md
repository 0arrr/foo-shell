# 0023 — El fondo de la bienvenida por defecto y los diálogos GTK sin barra de encabezado

- Estado: aceptada
- Fecha: 2026-12-01

## Contexto

La persona pidió dos cosas para una máquina recién instalada:

1. **Que el fondo de pantalla sea igual al de la bienvenida**: el color base del tema con las luces que flotan (`shell/welcome/Welcome.qml`). foo ya sabe dibujar ese fondo: es el de `shell/wallpaper/Wallpaper.qml` con `wallpaper.enabled` encendido y sin imagen (las mismas cinco luces, del mismo tamaño, opacidad y recorrido). Pero `wallpaper.enabled` venía **apagado** por defecto. `fooos install` lo prendía con `foo wallpaper on`; quien instala solo con el paquete (`pacstrap` + `foo-shell`, como en el [ADR 0022](0022-niri-system-config.md)) no pasa por ahí y ve el fondo gris de niri.
2. **Que las ventanas no tengan barra de título.** niri ya tenía `prefer-no-csd`, GTK sin botones de ventana (`gtk-decoration-layout=`) y kitty sin decoraciones. Quedaba la barra de encabezado de los diálogos GTK (abrir y guardar archivos, avisos), que GTK dibuja aunque el compositor pida decoraciones del lado del servidor.

## Decisión

- `wallpaper.enabled` pasa a ser **`true` por defecto** (`impl Default for Wallpaper` en `foo-config`). Sin imagen elegida, se ven las luces de la bienvenida. Los valores de respaldo de la UI (`FooClient.qml`, `Wallpaper.qml` y el interruptor de Ajustes › Fondo) dicen lo mismo.
- `fooos install` sigue corriendo `foo wallpaper on`: deja la clave escrita en la config del usuario nuevo, así no depende del valor por defecto.
- `/etc/xdg/gtk-3.0/settings.ini` y `/etc/xdg/gtk-4.0/settings.ini` suman `gtk-dialogs-use-header=false`: los diálogos van sin barra de encabezado y con los botones abajo.
- **No** se saca la barra de las apps de libadwaita ni la de pestañas de los navegadores: es parte de su contenido (menú, pestañas, buscar) y sacarla las deja sin esos botones.

## Consecuencias

- Una instalación nueva, con `fooos` o solo con el paquete, arranca con el mismo fondo que la bienvenida y que el inicio de sesión de SDDM.
- Quien ya tiene un `config.json` de foo no cambia nada: foo guarda la configuración **completa** cada vez que cambia algo (`save_to`), así que ahí ya figura `"enabled": false`. Solo cambia para quien **nunca** guardó la configuración. Si esa persona usa otro programa de fondos (`swww`, `swaybg`...), ve el de foo al actualizar: las dos ventanas van en la capa de fondo y no se sabe cuál queda arriba. Se arregla con `foo wallpaper off`. Va en el CHANGELOG.
- Los colores automáticos (`theme.auto`) no cambian: sin imagen no hay de dónde sacarlos y se usa el tema elegido, igual que antes.
- `foo greeter sync` con el fondo encendido y sin imagen no copia nada (el tema de SDDM ya dibuja las luces sin imagen), igual que antes.
- Los diálogos de las apps GTK 3 y GTK 4 (sin libadwaita) cambian de aspecto: botones abajo en vez de en la barra. Lo que la persona tenga en `~/.config/gtk-*/settings.ini` manda.

## Cómo se probó

- Test de `foo-config` (`wallpaper_and_auto_theme_settings_have_defaults_and_validate`): sin archivo de config, `wallpaper.enabled` es `true` y la imagen está vacía; `foo config set wallpaper.enabled false` lo apaga.
- Comparando el código: las luces de `Wallpaper.qml` y las de `Welcome.qml` tienen el mismo tamaño, color (el acento), opacidad y animación, sobre el mismo color base.
- **No se probó:** una sesión real ni una VM (se hizo desde Windows, sin niri ni Quickshell), ni cómo se ven los diálogos GTK con `gtk-dialogs-use-header=false`, ni Hyprland.
