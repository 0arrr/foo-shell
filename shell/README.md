# shell

UI de foo en Quickshell/QML (fase 2). Cada módulo (barra, launcher, notificaciones, OSD) va en su propia carpeta y solo habla con `food`.

```
shell.qml       punto de entrada: una barra por monitor
Theme.qml       colores compartidos
FooClient.qml    cliente de food (snapshot + eventos) y acciones vía el CLI `foo`
bar/SystemPills.qml  pastillas de red, Wi-Fi, Bluetooth y volumen
bar/menus/      menús flotantes de Wi-Fi, Bluetooth, notificaciones y ajustes rápidos (MenuPopup, MenuHeader,
                MenuRow, LevelSlider, QuickTile) y cartelitos (Tip)
launcher/       el lanzador de aplicaciones (Launcher.qml)
tray/           la bandeja del sistema: TrayItems (los íconos) y TrayMenu (el menú de cada uno)
osd/            el OSD del volumen y el brillo: OsdState (detecta los cambios) y Osd (el cartel)
notifications/  las notificaciones: NotifyClient (conexión a food), NotificationPopups (las tarjetas en
                pantalla) y NotificationCard; el menú de la campana está en bar/menus/NotificationMenu.qml
polkit/         agente de polkit: el diálogo que pide la contraseña (AuthDialog.qml). No pasa por food
bar/Bar.qml     barra con dos estilos (`fill`, `notch`) y cuatro posiciones (abajo, arriba, izquierda,
                derecha), según la config `bar.style` y `bar.position`: workspaces y ventana
                enfocada, hora al centro, estado de food
```

## Probar

Con `food` corriendo dentro de una sesión de Niri o de Hyprland:

```sh
quickshell -p shell/shell.qml
```

Variables: `FOO_BIN` (ruta del CLI `foo`, por defecto el del `PATH`).

El estilo, la posición y las medidas de la barra se cambian con `foo config set bar.position top` y compañía ([docs/config.md](../docs/config.md)); la barra se actualiza sola.
