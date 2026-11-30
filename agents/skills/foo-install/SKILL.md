---
name: foo-install
description: Instalar o actualizar foo Shell: el comando de una línea (curl … | sh), fooos setup sobre un Arch Linux ya instalado, fooos install desde el live ISO con su asistente (agentes de IA, engram, terminal, shell, apps), y la migración desde Fu. Usala para preguntas y tareas de instalación de foo en una máquina, no para cambiar el instalador (eso es foo-develop).
---

# Instalar foo

## Elegir el camino

| Situación | Comando | ¿Borra algo? |
|---|---|---|
| Arch ya instalado (el caso principal) | `curl -fsSL https://0x0ar.github.io/foo/install.sh \| sh` → `fooos setup` | No |
| Actualizar | `foo update` (o `pacman -Syu`: foo viene del repositorio `[foo]`) | No |
| Venía usando Fu | el mismo comando: detecta Fu y ofrece migrar | No (copia, no borra) |
| Equipo pelado | arrancar el live ISO y correr el mismo comando → `fooos install` | **El disco entero** |

El código está en [github.com/0x0ar/foo](https://github.com/0x0ar/foo). Hasta que la página esté publicada (fase 1), se usa el `install/get.sh` del repo.

**No se compila nada en la máquina** ([ADR 0003](../../../docs/adr/0003-prebuilt-packages.md)): el one-liner agrega el repositorio de pacman `[foo]` (con su clave firmada) y baja paquetes ya hechos. `FOO_REF=vX.Y.Z` fija una versión; `--from-source` compila (solo para desarrollo o una arquitectura sin paquetes). Si pacman se queja de la firma, es de `foo-diagnose`, nunca se saltea con `SigLevel = Never`.

**Siempre primero `--dry-run`**: `sh install/get.sh -- --dry-run`, `fooos setup --dry-run`, `fooos install --dry-run`. Muestran el plan completo sin cambiar nada.

## Qué hace `fooos setup`

Preflight (Arch, no root, red, sudo) → **idioma y teclado** (lo primero; todo lo que sigue se muestra en ese idioma, y queda como `language` de foo) → asistente (agentes, terminal, shell, apps) → paquetes → niri (`foo theme export` y los `include` de `foo-layout.kdl`, `foo-rules.kdl` y `foo-binds.kdl`; comenta las teclas repetidas y guarda copia en `config.kdl.foo-backup`) → agentes → `engram setup <agente>` por cada uno → `foo skills sync` → hooks de los foodies → servicios de usuario (`food`, `foo-shell`) → `foo doctor`. Cada paso es idempotente: correrlo dos veces no rompe nada.

## Reglas

- `fooos setup` nunca como root; `fooos install` solo como root y en el live ISO.
- Nunca elijas el disco por la persona ni uses `--yes --disk` sin que diga cuál, con la ruta exacta.
- Logins y claves de los agentes (`claude`, `codex`…) los hace la persona: el instalador solo los deja listados.
- Lo que falla en un paso opcional (un agente, engram, el AUR) es un aviso, no corta la instalación: se reintenta con el comando de ese paso.
- Después de instalar, `foo doctor`. Si algo falla, `foo-diagnose`.
