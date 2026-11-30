---
name: foo-port-from-fu
description: Traer a foo Shell código, ADRs, documentación, skills, pruebas o assets del proyecto anterior Fu (github.com/0x0ar/fu), renombrando fu→foo, fud→food, fu-shell→foo-shell, fuos→fooos y Fugy→foodies, sin perder la atribución ni romper nada. Usala para cualquier «traé X de Fu» o para la fase 0 del plan.
---

# Portar de Fu a foo

Fu es MIT y del mismo autor: se puede traer código tal cual. Lo que importa es renombrar **todo** y que quede probado.

## 1. Tener Fu a mano (solo lectura)

```sh
git clone --depth 1 https://github.com/0x0ar/fu /tmp/fu-src   # o un ref fijo: --branch <tag>
git -C /tmp/fu-src rev-parse HEAD                              # anotá el commit de origen
```

Nunca trabajes dentro del clon de Fu ni le hagas push. En la máquina de desarrollo, la doc de la versión instalada también está en `/usr/share/doc/fu-shell/`.

## 2. Elegir qué traer

Una pieza por vez, en este orden si es la fase 0: `crates/` (núcleo) → `shell/` (UI) → `compositors/` → `install/` (fooos) → `packaging/` → `agents/` → `docs/`. Lo que sea de Fugy **no se porta como está**: los foodies lo reemplazan (skill `foodie-species`). Sí se porta el modelo de estado de agentes (`fu-agent`) para extenderlo.

## 3. Renombrar

| De | A |
|---|---|
| `fu` (binario, comandos, `fu …` en textos) | `foo` |
| `fud` | `food` |
| `fu-shell` | `foo-shell` |
| `fuos` | `fooos` |
| crates `fu-*` | `foo-*` |
| `~/.config/fu`, `$XDG_RUNTIME_DIR/fu`, `/usr/share/fu` | `…/foo` |
| `FU_*` (variables de entorno) | `FOO_*` |
| `fu.kdl`, `fu-windows.kdl`, `fu-power.kdl` | `foo-layout.kdl`, `foo-rules.kdl`, `foo-binds.kdl` (ADR 0005: se repartieron de nuevo, no es un renombre) |
| Fugy, `companion` | foodies, `foodies` (clave de config) |
| «Fu» en prosa | «foo» |
| `Tr.t("texto en español")` y `shell/i18n/en.js`; textos fijos en el CLI, en `fud` o en `fuos` | Claves en los catálogos Fluent, en `es` y `en` (skill `foo-i18n`) |
| Nombres en español: archivos (`docs/agentes.md`, `0048-agentes-engram-y-skills.md`), funciones, claves o ids | En inglés (`docs/agents.md`, `0048-agents-engram-and-skills.md`). La prosa de adentro sigue en español |

Hacelo con reemplazos de **palabra completa** (`\bfu\b`, `\bfud\b`…) y revisá el diff a mano: `fu` aparece dentro de otras palabras («función», «fuente», «fuzzel»). Buscá lo que quedó:

```sh
grep -rnwiE 'fu|fud|fuos|fugy' --exclude-dir=target --exclude-dir=.git .
```

Lo que tenga que seguir diciendo «Fu» (una mención histórica, una migración desde Fu) va a propósito y con un comentario.

## 4. Atribución

- En el ADR o el commit: «portado de Fu, commit `<sha>`».
- Los ADRs de Fu no se copian con su número: se resume la decisión en un ADR nuevo de foo que enlaza al de Fu, o se trae entero bajo `docs/adr/fu/` si hace falta el detalle.

## 5. Migración para quien ya usa Fu

Si la pieza tiene configuración o archivos en la casa, sumá a `migrations/` lo que pasa de Fu a foo (por ejemplo, `~/.config/fu/config.json` → `~/.config/foo/config.json`, `include "fu.kdl"` → los `include` de foo en niri, que ya hace `fooos setup` comentando el viejo). Nunca borra lo de Fu: lo copia y avisa.

## 6. Cerrar

- Compila y pasan las pruebas portadas: subagente **`foo-verifier`**.
- Actualizá PLAN.md (qué fase avanzó) y decí qué se portó, de qué commit, y qué quedó afuera.
