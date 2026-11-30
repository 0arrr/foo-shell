# Ventana de ajustes

Una ventana con todos los ajustes de foo, agrupados en secciones. Decisiones: [ADR 0030](adr/0030-ajustes-y-orden-de-la-barra.md).

```sh
foo settings                  # la abre
foo settings bar              # la abre en una pestaña (bar, theme, wallpaper, launcher, notifications, foodies, system, animations)
foo settings toggle           # la abre o la cierra (también close)
```

También se abre desde el panel de ajustes rápidos (la pastilla de los controles, «Todos los ajustes…»). Se cierra con **Esc** o con la ✕ de la ventana. Los cambios **se aplican al instante** y todos pasan por `foo` (`foo config set`, `foo theme`, `foo wallpaper` y `foo bar`), así que cualquier cosa que hagas ahí también se puede hacer desde la terminal. Si un valor no vale, el pie de la ventana muestra el error de `foo` y no cambia nada.

## Secciones

| Sección | Qué se ajusta |
|---|---|
| **Barra** | Estilo (pestaña o franja), posición, grosor, largo y el **orden de los módulos** (abajo). |
| **Tema** | Tarjetas con los temas (clic para elegir uno), colores sacados del fondo (con modo y esquema) y los seis colores sueltos. |
| **Fondo** | Que foo dibuje el fondo, la imagen actual con anterior, siguiente y al azar, la carpeta y el ajuste. |
| **Lanzador** | Terminal, cantidad de resultados y la búsqueda de archivos (con sus carpetas). |
| **Notificaciones** | Esquina, monitores, duración, cuántas a la vez, historial y sonido. |
| **Foodies** | Mostrarlos, conectar los agentes solos, los foodies sobre el dock (esquina y tamaño) y los mini-foodies con el panel de agentes en la barra (`foodies.*`). |
| **Sistema** | El cartel de volumen y brillo, la bandeja, el calendario (semana, números, avisos y los `.ics`) y las pastillas de CPU y memoria. |

## Buscar un ajuste

El campo de arriba de la barra lateral (o la tecla **/**, o **Ctrl+F**) busca por nombre, sin importar mayúsculas ni tildes («posicion» encuentra «Posición»), y también por palabras relacionadas («fuente» lleva a «Familia de letra», «agenda» a los calendarios). **↑ ↓** eligen un resultado, **Enter** (o un clic) abre la pestaña, se desplaza hasta el ajuste y lo resalta un momento; **Esc** borra la búsqueda.

Un ajuste que no aplica con otro (por ejemplo, el largo de la barra con el estilo «franja») se ve apagado.

## El orden de la barra

En **Barra**, el editor tiene cuatro columnas: **Inicio** (izquierda, o arriba en una barra vertical), **Centro**, **Fin** (derecha, o abajo) y **Ocultos**. Cada módulo es un chip que se **arrastra**: a otra columna, o a otra posición de la misma. Una raya marca dónde va a caer; soltar fuera de las columnas no cambia nada, y un clic suelto en un chip tampoco. Al soltar se ve al instante y se manda `foo bar move`.

**Con el teclado:** un clic en un módulo (o **Tab** hasta el editor y una flecha) lo selecciona. **← →** lo pasan a la parte anterior o siguiente (inicio, centro, fin y ocultos), **↑ ↓** lo suben o bajan dentro de su parte, **Supr** lo oculta y **Esc** suelta la selección.

```sh
foo bar                              # qué hay en cada parte, y los ocultos
foo bar modules                      # todos los módulos y dónde está cada uno (--json)
foo bar move clock start 2           # el reloj, segundo del inicio (posición desde 1)
foo bar move cpu hidden              # oculta un módulo
foo bar move cpu end                 # lo vuelve a poner, al final del fin
foo bar reset                        # el orden por defecto
```

Los módulos y su configuración (`bar.layout`) están en [config.md](config.md#módulos-de-la-barra). Si el centro no entra sin pisar al inicio o al fin (una barra angosta con muchos módulos), sus módulos pasan a continuación del inicio, para que, por ejemplo, el reloj no desaparezca.

## Idioma

En **Sistema › Idioma** se elige entre «Del sistema» (por defecto), «Español» y «English»; el cambio se ve al instante. Equivale a `foo config set language auto|es|en` ([ADR 0040](adr/0040-idiomas.md)). La búsqueda de ajustes entiende los dos idiomas.
