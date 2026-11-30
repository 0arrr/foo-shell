# Robotín, el foodie principal

Sacado de `project/Pets.dc.html` (especie `robot`). Coordenadas en el `viewBox 0 -22 100 122`; el piso está en `y = 94`.

## Paleta

| Índice | Uso | Color |
|---|---|---|
| 0 | Degradado del cuerpo (abajo a la izquierda) | `#00B8FF` |
| 1 | Degradado del cuerpo (arriba a la derecha), brillo de la antena, acentos | `#6CFFB8` |
| 2 | Cara (centro del degradado radial) | `#141133` |
| 3 | Cara (borde del degradado radial) | `#1F1B4D` |
| 4 | Ojos y boca | `#FFFFFF` |
| 5 | Acento | `#6CFFB8` |

## Anclas

`eye_y 46` · `mouth_y 59` · `eye_dx 9.5` · `top 10` · centro de la cara `c = (50, 48)`

## Cuerpo, de atrás hacia adelante

1. **Antena:** línea de `(50, 20)` a `(50, 9)`, trazo `#00B8FF` de 2.6.
2. **Bolita de la antena:** elipse en `(50, 7)`, radio 3.6, color `#6CFFB8`, con opacidad que late: `0.45 + 0.55 · (0.5 + 0.5 · sin(t · 5))`.
3. **Base:** rectángulo redondeado `(39, 76, 22 × 13, radio 6)` con degradado lineal de `(39, 89)` a `(61, 76)`.
4. **Cabeza («orb»):** rectángulo redondeado `(16, 20, 68 × 56, radio 24)` con degradado lineal de la paleta 0→1; encima, la cara: el mismo rectángulo escalado a 0.87 alrededor del centro, corrido `(2.4, −2.2)`, con degradado radial 3→2.

Encima van los ojos, la boca, los accesorios del estado y el movimiento, que son del motor (ver [states.md](states.md)).

## Movimiento común

- Sombra: elipse en `(50, 95)`, `24 × 3.2`, color 0 al 22 %, se achica cuando salta.
- Parpadeo cada ~3.7 s (menos en `waiting`).
- En `idle` camina de un lado al otro (`sin(t · 0.35)` · 18 px) y se da vuelta según hacia dónde va.
