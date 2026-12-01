# Bienvenida

La primera vez que arranca la shell después de instalar foo (es decir, en el primer inicio de sesión) aparece una guía animada de siete páginas: qué es foo, la barra, el lanzador (`Mod+Space`), los ajustes (`Mod+H`), fondos y colores (`Mod+W`), los foodies y los agentes, y un cierre. Decisiones: [ADR 0050 de Fu](https://github.com/0x0ar/fu/blob/main/docs/adr/0050-bienvenida-del-primer-inicio.md).

## Cómo se usa

- Teclado: `→`, `Enter` o `Espacio` avanzan; `←` retrocede; `Esc` la cierra. Con el mouse: los botones y los puntos de abajo.
- Se muestra en el monitor enfocado, encima de todo, sobre un fondo atenuado con luces que flotan. En la primera, Robotín (el foodie principal) saluda. Cada página tiene su dibujo animado (una barra que se ilumina, un lanzador que escribe, un interruptor que se mueve...) y Robotín cambia de estado a cada paso (lee, construye, ejecuta, termina...), dibujado con el mismo motor que los foodies (`shell/foodies/Foodie.qml`).
- Con `animations.welcome` en `false` (o `animations.enabled`) las páginas cambian de golpe; `animations.speed` las acelera o las frena.

## Comandos

| Comando | Qué hace |
|---|---|
| `foo welcome [open]` | La abre ahora (necesita food y la UI). |
| `foo welcome close` / `toggle` | La cierra / la alterna. |
| `foo welcome check` | Dice `first-run` la primera vez y `seen` las siguientes. **Deja la marca** al decir `first-run`. Con `--json`: `{"first_run": true}`. |
| `foo welcome reset` | Borra la marca: se vuelve a mostrar solo en el próximo arranque de la shell. |

## Cómo sabe que es la primera vez

`shell.qml`, apenas hay conexión con `food`, corre `foo welcome check` una sola vez. La marca es el archivo `welcome.done` en la carpeta de estado de foo (`$XDG_STATE_HOME/foo/`, o `~/.local/state/foo/`; `FOO_STATE_DIR` la cambia). La marca se escribe **al mostrarla**, no al terminarla: si se cierra la sesión a la mitad, no vuelve a aparecer (`foo welcome` la abre de nuevo cuando se quiera).

Quien ya tenía foo instalado antes de que existiera la bienvenida la ve una vez, en el próximo arranque de la shell. `foo welcome reset` la repite.

## Código

- UI: `shell/welcome/Welcome.qml` (una ventana por monitor; solo se muestra en el enfocado). El estado vive en `FooClient.welcomeOpen`.
- `food` solo reenvía el pedido `welcome` como evento ([protocolo-food.md](food-protocol.md)).
- CLI: `crates/foo-cli/src/welcome.rs`.
