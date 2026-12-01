# 0014 — La ventana de ajustes es el artboard «Configuración»

- Estado: aceptada
- Fecha: 2026-11-30
- Reemplaza en parte a: ADR 0030 (ajustes y orden de la barra)

## Contexto

La persona pidió que la UI sea **idéntica** a los artboards (ADR 0009). La ventana de ajustes que había era otra: ocho pestañas propias, un buscador y controles que no se parecían al diseño. El artboard «Configuración» tiene 14 páginas (Barra, Pantalla, Temas, Fondo, Dock, Red, Bluetooth, Sonido, Notificaciones, Launcher, Energía, Bloqueo, Atajos, Acerca de) y muchas mostraban cosas que foo no sabía dar.

## Decisión

- La ventana se rehízo a partir del artboard: `shell/settings/SettingsContent.qml` (sin Quickshell, para poder probarla offscreen), los controles de M3 en `shell/settings/m3/` y una página por archivo en `shell/settings/pages/`. Los íconos de la navegación son los trazados del artboard (`SettingsIcons.js`).
- Como el artboard es una columna flex que no entra en 800 px, los botones de la navegación se achican hasta entrar (45 px a 800 de alto), igual que en el navegador.
- Los datos que faltaban se sumaron al núcleo antes que a la UI (ADR 0010, 0011, 0012 y 0013): clima, pantalla y luz nocturna, red, Bluetooth, sonido, notificaciones por app, perfil de energía, atajos, terminales, greeter y «este equipo».
- Configuración nueva: `bar.notch`, `bar.expand`, `bar.monitors`, `bar.modules` (grupos por lado), `bar.styles`, `launcher.tab|emoji|packages.*`, `dock.*`, `lock.*`, `idle.*`, `wallpaper.transition`, `settings.extra_pages`; `launcher.results` llega a 60.
- Temas: los ajustes de color del diseño son temas de foo (`foo-blue`, `foo-green`, `foo-pink`, `foo-orange`, `foo-teal`, cada uno con su variante clara); `foo-green` ahora tiene los colores del ajuste «Verde» del diseño (antes eran los de matugen). Los temas de la comunidad traen los contenedores que muestra el diseño. Se sumaron los roles `secondary` e `inverse_*`. El modo (`theme.mode`) ahora también elige entre un tema y su variante `-light`.
- La barra (TopBar) muestra el clima junto a la hora, en el detalle al pasar el mouse y el pronóstico de tres días en el calendario, como el artboard «Topbar»; respeta `bar.expand` y `bar.monitors`.
- Lo que no está en el diseño (foodies, animaciones, idioma, las opciones avanzadas de antes) queda detrás de `settings.extra_pages`, apagado por defecto. El buscador se sacó.
- Textos del diseño que nombran otro proyecto se tradujeron a lo que foo es: «m3-greeter» es el tema de SDDM de foo, «hyprlock» pasa a «los colores de tu tema», «Bordes de ventanas de Hyprland» dice el compositor en uso, la herramienta de fondos es foo, y «Usa las plantillas de matugen» pasa a «Exporta los colores…».

## Consecuencias

- `foo settings <página>` acepta los ids nuevos (y los `legacy*` con `extra_pages`).
- Algunas cosas del artboard no tienen datos reales y se muestran distinto: las apps que notificaron muestran cuántas notificaciones mandaron (el diseño muestra una categoría que no existe); los dispositivos de sonido no traen el tipo («Estéreo analógico»); en Pantalla los monitores se dibujan con su tamaño lógico (el diseño ignora la escala).
- `wallpaper.transition = grow` crece desde el centro: el compositor no le dice al fondo dónde está el puntero.
- La barra arma sus módulos con `bar.modules`/`bar.styles` y usa `bar.notch` y `bar.height` desde el ADR 0015. Dock, bloqueo e inactividad guardan su configuración pero todavía no hay dock, pantalla de bloqueo ni demonio de inactividad que la lea (artboard «DockShotLock»).

## Cómo se probó

- `tools/settings-sheet.sh`: las 14 páginas en qml6 offscreen con los datos de ejemplo del artboard, comparadas lado a lado con el artboard renderizado en el mismo estado (zen-browser headless). Coinciden medidas, radios, colores, textos y orden; la letra no, porque Roboto Flex no está instalada.
- `UI_SCREENS_ONLY=settings tools/ui-screens.sh`: las 14 páginas en Quickshell de verdad, en un niri anidado y aislado, con los datos reales de la máquina (procesador, gráficos, monitor anidado…); el log quedó sin errores.
- `tools/topbar-sheet.sh`: el clima en la barra, el detalle y el pronóstico, comparados con el artboard «Topbar».
- `cargo test --workspace` (689), `cargo clippy --workspace --all-targets -D warnings` y `cargo fmt --check`.
- **No se probó:** ningún clic en la ventana real (cambiar un ajuste, conectar una red, mover un monitor, el aviso de revertir), la transición `grow` del fondo, el menú desplegable, el diálogo de carpeta, ni nada que cambie el sistema de verdad. El clima real en la barra tampoco: falta elegir la ciudad (`foo weather set-city`).
