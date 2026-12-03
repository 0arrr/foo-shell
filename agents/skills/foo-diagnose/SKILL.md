---
name: foo-diagnose
description: Diagnosticar problemas de foo Shell en una sesión real: food o foo-shell que no arrancan, la barra que no aparece, niri que rechaza la config por los archivos de foo, atajos que no hacen nada, colores que no cambian, un foodie trabado o que no reacciona a un agente, engram que el agente no ve, un fooos que falló. Usala cuando algo de foo no anda, antes de tocar código.
---

# Diagnosticar foo

Mirá antes de cambiar, y contá lo que encontraste con la salida de los comandos.

## ¿Corre?

```sh
foo doctor --json            # el resumen: servicios, niri, agentes, engram, hooks
systemctl --user status food.service foo-shell.service
journalctl --user -u food -u foo-shell -n 50
ls "$XDG_RUNTIME_DIR/foo/food.sock"
```

Las unidades se saltean sin error si `WAYLAND_DISPLAY` no llegó al entorno de systemd: `systemctl --user import-environment WAYLAND_DISPLAY`.

**¿Hay otra barra o demonio de notificaciones corriendo?** Si otra shell (waybar, mako, dunst…) sigue activa, pelea con foo por la barra, las notificaciones y el polkit. Uno solo a la vez.

## niri

```sh
niri validate
```

- **Tecla repetida:** niri no arranca si `config.kdl` y `foo-binds.kdl` usan la misma tecla. `fooos setup` comenta esas líneas con `// foo:` (el original queda en `config.kdl.foo-backup`); si apareció una después, comentala en `config.kdl`, nunca en `foo-binds.kdl`.
- **`include` viejos:** `foo.kdl`, `foo-windows.kdl` y `foo-power.kdl` ya no existen (los reemplazan `foo-layout.kdl`, `foo-rules.kdl` y `foo-binds.kdl`). Si `config.kdl` todavía los incluye, `fooos setup` los comenta.
- Los `include` van **al final** y con ruta completa (niri no expande `~`).

## Foodies

```sh
foo agent status --json      # ¿food recibe los estados?
foo agent set thinking --agent prueba --session x   # ¿el foodie reacciona?
foo agent clear --agent prueba
```

- No reacciona a Claude Code: revisá que `~/.claude/settings.json` tenga los hooks de foo (`foo agent install-hooks --dry-run` dice qué falta) y que `foo` esté en el `PATH` del agente.
- Trabado en un estado: las sesiones sin señales se descartan solas a los 10 minutos; `foo agent clear` lo resuelve ya.
- Otro agente (Codex, OpenCode, Gemini CLI): cada uno se engancha distinto, ver la tabla de `foo-add-agent`.

## engram

```sh
engram version
claude mcp list | grep engram     # o la config MCP del agente que sea
```

Si el agente no lo ve, volvé a correr `engram setup <agente>` (no pisa nada).

## pacman y el repositorio `[foo]`

```sh
grep -A3 '^\[foo\]' /etc/pacman.conf
pacman-key --list-keys | grep -i foo
pacman -Sy && pacman -Si foo-shell
```

- **Firma inválida o clave desconocida:** la huella de la clave importada tiene que ser la que fija `get.sh`. Si no coincide, **pará**: puede ser una clave rotada (mirá las notas de la versión) o un paquete que no es de foo. Nunca se saltea con `SigLevel = Never`.
- **No encuentra `foo-shell`:** el `Server` de `[foo]` apunta a una release que no existe, o no hay paquete para esa arquitectura (`uname -m`).

Si la causa es un error del código, pasá a la skill que toca ese código (el orquestador dice cuál).
