//! `foo calendar` y `foo stats`: el calendario del mes, sus eventos y el uso de CPU y memoria.
//!
//! Ninguno necesita `food`: el calendario sale de la fecha de hoy y la configuración
//! (`calendar.*`), los eventos de un archivo propio y de los `.ics`, y las estadísticas de
//! `/proc`. Si `food` corre, se le avisa de un evento nuevo para que la UI lo vea ya. Decisiones:
//! docs/adr/0028-calendario-cpu-y-memoria.md y docs/adr/0034-calendario-con-eventos.md.

use foo_config::WeekStart;
use foo_i18n::t;
use foo_system::dates::{
    add_days, civil_from_days, days_from_civil, days_in_month, format_ymd, iso_week, parse_ymd, today,
    weekday_of,
};
use foo_system::events::{self, Details, Patch, Repeat};
use serde::Serialize;
use serde_json::json;

use crate::{nudge_food, print_json, CliError};

// Los nombres de los meses y los días que van en el `--json` (`name` y `weekdays`). Son parte del
// contrato y no se traducen; la salida para personas usa los mensajes `cli-calendar-*`.
const MONTHS: [&str; 12] = [
    "enero",
    "febrero",
    "marzo",
    "abril",
    "mayo",
    "junio",
    "julio",
    "agosto",
    "septiembre",
    "octubre",
    "noviembre",
    "diciembre",
];
const DAYS: [&str; 7] = ["lu", "ma", "mi", "ju", "vi", "sá", "do"]; // i18n: no (contrato del --json)

fn usage() -> CliError {
    CliError::Usage(t!("cli-calendar-usage"))
}

/// Comandos `foo calendar` y `foo stats`. `None` si `words` no es uno de ellos.
pub fn command(words: &[&str], json: bool) -> Option<Result<(), CliError>> {
    match words {
        ["calendar", "add", rest @ ..] => Some(add_event(rest, json)),
        ["calendar", "edit", id, rest @ ..] => Some(edit_event(id, rest, json)),
        ["calendar", "remove", id] => Some(remove_event(id, json)),
        ["calendar", "events", rest @ ..] => Some(list_events(rest, json)),
        ["calendar", rest @ ..] => Some(calendar(rest, json)),
        ["stats"] => Some(stats(false, json)),
        ["stats", "--processes"] | ["stats", "-p"] => Some(stats(true, json)),
        ["stats", ..] => Some(Err(usage())),
        _ => None,
    }
}

#[derive(Debug, Serialize, PartialEq, Eq)]
struct Day {
    day: i64,
    /// La fecha completa, `AAAA-MM-DD`.
    date: String,
    /// Es del mes que se muestra (y no del anterior o el siguiente que completan la fila).
    in_month: bool,
    today: bool,
    /// Cuántos eventos hay ese día.
    events: usize,
}

#[derive(Debug, Serialize, PartialEq, Eq)]
struct Week {
    /// Número de semana ISO.
    week: i64,
    days: Vec<Day>,
}

/// Las filas de un mes, de la semana que contiene el 1 a la que contiene el último día.
fn month_grid(year: i64, month: i64, week_start: WeekStart, today: (i64, i64, i64)) -> Vec<Week> {
    let first = days_from_civil(year, month, 1);
    let last = first + days_in_month(year, month) - 1;
    let offset = match week_start {
        WeekStart::Monday => weekday_of(first),
        WeekStart::Sunday => (weekday_of(first) + 1) % 7,
    };
    let today_days = days_from_civil(today.0, today.1, today.2);
    let mut weeks = Vec::new();
    let mut start = first - offset;
    while start <= last {
        // La semana ISO se toma del lunes de esa fila (con semana en domingo, el domingo cuenta para
        // la semana siguiente: se usa el lunes que le sigue).
        let monday = match week_start {
            WeekStart::Monday => start,
            WeekStart::Sunday => start + 1,
        };
        weeks.push(Week {
            week: iso_week(monday),
            days: (0..7)
                .map(|i| {
                    let d = start + i;
                    Day {
                        day: civil_from_days(d).2,
                        date: format_ymd(civil_from_days(d)),
                        in_month: (first..=last).contains(&d),
                        today: d == today_days,
                        events: 0,
                    }
                })
                .collect(),
        });
        start += 7;
    }
    weeks
}

/// `2026-11`, `11` (de este año) o nada (este mes).
fn parse_month(text: Option<&&str>, today: (i64, i64, i64)) -> Result<(i64, i64), CliError> {
    let Some(text) = text else { return Ok((today.0, today.1)) };
    let bad =
        || CliError::Usage(t!("cli-calendar-month-invalid", value = *text, usage = t!("cli-calendar-usage")));
    let (year, month) = match text.split_once('-') {
        Some((y, m)) => (y.parse::<i64>().map_err(|_| bad())?, m.parse::<i64>().map_err(|_| bad())?),
        None => (today.0, text.parse::<i64>().map_err(|_| bad())?),
    };
    if !(1..=12).contains(&month) || !(1..=9999).contains(&year) {
        return Err(bad());
    }
    Ok((year, month))
}

fn calendar(args: &[&str], json: bool) -> Result<(), CliError> {
    if args.len() > 1 {
        return Err(usage());
    }
    let config = foo_config::load()?;
    let today = today();
    let (year, month) = parse_month(args.first(), today)?;
    let start = config.calendar.week_start;
    let mut weeks = month_grid(year, month, start, today);
    // Cuántos eventos hay en cada día de la grilla (propios y de los `.ics`).
    if let (Some(first), Some(last)) =
        (weeks.first().and_then(|w| w.days.first()), weeks.last().and_then(|w| w.days.last()))
    {
        if let (Some(from), Some(to)) = (parse_ymd(&first.date), parse_ymd(&last.date)) {
            let found = events::collect(&events::store_path(), &config.calendar.ics, from, to);
            for day in weeks.iter_mut().flat_map(|w| w.days.iter_mut()) {
                day.events = found.iter().filter(|e| e.date == day.date).count();
            }
        }
    }
    // Los días de la semana en el orden de la grilla, de 1 (lunes) a 7 (domingo).
    let order: [i64; 7] = match start {
        WeekStart::Monday => [1, 2, 3, 4, 5, 6, 7],
        WeekStart::Sunday => [7, 1, 2, 3, 4, 5, 6],
    };
    let names: Vec<&str> = order.iter().map(|d| DAYS[(*d - 1) as usize]).collect();
    if json {
        return print_json(&json!({
            "year": year,
            "month": month,
            "name": MONTHS[(month - 1) as usize],
            "week_start": config.calendar.week_start,
            "today": { "year": today.0, "month": today.1, "day": today.2 },
            "weekdays": names,
            "weeks": weeks,
        }));
    }
    let numbers = config.calendar.week_numbers;
    let title = t!("cli-calendar-title", month = month, year = year.to_string());
    let width = if numbers { 32 } else { 28 };
    println!("{title:^width$}");
    println!(
        "{}{}",
        if numbers { "    " } else { "" },
        order.iter().map(|d| format!(" {} ", t!("cli-calendar-weekday", day = *d))).collect::<String>()
    );
    for week in &weeks {
        let mut line = if numbers { format!("{:>3} ", week.week) } else { String::new() };
        for d in &week.days {
            let cell = match (d.in_month, d.today) {
                (_, true) => format!("[{:>2}]", d.day),
                (true, false) => format!(" {:>2} ", d.day),
                (false, false) => "    ".to_string(),
            };
            line += &cell;
        }
        println!("{}", line.trim_end());
    }
    Ok(())
}

// ---- eventos ----

/// Saca `--flag VALOR` de los argumentos (en cualquier lugar).
fn take_flag<'a>(args: &[&'a str], flag: &str) -> Result<(Vec<&'a str>, Option<&'a str>), CliError> {
    let mut rest = Vec::new();
    let mut value = None;
    let mut iter = args.iter();
    while let Some(arg) = iter.next() {
        if *arg == flag {
            match iter.next() {
                Some(v) => value = Some(*v),
                None => return Err(CliError::Usage(t!("cli-option-missing-value", option = flag))),
            }
        } else {
            rest.push(*arg);
        }
    }
    Ok((rest, value))
}

/// `AAAA-MM-DD`, `hoy` o `mañana`.
fn parse_when(text: &str) -> Result<foo_system::dates::Date, CliError> {
    match text.trim().to_lowercase().as_str() {
        "hoy" | "today" => Ok(today()),
        "mañana" | "manana" | "tomorrow" => Ok(add_days(today(), 1)), // i18n: no (palabras que acepta)
        other => {
            parse_ymd(other).ok_or_else(|| CliError::Usage(t!("cli-calendar-date-invalid", value = text)))
        }
    }
}

fn add_event(args: &[&str], json: bool) -> Result<(), CliError> {
    let (rest, date) = take_flag(args, "--date")?;
    let (rest, time) = take_flag(&rest, "--time")?;
    let (rest, end) = take_flag(&rest, "--end")?;
    let (rest, place) = take_flag(&rest, "--place")?;
    let (rest, notes) = take_flag(&rest, "--notes")?;
    let (title_words, repeat) = take_flag(&rest, "--repeat")?;
    let title = title_words.join(" ");
    let repeat = match repeat {
        None => Repeat::None,
        Some(r) => {
            Repeat::parse(r).ok_or_else(|| CliError::Usage(t!("cli-calendar-repeat-invalid", value = r)))?
        }
    };
    let date = date.map(parse_when).transpose()?.unwrap_or_else(today);
    let details = Details { end, place, notes };
    let stored = events::add(&events::store_path(), &title, &format_ymd(date), time, repeat, &details)?;
    // La UI se entera ya (si `food` no corre, no pasa nada).
    nudge_food(r#"{"request":"calendar_refresh"}"#);
    if json {
        return print_json(&stored);
    }
    println!("{}", stored.id);
    Ok(())
}

fn edit_event(id: &str, args: &[&str], json: bool) -> Result<(), CliError> {
    if id.starts_with("ics:") {
        return Err(CliError::Usage(t!("cli-calendar-ics-read-only")));
    }
    let allday = args.contains(&"--allday");
    let args: Vec<&str> = args.iter().copied().filter(|a| *a != "--allday").collect();
    let (rest, title) = take_flag(&args, "--title")?;
    let (rest, date) = take_flag(&rest, "--date")?;
    let (rest, time) = take_flag(&rest, "--time")?;
    let (rest, end) = take_flag(&rest, "--end")?;
    let (rest, place) = take_flag(&rest, "--place")?;
    let (rest, notes) = take_flag(&rest, "--notes")?;
    let (rest, repeat) = take_flag(&rest, "--repeat")?;
    if !rest.is_empty() || (allday && time.is_some()) {
        return Err(usage());
    }
    let repeat = repeat
        .map(|r| {
            Repeat::parse(r).ok_or_else(|| CliError::Usage(t!("cli-calendar-repeat-invalid-edit", value = r)))
        })
        .transpose()?;
    let date = date.map(parse_when).transpose()?.map(format_ymd);
    let patch = Patch {
        title,
        date: date.as_deref(),
        time: if allday { Some("") } else { time },
        repeat,
        end,
        place,
        notes,
    };
    let Some(stored) = events::update(&events::store_path(), id, &patch)? else {
        return Err(CliError::Usage(t!("cli-calendar-event-not-found", id = id)));
    };
    nudge_food(r#"{"request":"calendar_refresh"}"#);
    if json {
        return print_json(&stored);
    }
    Ok(())
}

fn remove_event(id: &str, json: bool) -> Result<(), CliError> {
    if id.starts_with("ics:") {
        return Err(CliError::Usage(t!("cli-calendar-ics-read-only-remove")));
    }
    let removed = events::remove(&events::store_path(), id)?;
    if !removed {
        return Err(CliError::Usage(t!("cli-calendar-event-not-found", id = id)));
    }
    nudge_food(r#"{"request":"calendar_refresh"}"#);
    if json {
        return print_json(&json!({ "removed": id }));
    }
    Ok(())
}

fn list_events(args: &[&str], json: bool) -> Result<(), CliError> {
    let (rest, from) = take_flag(args, "--from")?;
    let (rest, to) = take_flag(&rest, "--to")?;
    if !rest.is_empty() {
        return Err(usage());
    }
    let from = from.map(parse_when).transpose()?.unwrap_or_else(today);
    let to = to.map(parse_when).transpose()?.unwrap_or_else(|| add_days(from, 30));
    let span = events::span_days(from, to);
    if !(1..=400).contains(&span) {
        return Err(CliError::Usage(t!("cli-calendar-range-invalid")));
    }
    let ics = foo_config::load()?.calendar.ics;
    let found = events::collect(&events::store_path(), &ics, from, to);
    if json {
        return print_json(&json!({ "from": format_ymd(from), "to": format_ymd(to), "events": found }));
    }
    if found.is_empty() {
        println!("{}", t!("cli-calendar-no-events", from = format_ymd(from), to = format_ymd(to)));
    }
    for e in &found {
        let repeat = match e.repeat {
            Repeat::None => String::new(),
            Repeat::Daily => format!("  {}", t!("cli-calendar-repeat-daily")),
            Repeat::Weekly => format!("  {}", t!("cli-calendar-repeat-weekly")),
            Repeat::Monthly => format!("  {}", t!("cli-calendar-repeat-monthly")),
            Repeat::Yearly => format!("  {}", t!("cli-calendar-repeat-yearly")),
        };
        let id = if e.source == foo_system::events::Source::Local {
            format!("  #{}", e.id)
        } else {
            "  (.ics)".into()
        };
        let when = match (e.time.as_deref(), e.end.as_deref()) {
            (Some(t), Some(end)) => format!("{t}-{end}"),
            (Some(t), None) => t.to_string(),
            _ => t!("cli-calendar-all-day"),
        };
        let place = e.place.as_deref().map(|p| format!("  @ {p}")).unwrap_or_default();
        println!("{} {:<11}  {}{place}{repeat}{id}", e.date, when, e.title);
    }
    Ok(())
}

// ---- estadísticas ----

fn gib(kb: u64) -> String {
    format!("{:.1}", kb as f64 / 1024.0 / 1024.0)
}

/// El tiempo encendido, en días y horas o en horas y minutos.
fn uptime(seconds: u64) -> String {
    let (days, hours, minutes) = (seconds / 86_400, seconds / 3600 % 24, seconds / 60 % 60);
    if days > 0 {
        t!("cli-duration-days-hours", days = days.to_string(), hours = hours.to_string())
    } else if hours > 0 {
        t!("cli-duration-hours-minutes", hours = hours.to_string(), minutes = format!("{minutes:02}"))
    } else {
        t!("cli-duration-minutes", minutes = minutes.to_string())
    }
}

fn stats(processes: bool, json: bool) -> Result<(), CliError> {
    use foo_system::{processes::Sampler as ProcessSampler, stats::Sampler};
    // Dos lecturas con una pausa: la CPU (y la de cada proceso) se mide entre las dos.
    let (mut sampler, mut procs) = (Sampler::new(), ProcessSampler::new());
    sampler.sample();
    if processes {
        procs.sample();
    }
    std::thread::sleep(std::time::Duration::from_millis(600));
    let stats = sampler.sample();
    let top = processes.then(|| procs.sample());
    if !stats.available {
        return Err(foo_system::Error::Unavailable(t!("cli-stats-proc-unreadable")).into());
    }
    if json {
        let mut value = serde_json::to_value(&stats).map_err(foo_compositor::Error::from)?;
        if let Some(top) = &top {
            value["processes"] = serde_json::to_value(top).map_err(foo_compositor::Error::from)?;
        }
        return print_json(&value);
    }
    // Etiqueta y valor: la etiqueta se alinea acá, en cualquier idioma.
    let row = |label: String, value: String| println!("{label:<8} {value}");
    let load = |i: usize| format!("{:.2}", stats.cpu.load[i]);
    let (percent, load1, load5, load15) = (stats.cpu.percent.to_string(), load(0), load(1), load(2));
    row(
        t!("cli-stats-label-cpu"),
        t!("cli-stats-cpu", percent = percent, load1 = load1, load5 = load5, load15 = load15),
    );
    row(
        t!("cli-stats-label-cores"),
        stats.cpu.cores.iter().map(|c| format!("{c}%")).collect::<Vec<_>>().join(" "),
    );
    let m = &stats.memory;
    let memory_value = |used: u64, total: u64, percent: String| {
        t!("cli-stats-memory", used = gib(used), total = gib(total), percent = percent)
    };
    row(t!("cli-stats-label-memory"), memory_value(m.used_kb, m.total_kb, m.percent.to_string()));
    if m.swap_total_kb > 0 {
        row(
            t!("cli-stats-label-swap"),
            memory_value(m.swap_used_kb, m.swap_total_kb, m.swap_percent.to_string()),
        );
    }
    let d = &stats.disk;
    if d.available {
        let gib_bytes = |b: u64| format!("{:.1}", b as f64 / 1024f64.powi(3));
        let (used, total, percent) =
            (gib_bytes(d.used_bytes), gib_bytes(d.total_bytes), d.percent.to_string());
        row(
            t!("cli-stats-label-disk"),
            t!("cli-stats-disk", used = used, total = total, percent = percent, path = d.path.as_str()),
        );
    }
    if stats.uptime_seconds > 0 {
        row(t!("cli-stats-label-uptime"), uptime(stats.uptime_seconds));
    }
    if let Some(c) = stats.temperature {
        row(t!("cli-stats-label-temperature"), t!("cli-stats-temperature-cpu", celsius = format!("{c:.0}")));
    }
    if let Some(c) = stats.gpu_temperature {
        row(t!("cli-stats-label-temperature"), t!("cli-stats-temperature-gpu", celsius = format!("{c:.0}")));
    }
    // El texto muestra los primeros; `--json` trae todos.
    for s in stats.temperatures.iter().filter(|s| Some(s.celsius) != stats.temperature).take(6) {
        println!("  {} {}: {:.0} °C", s.chip, s.label, s.celsius);
    }
    if let Some(top) = top {
        println!("{}", t!("cli-stats-top-cpu"));
        for p in &top.cpu {
            println!("  {:>6.1}%  {:<16} {}", p.cpu_percent, p.name, p.pid);
        }
        println!("{}", t!("cli-stats-top-memory"));
        for p in &top.memory {
            println!("  {:>7} MiB  {:<16} {}", p.memory_kb / 1024, p.name, p.pid);
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use foo_system::dates::parse_ymd;

    #[test]
    fn the_grid_has_whole_weeks_and_marks_today() {
        // Noviembre de 2026: el 1 es domingo y hoy es el 28.
        let monday = month_grid(2026, 11, WeekStart::Monday, (2026, 11, 28));
        assert_eq!(monday.len(), 6, "el 1 cae domingo: seis filas empezando en lunes");
        assert_eq!(monday[0].days.iter().map(|d| d.day).collect::<Vec<_>>(), [26, 27, 28, 29, 30, 31, 1]);
        assert_eq!(monday[0].days.iter().filter(|d| d.in_month).count(), 1);
        assert_eq!(monday.iter().flat_map(|w| &w.days).filter(|d| d.today).count(), 1);
        assert!(monday[4].days[5].today && monday[4].days[5].day == 28, "el 28 es sábado");
        assert_eq!(
            monday.last().unwrap().days.iter().map(|d| d.day).collect::<Vec<_>>(),
            [30, 1, 2, 3, 4, 5, 6]
        );
        let sunday = month_grid(2026, 11, WeekStart::Sunday, (2026, 11, 28));
        assert_eq!(sunday.len(), 5);
        assert_eq!(sunday[0].days.iter().map(|d| d.day).collect::<Vec<_>>(), [1, 2, 3, 4, 5, 6, 7]);
        assert!(sunday[0].days.iter().all(|d| d.in_month));
        // Con la semana en domingo, la fila se numera por su lunes (donde cae casi toda): el domingo
        // 1/11 es de la semana ISO 44, pero la fila entera lleva la 45 del lunes 2/11.
        assert_eq!(sunday[0].week, 45);
        assert_eq!(monday[0].week, 44, "el lunes 26/10 también es de la semana 44");
        // Hoy en otro mes: ningún día es hoy.
        let other = month_grid(2026, 10, WeekStart::Monday, (2026, 11, 28));
        assert!(!other.iter().flat_map(|w| &w.days).any(|d| d.today && d.in_month));
        // Febrero de 2027 empieza en lunes y tiene 28 días: cuatro filas justas.
        assert_eq!(month_grid(2027, 2, WeekStart::Monday, (2027, 2, 1)).len(), 4);
    }

    #[test]
    fn month_arguments_are_checked() {
        let today = (2026, 11, 28);
        let ok = |t: &str| parse_month(Some(&t), today).ok();
        assert_eq!(parse_month(None, today).ok(), Some((2026, 11)));
        assert_eq!(
            (ok("2027-03"), ok("3"), ok("1999-12")),
            (Some((2027, 3)), Some((2026, 3)), Some((1999, 12)))
        );
        for bad in ["", "13", "0", "2026-13", "2026-0", "abc", "2026-", "-5", "10000-01", "0-1", "2026-1-1"] {
            assert!(ok(bad).is_none(), "{bad:?}");
        }
        assert_eq!(parse_ymd("2026-11-28"), Some((2026, 11, 28)));
        assert_eq!(parse_ymd("2026-13-01"), None);
        assert_eq!(parse_ymd("2026-11-28-1"), None);
        assert_eq!(parse_ymd("hoy"), None);
    }

    #[test]
    fn memory_is_shown_in_gib() {
        assert_eq!(gib(16 * 1024 * 1024), "16.0");
        assert_eq!(gib(1536 * 1024), "1.5");
        assert_eq!(gib(0), "0.0");
    }

    #[test]
    fn uptime_is_shown_in_days_hours_or_minutes() {
        foo_i18n::set_language("es");
        assert_eq!(uptime(3 * 86_400 + 5 * 3600 + 59), "3 d 5 h");
        assert_eq!(uptime(2 * 3600 + 7 * 60), "2 h 07 min");
        assert_eq!(uptime(59 * 60 + 30), "59 min");
    }
}
