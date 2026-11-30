---
titulo: Calendario y recursos
nav: Calendario y recursos
orden: 5
resumen: El calendario con eventos propios y de archivos .ics, los avisos antes de cada evento, y el uso de CPU, memoria y temperatura.
---

# Calendario y recursos

## El calendario

Se abre desde el **reloj** de la barra. Flechas (o la rueda del mouse) para pasar de mes, y «Hoy» para volver. Cada día con eventos lleva un puntito por evento (hasta tres); un clic en un día muestra su lista.

```sh
foo calendar                  # el mes, en texto (hoy entre corchetes)
foo calendar 2027-02          # otro mes
foo config set calendar.week_start sunday     # la semana empieza en domingo
foo config set calendar.week_numbers true     # el número de semana a la izquierda
```

### Eventos propios

En la tarjeta del calendario, elegí un día y escribí abajo: `18:30-19:30 Reunión @ Sala 2` (la hora, el fin y el lugar son opcionales). Un clic en un evento propio lo pasa al campo para **editarlo**; la ✕ lo quita. El botón **Agenda** cambia el mes por la lista de los próximos 30 días.

Todo eso también se hace desde la terminal:

```sh
foo calendar add "Reunión" --date 2027-03-01 --time 18:30 --end 19:30 --place "Sala 2"
foo calendar add "Pagar la luz" --date mañana --repeat monthly     # daily, weekly, monthly o yearly
foo calendar events                          # los próximos 30 días (--from y --to cambian el rango)
foo calendar edit 3 --time 17:00 --place ""  # cambia lo que digas (un valor vacío borra; --allday quita la hora)
foo calendar remove 3
```

Se guardan en `~/.local/share/foo/events.json`.

### Calendarios de otros programas (`.ics`)

foo **lee** archivos `.ics` (los que sincronizan `khal`, `vdirsyncer` o Thunderbird) y **nunca los modifica**:

```sh
foo config set calendar.ics '["~/.local/share/khal/calendars"]'
```

Entiende las repeticiones diarias, semanales (con `BYDAY`), mensuales y anuales, con `INTERVAL`, `COUNT` y `UNTIL`. Las horas en UTC se pasan a tu hora local. No entiende las excepciones ni los cambios de una sola ocurrencia, y los eventos no pueden durar varios días.

### Avisos

Unos minutos antes de cada evento con hora llega una **notificación**, una sola vez. Se ajusta con `calendar.remind_minutes` (10 por defecto; 0 no avisa).

## CPU, memoria y temperatura

Las pastillas de la barra muestran el uso; un clic abre el panel con el detalle:

- **CPU y memoria:** total, por núcleo, carga y swap.
- **Últimos minutos:** una línea con la evolución de CPU, memoria y temperatura (desde que arrancó la barra).
- **Temperatura:** la del procesador, la de la placa de video (`amdgpu`, `radeon` o `nouveau`) y los demás sensores del equipo.
- **Procesos:** los 5 que más CPU y los 5 que más memoria usan (solo se miden con el panel abierto, porque recorrer `/proc` cuesta).

```sh
foo stats                  # CPU, núcleos, memoria, swap y temperatura
foo stats --processes      # y los procesos que más usan
foo stats --json
```

Las pastillas se apagan con `stats.enabled` y se ponen en alerta desde `stats.warn` (por ciento).

## Más detalle

[Calendario y recursos](../../docs/calendar.md) · [Pendientes del calendario](../../docs/todo.md)
