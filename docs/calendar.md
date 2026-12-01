# Calendario, CPU y memoria

Tres cosas para la barra. Decisiones: [ADR 0028 de Fu](https://github.com/0x0ar/fu/blob/main/docs/adr/0028-calendario-cpu-y-memoria.md).

## Calendario

Un clic en el **reloj** de la barra abre el mes: las flechas (o la rueda del mouse) pasan de mes, un clic en el título o en «Hoy» vuelve al actual, y hoy va resaltado. Los días de los meses vecinos que completan las filas se ven apagados. Siempre son seis filas, así el panel no cambia de alto al pasar de mes.

```sh
foo calendar              # el mes actual; hoy entre corchetes
foo calendar 2027-03      # otro mes (también 3, que es de este año)
foo calendar --json       # { year, month, name, week_start, today, weekdays, weeks: [{ week, days: [{ day, in_month, today }] }] }
```

Se configura con `calendar.week_start` (`monday` por defecto o `sunday`) y `calendar.week_numbers` (el número de semana ISO 8601 a la izquierda de cada fila; con la semana en domingo, la fila lleva el número del lunes que la sigue). Ver [config.md](config.md#calendario-y-recursos). Solo muestra fechas: no hay eventos ni agenda.

La fecha de hoy sale de `date` (la zona horaria del sistema). Los nombres de los meses y días van en español.

## Eventos

El calendario también muestra eventos: un **puntito por evento** (hasta tres) en cada día que tiene, y al elegir un día (un clic) abajo se ve su lista (la hora, o «todo» si dura el día) y un campo para **agregar** uno nuevo: `18:30 Reunión` (la hora es opcional). Un evento propio se quita con la ✕ de su renglón; los que vienen de un archivo `.ics` no tienen ✕ (se borran donde se crearon). Con `calendar.remind_minutes` (10 por defecto, 0 no avisa) llega una **notificación** unos minutos antes de cada evento con hora, una sola vez.

Hay dos fuentes:

- **Propios**: se guardan en `~/.local/share/foo/events.json` (o donde diga `FOO_EVENTS`).
- **Archivos `.ics`**: `calendar.ics` es una lista de archivos y carpetas (`~` vale por tu carpeta; de una carpeta se leen los `.ics` hasta tres niveles adentro, que es como `khal` guarda cada calendario). Se leen y **no se tocan**. Se entienden las repeticiones diarias, semanales (incluido `BYDAY`), mensuales y anuales con `INTERVAL`, `COUNT` y `UNTIL`; se ignoran las excepciones y los cambios de una sola ocurrencia, las horas en UTC se pasan a tu hora local y las de otras zonas con nombre se toman como hora local. Un `.ics` de más de 2 MB se saltea.

Un evento propio puede tener también **hora de fin** (`--end`), **lugar** (`--place`) y **notas** (`--notes`); de los `.ics` se leen `DTEND` (si cae el mismo día), `LOCATION` y `DESCRIPTION`. El aviso dice el lugar si lo hay. En la tarjeta, un clic en un evento propio lo pasa al campo de abajo para **editarlo** (Enter guarda, Esc cancela); el campo entiende `18:30-19:30 Reunión @ Sala 2`. «Agenda» (abajo a la derecha) cambia el mes por la lista de los próximos 30 días, y «Mes» vuelve.

```sh
foo calendar add "Reunión" --date 2026-12-01 --time 18:30 --end 19:30 --place "Sala 2"   # escribe el número del evento
foo calendar edit 3 --time 17:00 --place ""                       # cambia lo que se diga (un valor vacío borra; --allday quita la hora)
foo calendar add "Pagar la luz" --date mañana --repeat monthly   # hoy, mañana o AAAA-MM-DD; daily, weekly, monthly o yearly
foo calendar events                                               # los próximos 30 días (--from y --to cambian el rango; --json)
foo calendar remove 3                                             # quita un evento propio
foo calendar --json                                               # ahora cada día trae su fecha y cuántos eventos tiene
```

`foo calendar events --json` da `{ "from", "to", "events": [{ "id", "title", "date", "time", "repeat", "source", "end", "place", "notes" }] }` (`source` es `local` o `ics`; `time` es `null` si dura todo el día).

## CPU y memoria

Dos pastillas en la barra, con un ícono y el porcentaje (en una barra angosta, solo el ícono): una para el **procesador** y otra para la **memoria**. Si el uso llega a `stats.warn` (90 % por defecto), la pastilla se pone en el color de peligro. Un clic abre el panel:

- **Procesador:** el uso total, un cuadradito por núcleo y la carga promedio de 1, 5 y 15 minutos.
- **Memoria:** lo que está en uso del total (la caché y los búferes cuentan como libres: es lo que el kernel llama «disponible»), y el swap si hay.
- **Últimos minutos:** una línea con la evolución de la CPU, la memoria y la temperatura (unos 3 minutos con el panel abierto, desde que arrancó la shell; no se guarda).
- **Temperatura:** la del procesador, la de la placa de video (`amdgpu`, `radeon` o `nouveau`; la propietaria de NVIDIA no pasa por `hwmon`) (el sensor de paquete de `coretemp`, `Tctl` de `k10temp` o la zona térmica de un ARM) y los demás sensores con nombre (disco, placa de video...), de `/sys/class/hwmon`. Si el equipo no informa ninguno, la sección no aparece.
- **Procesos:** los 5 que más CPU y los 5 que más memoria usan. Recorrer `/proc` cuesta, así que solo se mide mientras el panel está abierto. La CPU de un proceso es el porcentaje de **un** núcleo (como `top`: uno con varios hilos puede pasar de 100).

La UI pregunta a `food` cada 2 segundos (cada segundo con el panel abierto), y solo con `stats.enabled`: apagado, no se mide nada. La CPU se mide entre un pedido y el siguiente, así que no hay un sondeo permanente.

```sh
foo stats                 # cpu, núcleos, memoria, swap, disco, tiempo encendido y temperatura (mide medio segundo)
foo stats --processes     # y los procesos que más CPU y memoria usan
foo stats --json          # { available, cpu: { percent, cores, load }, memory: { ... }, temperature, temperatures: [{ chip, label, celsius }], disk: { ... }, uptime_seconds, processes? }
```

- `disk`: el disco de `/`, leído con `statvfs` (sin lanzar `df`): `{ "available", "path": "/", "percent", "used_bytes", "total_bytes", "free_bytes" }`. `percent` es el `Use%` de `df`: lo usado sobre lo que puede usar una persona común (lo reservado para root no cuenta), redondeado para arriba; `free_bytes` es lo libre sin lo reservado.
- `uptime_seconds`: segundos desde que arrancó el equipo (`/proc/uptime`); 0 si no se pudo leer.
- La carga promedio ya estaba: es `cpu.load` (1, 5 y 15 minutos).
