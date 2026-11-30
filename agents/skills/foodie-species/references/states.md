# Estados de los foodies

Del artboard «Mascotas de IA — m3-pets». Los identificadores van en inglés (son el contrato de `foo agent set`) y no se traducen. El texto del globo es la clave `foodie.state.<estado>` de los catálogos: acá figura el de `es` (skill `foo-i18n`).

| Estado | Globo | Cómo se ve | Claude Code lo dispara con |
|---|---|---|---|
| `hello` | ¡Hola! | Ojos y boca sonrientes, salta, chispas | `SessionStart` |
| `idle` | Esperando | Respira, mira a los costados, camina | Entre turnos |
| `thinking` | Pensando | Mira arriba, globito con tres puntos que laten | `UserPromptSubmit` y entre herramientas |
| `reading` | Leyendo | Mira abajo, un libro que pasa páginas | `PreToolUse`: Read, Grep, Glob |
| `building` | Construyendo | Casco y martillo que golpea, chispas | `PreToolUse`: Edit, Write, MultiEdit |
| `running` | Ejecutando | Una terminal con `>` y cursor, salta rápido | `PreToolUse`: Bash y herramientas MCP |
| `browsing` | Buscando en la web | Lupa que da vueltas | `PreToolUse`: WebSearch, WebFetch |
| `delegating` | Delegando | Avioncito de papel que sale volando; **nace una cría** | `PreToolUse`: Task / `SubagentStart` |
| `waiting` | Te necesita | Ojos grandes, boca en «o», signo de exclamación que late, salta alto | `Notification` de permiso · `PermissionRequest` |
| `done` | ¡Listo! | Sonríe, salta y gira, chispas | `Stop` |
| `error` | Algo falló | Ojos enojados, boca en zigzag, gota de sudor, tiembla | `PostToolUseFailure` · `StopFailure` |
| `sleeping` | Durmiendo | Ojos cerrados, zetas que suben | 5 min en `idle` (lo calcula la UI, no viaja) |
| `bye` | Chau | Sonríe y se va | `SessionEnd` o se cerró el proceso |

## Varias sesiones

- En la barra, el texto resume: «N te necesita» si alguna está en `waiting`; si no, «N trabajando».
- Una sesión sin señales en 10 minutos se descarta (que un agente que muere sin `SessionEnd` no deje un foodie trabado).
- Una cría lleva `parent` = la sesión del padre; cuando el padre llega a `done`, sus crías se van.

## Otros agentes

Cada agente tiene su propia tabla de eventos → estados en `foo-add-agent`. Lo que no tiene equivalente queda en `thinking`.
