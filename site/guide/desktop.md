---
titulo: El escritorio
nav: El escritorio
orden: 3
resumen: La barra y el orden de sus módulos, la ventana de ajustes con buscador, el lanzador, las notificaciones, la bandeja y los emojis.
---

# El escritorio

Todo lo de esta página se puede hacer con el mouse, con el teclado y desde una terminal con `foo`.

## La barra

Dos estilos (`bar.style`): **`notch`**, una pestaña flotante, o **`fill`**, una franja de punta a punta. Puede ir abajo, arriba o en un costado (`bar.position`), y se le cambia el grosor y, en `notch`, el largo.

```sh
foo config set bar.style fill
foo config set bar.position top
```

### El orden de los módulos

La barra se arma con **módulos** (lanzador, espacios de trabajo, título de la ventana, reloj, pastillas del sistema...) repartidos en tres partes: **inicio**, **centro** y **fin**. Se reordenan arrastrando en la ventana de ajustes (sección **Barra**), con el teclado o con `foo`:

```sh
foo bar                              # qué hay en cada parte, y los ocultos
foo bar modules                      # todos los módulos y dónde está cada uno (--json)
foo bar move clock start 2           # el reloj, segundo del inicio
foo bar move cpu hidden              # oculta un módulo
foo bar reset                        # el orden por defecto
```

En el editor de la ventana de ajustes: un clic en un módulo lo selecciona; **← →** lo pasan de una parte a otra, **↑ ↓** lo suben o bajan, **Supr** lo oculta y **Esc** lo suelta.

## La ventana de ajustes

```sh
foo settings                  # la abre
foo settings bar              # la abre en una pestaña
```

Tiene una pestaña por tema: **Barra**, **Tema**, **Fondo**, **Lanzador**, **Notificaciones**, **Foodies**, **Sistema** y **Animaciones**. Los cambios **se aplican al instante** y todos pasan por `foo` (la ventana solo dibuja).

- **Buscador:** el campo de arriba (o la tecla **/**, o **Ctrl+F**) busca por nombre, sin importar mayúsculas ni tildes, y también por palabras relacionadas («fuente» lleva a «Familia de letra», «agenda» a los calendarios). Enter te lleva al ajuste y lo resalta.
- **Idioma:** en **Sistema › Idioma**: del sistema, español o English (`foo config set language auto|es|en`).

## El lanzador

Se abre con `Mod+Space`, con el botón de búsqueda de la barra o con `foo launcher toggle`. Tiene una **pestaña por tipo de cosa**:

| Pestaña | Prefijo | Qué busca |
|---|---|---|
| **Aplicaciones** | | Las instaladas (con el campo vacío, las más usadas) |
| **Ventanas** | `w ` | Las ventanas abiertas: enfoca la que elijas, aunque esté en otro workspace |
| **Archivos** | `f ` | Archivos y carpetas, por nombre |
| **Emojis** | `e ` | Por nombre o palabra clave, en español o inglés: lo pega donde estabas |
| **Paquetes** | `p ` | Repositorios de tu distro, AUR y Flatpak: lo instala en segundo plano |

`>` y `>>` ejecutan un comando desde cualquier pestaña (`>>` dentro de una terminal). **Tab** cambia de pestaña, **↑ ↓** eligen, **Enter** activa y **Esc** cierra.

```sh
foo launcher search firefox            # lo mismo, desde una terminal
foo emoji search risa --limit 5
foo package search ripgrep             # en pacman, AUR y Flatpak
foo package install --aur pipes-rs-bin # instala sin preguntar; pide la contraseña con pkexec
```

Instalar del AUR pide **2 contraseñas** (no 5) si `foo` está instalado en un lugar de root, como lo deja el paquete. Por qué no es una sola está explicado en [seguridad](security.md).

## Notificaciones

foo es un servidor de notificaciones (`org.freedesktop.Notifications`): las muestra en tarjetas, guarda el historial y respeta botones, urgencias, barras de progreso y sonidos.

- Las tarjetas de una misma aplicación se **agrupan** en pantalla («y N más»); el historial también.
- **No molestar** esconde las que no son críticas.
- El **sonido** tiene volumen propio (`notifications.sound_volume`) y un sonido por defecto para las que no piden ninguno.

```sh
foo notify send "Terminó" "La compilación salió bien" --app Compilador --urgency normal
foo notify send "Descargando" --progress 40 --replace 12     # actualiza una barra de progreso
foo notify dnd toggle                                         # no molestar
foo notify list                                               # el historial
```

Si ya tenés otro servidor de notificaciones, cerralo: solo uno puede serlo.

## Bandeja, OSD y ajustes rápidos

- **Bandeja del sistema** (íconos de las aplicaciones): se apaga con `foo config set tray.enabled false`.
- **OSD:** el cartel que aparece al cambiar el volumen o el brillo.
- **Ajustes rápidos:** el panel de la pastilla de controles, con volumen, brillo, Wi-Fi, Bluetooth, no molestar y «Todos los ajustes…».

## Los foodies

Los foodies son mascotas animadas que muestran en qué anda cada agente de código (Claude Code, OpenCode...): uno por agente, parados sobre el dock y en miniatura en la barra. El principal es Robotín. Ver [la terminal y los agentes](cli-and-agents.md).

## Más detalle

[Bienvenida](../../docs/welcome.md) · [Inicio de sesión (SDDM)](../../docs/sddm.md) · [Ajustes](../../docs/settings.md) · [Lanzador](../../docs/launcher.md) · [Notificaciones](../../docs/notifications.md) · [Bandeja](../../docs/tray.md) · [Todas las claves de configuración](../../docs/config.md)
