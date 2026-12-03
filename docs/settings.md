# Ventana de ajustes

La ventana de ajustes es el artboard «Configuración» del canvas de diseño, copiado medida por medida (1280×800, navegación de 272 px, tarjetas de radio 24). Decisiones: [ADR 0014](adr/0014-settings-window-from-design.md); antes, [ADR 0030 de Fu](https://github.com/0x0ar/fu/blob/main/docs/adr/0030-ajustes-y-orden-de-la-barra.md).

```sh
foo settings                  # la abre
foo settings network          # la abre en una página
foo settings toggle           # la abre o la cierra (también close)
```

También se abre desde los paneles de la barra («Configuración de red», «… Bluetooth», «… de sonido»). Se cierra con **Esc**. Los cambios **se aplican al instante** y todos pasan por `foo`, así que lo mismo se puede hacer desde la terminal.

## Páginas

| Página (`foo settings …`) | Qué se ajusta | De dónde salen los datos |
|---|---|---|
| Barra (`bar`) | Partida o notch único, modular o sólida, posición (arriba, abajo, izquierda o derecha: fuera de arriba se usa la barra de antes), notch central, expandir al pasar el mouse, alto, monitores; vista previa en vivo; dónde va cada módulo (`bar.modules`) y su diseño (`bar.styles`) | `bar.*` |
| Pantalla (`display`) | Monitores (tocar para elegir, arrastrar para acomodar), encendido, resolución, frecuencia, escala, rotación; aviso «¿Mantener…?» que revierte a los 15 s; luz nocturna | `foo display`, `foo night` ([display.md](display.md)) |
| Temas (`theme`) | Los 12 colores del diseño, vista previa, modo, tipo de esquema, tipografía, otras apps | `foo theme`, `theme.targets.*` ([themes.md](themes.md)) |
| Fondo de pantalla (`wallpaper`) | Carpeta, fondos, tomar los colores, transición | `foo wallpaper list --colors`, `wallpaper.transition` |
| Dock (`dock`) | Mostrarlo, ocultarlo solo, reservar espacio, apps abiertas, tamaño, fijadas | `dock.*` |
| Red (`network`) | Wi-Fi, modo avión, cable, redes a la vista y guardadas | `foo network …` |
| Bluetooth (`bluetooth`) | Encendido, visible, buscar 15 s, vinculados y cercanos | `foo bluetooth …` |
| Sonido (`sound`) | Salida, micrófono, dispositivo de salida, volumen por aplicación | `foo audio`, `foo volume`, `foo mic` |
| Notificaciones (`notifications`) | No molestar, las críticas igual, sonido, posición, duración, silenciar apps | `foo notify …`, `notifications.*` |
| Launcher (`launcher`) | Pestaña inicial, resultados, emoji, terminal, AUR, Flatpak, letras mínimas | `launcher.*`, `foo launcher terminals` |
| Energía (`power`) | Perfil de energía, cuenta regresiva y confirmaciones del menú | `foo power profile`, `power.*` |
| Bloqueo (`lock`) | Pantalla de bloqueo, inactividad, inicio de sesión (SDDM) | `lock.*`, `idle.*`, `foo greeter` |
| Atajos (`keys`) | Los atajos de foo que tiene el compositor | `foo keys` |
| Acerca de (`about`) | Procesador, gráficos, memoria, placa, sistema | `foo system info` |

## Lo que no está en el diseño

Por defecto se ve solo lo del diseño. Con `foo config set settings.extra_pages true` aparecen, después de un separador, las páginas que no están en el diseño: foodies, animaciones y sistema (donde está el idioma). Las versiones avanzadas de barra, tema, fondo, launcher y notificaciones se sacaron ([ADR 0031](adr/0031-remove-legacy-settings-tabs.md)). La búsqueda de ajustes de la ventana anterior ya no está.

## Pruebas

- `tools/settings-sheet.sh <carpeta> [idioma] [páginas…]`: cada página en qml6 offscreen con los datos de ejemplo del artboard (solo en la hoja), para compararla con el artboard. `SETTINGS_HEIGHT=1640` la saca entera.
- `UI_SCREENS_ONLY=settings tools/ui-screens.sh <carpeta>`: la ventana de verdad en un niri anidado y aislado, con los datos de la máquina.
