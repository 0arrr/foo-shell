---
name: foo
description: Usar y personalizar foo Shell en la máquina con su CLI `foo` (salida --json): tema y colores, fondo de pantalla, barra, esquinas, atajos, ajustes, el prompt de la terminal, los foodies y el estado de los agentes. Usala cuando se pide cambiar cómo se ve o se comporta foo, no para cambiar su código.
---

# Usar foo

Todo lo de la UI existe como comando de `foo`, con `--json` para leerlo. `foo help` lista todos; confiá en esa lista antes que en esta skill (la skill puede estar atrasada). La configuración es `~/.config/foo/config.json` (`foo config path`): no la edites a mano si hay un comando.

> El CLI viene de Fu (fase 0 del plan). Si `foo` todavía no está instalado, decilo: no uses `fu` en su lugar.

## Lo más común

```sh
foo theme | theme list | theme set <nombre> | theme auto on
foo theme radius 12            # esquinas de las ventanas de niri
foo wallpaper set <imagen> | next | picker
foo bar | bar move <módulo> <start|left|top|center|end|right|bottom|hidden> [posición]   # sigue a la barra que se dibuja
foo settings [pestaña]
foo launcher toggle
foo config get <clave> | config set <clave> <valor>
```

## Agentes y foodies

```sh
foo agent status               # qué hace cada agente (y sus subagentes)
foo agent set <estado> --agent <nombre> --session <id> [--task T] [--parent <sesión>]
foo skills | skills sync       # enlazar las skills de foo en los agentes
foo config set foodies.enabled false
```

Los estados que entienden los foodies están en la skill `foodie-species`.

## Reglas

- Mirá el estado antes de cambiarlo (`foo theme`, `foo config get …`) y decí qué cambiaste y cómo volverlo atrás.
- Un comando que falla porque no corre `food` o la UI: pasá a `foo-diagnose`.
- Atajos y reglas de ventanas no se cambian a mano en `~/.config/niri/foo-*.kdl` (lo pisa una actualización): ver `foo-niri-config`.
