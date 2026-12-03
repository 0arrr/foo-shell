# 0028 — Ir al agente: de un foodie a la terminal donde corre

- Estado: aceptada
- Fecha: 2026-12-02

## Contexto

Los foodies muestran qué hace cada agente y cuándo uno te necesita, pero no te llevan a él. Con varios agentes abiertos en distintas terminales y escritorios, hay que buscar a mano cuál es el que pide permiso. La persona pidió poder ir al agente con un clic.

`food` sabía de cada sesión el agente, el id, el estado y el nombre de la carpeta, pero nada que la uniera a una ventana. Los hooks de Claude Code mandan la carpeta y la sesión, no la ventana ni la terminal. Del otro lado, niri (`niri msg -j windows`) e Hyprland (`j/clients`) dicen el proceso (`pid`) dueño de cada ventana. Y un hook es un proceso hijo del agente, que es hijo de una shell, que es hija de la terminal.

## Decisión

- **La cadena de procesos viaja con cada aviso.** `foo agent set` y `foo agent hook claude` leen de `/proc/<pid>/stat` su padre y los de más arriba (sin el 1, hasta 16) y los mandan a `food` en `agent_set` como `pids`. `food` los guarda en la sesión. Un aviso sin `pids` no borra los que había, igual que `parent`. Se suma `pids` al JSON de `foo agent status` (solo si hay alguno) y `pid` a cada ventana del modelo de compositor (`null` en Umbriel, que no lo informa). No cambia ni se quita ningún campo.
- **`foo agent focus [--agent NOMBRE] [--session ID]`** pide las sesiones a `food` y las ventanas al compositor, elige la ventana y la enfoca con `focus_window`. Elige así:
  - Con `--session`, esa sesión y, si es una cría, después la de su padre (una cría corre en el mismo proceso que su agente).
  - Sin `--session`, las sesiones en el orden del estado global: primero la prioridad (espera un permiso, falló, trabajando…) y, a igual prioridad, la más reciente. Gana la primera que tenga ventana: un agente que espera pero no tiene terminal visible no tapa al siguiente.
  - De una sesión se toma el primer proceso de su cadena, del más cercano al más lejano, que sea dueño de una ventana. Si varias ventanas son del mismo proceso (`foot --server`, kitty con una sola instancia), gana la que tiene el nombre del proyecto en el título; si ninguna, la primera.
  - Si no hay ventana, sale con 1 y `not_found`.
- **En la UI**, un clic en un foodie flotante, o un clic (o Enter) en un renglón del panel de agentes, corre `foo agent focus` con ese agente y esa sesión, y cierra el panel. **El clic derecho** en un foodie deja fija la etiqueta, que antes era lo que hacía el clic. Los mini-foodies de la barra siguen abriendo el panel. Los renglones del panel se pueden recorrer con Tab y muestran el foco.
- **`Mod+A`** en niri corre `foo agent focus` (en `foo-binds.kdl`; Ajustes › Atajos lo muestra como «Ir al agente que te necesita»). Estaba libre en los atajos de foo y en la config por defecto de niri.
- Todo se hace en el CLI. `food` solo guarda los procesos.

## Consecuencias

- Con Claude Code y OpenCode en una terminal común, el foodie lleva a su terminal sin configurar nada. Los agentes que avisan con un `foo` viejo no mandan procesos y no se encuentran hasta que se actualicen.
- **No anda con un multiplexor** (tmux, screen, zellij) **ni por SSH**: el proceso del agente cuelga del servidor del multiplexor o de `sshd`, no de la terminal. Ahí `foo agent focus` dice que no encontró la ventana. Para tmux se podría preguntarle al cliente adjunto en qué terminal está; queda para después. **Actualización:** tmux lo resolvió el [ADR 0030](0030-default-keybindings-and-tmux.md).
- En el caso raro de que un número de proceso viejo de la cadena se haya reusado para otra ventana, el clic podría llevar a esa otra ventana. Se mira primero el proceso más cercano, que vive mientras vive el agente.
- El clic de un foodie cambia de significado: fijar la etiqueta pasa al clic derecho.

## Cómo se probó

- Pruebas de `foo-cli`: leer el padre de `/proc/<pid>/stat` (también con espacios y paréntesis en el nombre del proceso), que la cadena empiece en el padre y no pase de 16, elegir la ventana por sesión, por agente y sin sesión (saltea una sesión que espera sin ventana), una cría que va a la ventana del padre, varias ventanas de un mismo proceso con y sin proyecto, y que el pedido del hook lleve los `pids`. Pruebas de `foo-agent`: se guardan, un aviso sin ellos no los borra ni le avisa a la UI, se cortan en 16 y el JSON los muestra solo si hay. Pruebas de los adaptadores: el `pid` de niri y el de Hyprland. Pruebas de Atajos: la acción `agent-focus` tiene su texto en `es` y en `en`.
- En un **niri anidado** con dos kitty de verdad, cada una con un agente de mentira que avisaba desde adentro con `foo agent set` (como un hook): la cadena guardada fue script → kitty. `foo agent focus --session t1` enfocó «t1»; sin argumentos enfocó la que esperaba un permiso («t2»), salteando otra sesión que esperaba sin ventana; `--session t2` y otra vez `--session t1` cambiaron el foco; una sesión sin terminal dio `not_found`. El registro de la shell no mostró errores de QML.
- `niri validate` con los tres archivos de foo, y `foo keys --json` con el `foo-binds.kdl` del repositorio muestra «Super + A».
- **No se probó:** el clic de verdad sobre un foodie o un renglón del panel (solo que la shell carga sin errores y que el comando que corren funciona), el clic derecho, Tab y Enter en el panel, los hooks reales de Claude Code y OpenCode (se probó con `foo agent set` desde la terminal), foot en modo servidor, tmux, Hyprland y Umbriel.
