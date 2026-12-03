# 0027 — Dónde se ven los foodies, en una sola opción, y el tamaño que cambia en vivo

- Estado: aceptada
- Fecha: 2026-12-02

## Contexto

En Ajustes › Foodies había dos interruptores sueltos: «En una esquina de la pantalla» (`foodies.dock`, los foodies flotantes, sobre el dock) y «Mini-foodies y panel de agentes» (`foodies.bar`), cada uno en su sección. La persona pidió poder elegir entre tenerlos flotantes o pegados a la barra, y cambiarles el tamaño cuando flotan.

El slider «Tamaño» (`foodies.size`) ya existía, pero **no hacía nada en vivo**. Se reprodujo en un niri anidado: al pasar de 96 a 144, los foodies quedaban cortados a la mitad y corridos. La ventana de capa de los foodies (`FoodiesOverlay`) toma su tamaño de la config y, una vez que aparece, se queda con el tamaño del principio. Es la misma trampa anotada en la skill `foodie-species`, que se había esquivado con un tamaño fijo, pero solo mientras la config no cambiaba.

## Decisión

- **Una sola opción «Dónde se ven»**, con tres valores: Flotantes, En la barra y Los dos. No se suma una clave nueva: la opción escribe las dos que ya existen (`foodies.dock` y `foodies.bar`), que se siguen usando igual desde `foo config set`, y el JSON no cambia. Con las dos apagadas, ninguna opción queda marcada. «Los dos» está porque es lo que viene por defecto: con solo dos valores, la config de fábrica no se podría mostrar.
- La sección «Sobre el dock» pasa a llamarse **«Flotantes»** y trae la esquina y el tamaño, que se apagan si no hay foodies flotantes. Desaparece la sección «En la barra».
- `SettingChoice` acepta opciones que no corresponden a una sola clave: sin `key`, muestra `current` y avisa la elección con `picked`.
- **La ventana flotante se crea de nuevo** cuando cambian `foodies.size` o `foodies.corner`. En `shell.qml` va dentro de un `Variants` cuyo modelo es `"<tamaño>:<esquina>"`: cuando ese texto cambia, Quickshell tira la ventana y crea otra con el tamaño nuevo. Con cualquier otro cambio de la config (o de los agentes) el texto es el mismo, así que la ventana sigue.

## Consecuencias

- El slider funciona en vivo, de 48 a 160, en cualquier esquina.
- Al cambiar el tamaño o la esquina, la ventana nueva arranca de cero: el paseo y la etiqueta fija se pierden, y los globos que estaban a la vista se van.
- La página Foodies sigue siendo de las «de antes»: solo aparece con `settings.extra_pages` (no está entre las 14 páginas del artboard «Configuración»).
- Los textos `settings-foodies-{section-dock,dock,dock-hint,section-bar,bar,bar-hint}` se quitan; se suman `settings-foodies-placement*` y `settings-foodies-section-floating`, en `es` y en `en`.

## Cómo se probó

- En un **niri anidado** (`tools/nested-session.sh` con pasos agregados): con tres agentes de mentira, `foo config set foodies.size 144` antes del arreglo dejaba los foodies cortados. Después del arreglo se ven enteros a 144, se mueven a la izquierda con `foodies.corner bottom-left`, siguen ahí después de un cambio de estado de un agente y se achican con `foodies.size 64`. El registro de la shell no muestra errores de QML.
- La página con `tools/settings-sheet.sh <carpeta> es foodies` (qml6 offscreen): la opción nueva con «Los dos» marcada y la sección «Flotantes» con la esquina y el tamaño.
- **No se probó:** hacer clic en las opciones de la ventana de ajustes de verdad (que las dos claves se escriban juntas y la opción quede marcada), arrastrar el slider en una sesión real (cada paso crea una ventana nueva), varios monitores, el pseudo-idioma `en-XA` en esta página ni Hyprland.
