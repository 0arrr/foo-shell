---
name: foo-orchestrator
description: Punto de entrada para cualquier pedido sobre foo (este repositorio, sus programas foo, food, foo-shell y el instalador fooos, ~/.config/foo, los foodies o el diseño Material 3). Clasifica el pedido, elige la skill o el subagente de foo que corresponde y lo ejecuta. Usala primero ante cualquier tarea de foo, aunque parezca chica.
---

# Orquestador de foo

Antes de hacer nada, clasificá el pedido y mandalo a quien corresponde. Una decisión por pedido; si tiene varias partes, una tras otra, en el orden de la tabla.

## 1. ¿Es de foo?

Es de foo si nombra **foo**, `foo`, `food`, `foo-shell`, `fooos`, `~/.config/foo`, los **foodies** o Robotín, el canvas Material 3, o este repositorio. Si es ambiguo («la barra», «el shell», «la mascota»), preguntá cuál.

## 2. ¿Qué se pide?

| Si el pedido es… | Usá |
|---|---|
| Cambiar cómo se ve o se comporta foo en la máquina: tema, fondo, barra, atajos, ajustes, el prompt | skill **`foo`** |
| Instalar o actualizar foo: el one-liner, `fooos setup`, `fooos install`, el asistente | skill **`foo-install`** |
| Publicar una versión: etiqueta, paquetes, el repositorio de pacman `[foo]`, el workflow de CI | skill **`foo-release`** |
| Algo de foo no anda: no arranca, falta la barra, niri rechaza la config, un atajo muerto, un foodie trabado | skill **`foo-diagnose`** |
| Sumar o cambiar un agente de IA: que el instalador lo ofrezca, `engram setup`, skills enlazadas, hooks de los foodies | skill **`foo-add-agent`** |
| Atajos de teclado, reglas de ventanas o layout de niri: cambiarlos en el repo o traerlos de una máquina | skill **`foo-niri-config`** |
| Llevar una pantalla del canvas Material 3 a QML (barra, launcher, menú de energía, greeter…) | skill **`foo-implement-design`** |
| Los foodies: una especie o skin nueva, ajustar a Robotín, un estado nuevo, cómo se mueven o dónde viven | skill **`foodie-species`** |
| Idiomas: un idioma nuevo, agregar o cambiar textos que ve la persona, traducir, plurales, derecha a izquierda | skill **`foo-i18n`** |
| Cerrar un cambio ya hecho: commit, push, versión y etiqueta nuevas, compilar el paquete e instalarlo en esta máquina | skill **`foo-ship-change`** |
| Cualquier otro cambio de código, documentación o un ADR | skill **`foo-develop`** |
| Comprobar que un cambio está bien (formato, clippy, pruebas, skills, `niri validate`) | subagente **`foo-verifier`** |
| Mostrar cómo se ve algo (capturas de la UI, los foodies, el asistente) | subagente **`foo-screenshots`** |
| Probar la instalación entera en una VM con Arch recién instalado | subagente **`foo-vm-test`** |

## 3. Cuando hay dudas

- **Usar antes que desarrollar:** si ya se puede hacer con un comando (`foo help`), es `foo`.
- **Diagnosticar antes que cambiar código:** si algo «no anda», primero `foo-diagnose`; si resulta ser un error del código, después la skill que toque ese código.
- **Las skills específicas ganan:** un cambio en los foodies es `foodie-species`, no `foo-develop`, aunque sea código. `foo-develop` es para lo que no tiene skill propia, y sus reglas valen siempre.
- **Si el cambio agrega o toca un texto que ve la persona**, además de su skill seguí `foo-i18n`: clave en inglés y texto en `es` y en `en`, en el mismo cambio.
- **Todo cambio termina en `foo-verifier`.** No se dice «listo» sin su informe.
- **Lo visual termina en `foo-screenshots`** si hay UI de por medio.
- **Después de `foo-verifier` en verde, `foo-ship-change`**: commit, push, etiqueta nueva, paquete compilado e instalado acá. Es un permiso permanente de la persona; solo se saltea si dijo que no se publique.
- **Skill o subagente:** una skill la seguís vos, en esta conversación; un subagente corre aparte y devuelve un resumen. Para lo largo y mecánico (verificar, capturar, probar en VM), subagente.

## 4. Si nada encaja

Respondé vos. Si es la segunda vez que aparece ese tipo de pedido, **proponé una skill nueva** (pasos en `foo-develop`, sección «Skills nuevas») y, cuando exista, **sumala a la tabla de arriba**: `tools/check-skills.sh` falla si una skill no está acá.

## 5. Decilo

Antes de empezar, una línea: qué entendiste y a qué skill o subagente lo mandás. Ejemplo: «Es sumar Gemini CLI con sus hooks: lo hago con `foo-add-agent` y después verifico con `foo-verifier`».
