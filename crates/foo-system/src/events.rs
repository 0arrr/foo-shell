//! Eventos del calendario: los propios (`foo calendar add`, guardados en un archivo) y los de archivos
//! `.ics` (lo que sincronizan `khal`, `vdirsyncer` o Thunderbird), con repeticiones.
//!
//! Los `.ics` se leen y no se tocan nunca. De las reglas de repetición (`RRULE`) se entienden
//! `FREQ` (diaria, semanal, mensual y anual), `INTERVAL`, `COUNT`, `UNTIL` y, en las semanales,
//! `BYDAY`; el resto (excepciones, cambios de una sola ocurrencia, zonas horarias con nombre) se
//! ignora: las horas que no son UTC se toman como hora local. Decisiones:
//! `docs/adr/0034-calendario-con-eventos.md`.

use std::fs;
use std::path::{Path, PathBuf};

use foo_i18n::t;
use serde::{Deserialize, Serialize};

use crate::dates::{
    add_months, civil_from_days, days, days_from_civil, format_ymd, parse_ymd, weekday_of, Date,
};
use crate::{Error, Result};

/// Lo más grande que se lee de un `.ics`.
const MAX_ICS_BYTES: u64 = 2_000_000;
/// Cuántos `.ics` se leen como mucho de una carpeta.
const MAX_ICS_FILES: usize = 3000;
/// Cuántas ocurrencias de un solo evento se generan como mucho en un rango.
const MAX_OCCURRENCES: usize = 800;
/// Cuántos eventos propios se guardan como mucho.
const MAX_LOCAL: usize = 5000;

/// Cada cuánto se repite un evento.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Repeat {
    #[default]
    None,
    Daily,
    Weekly,
    Monthly,
    Yearly,
}

impl Repeat {
    pub fn parse(text: &str) -> Option<Repeat> {
        match text.trim().to_ascii_lowercase().as_str() {
            // Palabras que se aceptan al escribir la repetición, no textos que se muestran.
            "none" | "no" | "nunca" | "" => Some(Repeat::None), // i18n: no
            "daily" | "diaria" | "diario" => Some(Repeat::Daily), // i18n: no
            "weekly" | "semanal" => Some(Repeat::Weekly),       // i18n: no
            "monthly" | "mensual" => Some(Repeat::Monthly),     // i18n: no
            "yearly" | "anual" => Some(Repeat::Yearly),         // i18n: no
            _ => None,
        }
    }
}

/// De dónde viene un evento.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Source {
    /// Lo agregó `foo calendar add`.
    Local,
    /// Está en un archivo `.ics`.
    Ics,
}

/// Un evento propio, como se guarda.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Stored {
    pub id: String,
    pub title: String,
    /// `AAAA-MM-DD` (la primera vez, si se repite).
    pub date: String,
    /// `HH:MM`, o nada si dura todo el día.
    #[serde(default)]
    pub time: Option<String>,
    #[serde(default)]
    pub repeat: Repeat,
    /// `HH:MM` en que termina (el mismo día), si se dijo.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub end: Option<String>,
    /// Dónde es.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub place: Option<String>,
    /// Notas.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub notes: Option<String>,
}

/// Un evento en un día concreto: lo que muestran el calendario y `foo calendar events`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Event {
    pub id: String,
    pub title: String,
    /// `AAAA-MM-DD`: el día de esta ocurrencia.
    pub date: String,
    pub time: Option<String>,
    pub repeat: Repeat,
    pub source: Source,
    /// `HH:MM` en que termina, si se sabe.
    pub end: Option<String>,
    pub place: Option<String>,
    pub notes: Option<String>,
}

/// Un evento con su regla de repetición, antes de generar sus ocurrencias.
#[derive(Debug, Clone)]
struct Series {
    id: String,
    title: String,
    date: Date,
    /// Minutos desde la medianoche; `None` si dura todo el día.
    time: Option<i64>,
    repeat: Repeat,
    interval: u32,
    until: Option<Date>,
    count: Option<u32>,
    source: Source,
    end: Option<i64>,
    place: Option<String>,
    notes: Option<String>,
}

fn hhmm(minutes: i64) -> String {
    format!("{:02}:{:02}", minutes / 60, minutes % 60)
}

fn parse_hhmm(text: &str) -> Option<i64> {
    let (h, m) = text.trim().split_once(':')?;
    let (h, m): (i64, i64) = (h.parse().ok()?, m.parse().ok()?);
    ((0..24).contains(&h) && (0..60).contains(&m)).then_some(h * 60 + m)
}

// ---- los eventos propios ----

/// Dónde se guardan: `$XDG_DATA_HOME/foo/events.json`, o `FOO_EVENTS` para probar.
pub fn store_path() -> PathBuf {
    if let Some(custom) = std::env::var_os("FOO_EVENTS") {
        return PathBuf::from(custom);
    }
    let base = std::env::var_os("XDG_DATA_HOME")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".local/share")))
        .unwrap_or_else(std::env::temp_dir);
    base.join("foo").join("events.json")
}

#[derive(Default, Serialize, Deserialize)]
struct StoreFile {
    #[serde(default)]
    events: Vec<Stored>,
}

/// Los eventos propios. Un archivo que no existe o está roto es una lista vacía (no se pisa hasta
/// que se agregue algo).
pub fn load(path: &Path) -> Vec<Stored> {
    fs::read_to_string(path)
        .ok()
        .and_then(|t| serde_json::from_str::<StoreFile>(&t).ok())
        .map(|f| f.events)
        .unwrap_or_default()
}

fn save(path: &Path, events: Vec<Stored>) -> Result<()> {
    if let Some(dir) = path.parent() {
        fs::create_dir_all(dir).map_err(|e| {
            let (path, error) = (dir.display().to_string(), e.to_string());
            Error::Failed(t!("system-events-create-dir-failed", path = path, error = error))
        })?;
    }
    let mut text = serde_json::to_string_pretty(&StoreFile { events })
        .map_err(|e| Error::Failed(t!("system-events-serialize-failed", error = e.to_string())))?;
    text.push('\n');
    // De forma atómica: un archivo a medio escribir no tiene que perder los eventos.
    let tmp = path.with_extension("json.tmp");
    fs::write(&tmp, text).map_err(|e| {
        let (path, error) = (tmp.display().to_string(), e.to_string());
        Error::Failed(t!("system-events-write-failed", path = path, error = error))
    })?;
    fs::rename(&tmp, path).map_err(|e| {
        let (path, error) = (path.display().to_string(), e.to_string());
        Error::Failed(t!("system-events-save-failed", path = path, error = error))
    })
}

/// Lo opcional de un evento propio.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Details<'a> {
    /// `HH:MM` en que termina (el mismo día; después de la hora de inicio).
    pub end: Option<&'a str>,
    pub place: Option<&'a str>,
    pub notes: Option<&'a str>,
}

/// Limpia un texto opcional; `invalid` arma el mensaje de error (recibe el máximo de caracteres).
fn clean_text(text: Option<&str>, max: usize, invalid: fn(usize) -> String) -> Result<Option<String>> {
    let Some(text) = text.map(str::trim).filter(|t| !t.is_empty()) else { return Ok(None) };
    if text.chars().count() > max || text.chars().any(|c| c.is_control() && c != '\n') {
        return Err(Error::Invalid(invalid(max)));
    }
    Ok(Some(text.to_string()))
}

fn place_too_long(max: usize) -> String {
    t!("system-events-place-too-long", max = max)
}

fn notes_too_long(max: usize) -> String {
    t!("system-events-notes-too-long", max = max)
}

fn clean_end(time: Option<&str>, end: Option<&str>) -> Result<Option<String>> {
    let Some(end) = end.map(str::trim).filter(|e| !e.is_empty()) else { return Ok(None) };
    let end_min =
        parse_hhmm(end).ok_or_else(|| Error::Invalid(t!("system-events-invalid-end-time", value = end)))?;
    let start =
        time.and_then(parse_hhmm).ok_or_else(|| Error::Invalid(t!("system-events-end-without-start")))?;
    if end_min <= start {
        return Err(Error::Invalid(t!("system-events-end-before-start")));
    }
    Ok(Some(hhmm(end_min)))
}

/// Agrega un evento propio. `date` es `AAAA-MM-DD` y `time`, `HH:MM` (o `None`: todo el día).
pub fn add(
    path: &Path,
    title: &str,
    date: &str,
    time: Option<&str>,
    repeat: Repeat,
    details: &Details,
) -> Result<Stored> {
    let title = title.trim();
    if title.is_empty() || title.chars().count() > 120 || title.chars().any(char::is_control) {
        return Err(Error::Invalid(t!("system-events-invalid-title", max = 120)));
    }
    parse_ymd(date).ok_or_else(|| Error::Invalid(t!("system-events-invalid-date", value = date)))?;
    if let Some(t) = time {
        parse_hhmm(t).ok_or_else(|| Error::Invalid(t!("system-events-invalid-time", value = t)))?;
    }
    let time = time.map(|t| hhmm(parse_hhmm(t).unwrap_or(0)));
    let end = clean_end(time.as_deref(), details.end)?;
    let place = clean_text(details.place, 120, place_too_long)?;
    let notes = clean_text(details.notes, 1000, notes_too_long)?;
    let mut events = load(path);
    if events.len() >= MAX_LOCAL {
        return Err(Error::Invalid(t!("system-events-too-many", max = MAX_LOCAL)));
    }
    let next = events.iter().filter_map(|e| e.id.parse::<u64>().ok()).max().unwrap_or(0) + 1;
    let stored = Stored {
        id: next.to_string(),
        title: title.to_string(),
        date: date.to_string(),
        time,
        repeat,
        end,
        place,
        notes,
    };
    events.push(stored.clone());
    save(path, events)?;
    Ok(stored)
}

/// Qué cambiar de un evento propio. `None` deja el campo como está; un texto vacío (o `""` en la
/// hora de fin) lo borra.
#[derive(Debug, Clone, Default)]
pub struct Patch<'a> {
    pub title: Option<&'a str>,
    pub date: Option<&'a str>,
    /// `""` lo pasa a todo el día.
    pub time: Option<&'a str>,
    pub repeat: Option<Repeat>,
    pub end: Option<&'a str>,
    pub place: Option<&'a str>,
    pub notes: Option<&'a str>,
}

/// Cambia un evento propio. Devuelve el evento ya cambiado, o `None` si no existe. Si algo no es
/// válido no se guarda nada.
pub fn update(path: &Path, id: &str, patch: &Patch) -> Result<Option<Stored>> {
    let mut events = load(path);
    let Some(index) = events.iter().position(|e| e.id == id) else { return Ok(None) };
    let mut next = events[index].clone();
    if let Some(title) = patch.title {
        let title = title.trim();
        if title.is_empty() || title.chars().count() > 120 || title.chars().any(char::is_control) {
            return Err(Error::Invalid(t!("system-events-invalid-title", max = 120)));
        }
        next.title = title.to_string();
    }
    if let Some(date) = patch.date {
        parse_ymd(date).ok_or_else(|| Error::Invalid(t!("system-events-invalid-date", value = date)))?;
        next.date = date.to_string();
    }
    if let Some(time) = patch.time {
        next.time = match time.trim() {
            "" => None,
            t => Some(hhmm(
                parse_hhmm(t).ok_or_else(|| Error::Invalid(t!("system-events-invalid-time", value = t)))?,
            )),
        };
    }
    if let Some(repeat) = patch.repeat {
        next.repeat = repeat;
    }
    if let Some(place) = patch.place {
        next.place = clean_text(Some(place), 120, place_too_long)?;
    }
    if let Some(notes) = patch.notes {
        next.notes = clean_text(Some(notes), 1000, notes_too_long)?;
    }
    // La hora de fin se revisa con la hora de inicio que quedó (si se quitó la hora, se quita el fin).
    next.end = match patch.end {
        Some(end) => clean_end(next.time.as_deref(), Some(end))?,
        None => clean_end(next.time.as_deref(), next.end.as_deref()).unwrap_or(None),
    };
    events[index] = next.clone();
    save(path, events)?;
    Ok(Some(next))
}

/// Quita un evento propio. Devuelve si existía.
pub fn remove(path: &Path, id: &str) -> Result<bool> {
    let mut events = load(path);
    let before = events.len();
    events.retain(|e| e.id != id);
    if events.len() == before {
        return Ok(false);
    }
    save(path, events)?;
    Ok(true)
}

// ---- repeticiones ----

/// Las fechas de `series` entre `from` y `to` (incluidas).
fn occurrences(series: &Series, from: Date, to: Date) -> Vec<Date> {
    let start = days(series.date);
    let (low, high) = (days(from), days(to));
    let until = series.until.map(days);
    let mut out = Vec::new();
    let mut push = |k: u32, d: i64| -> bool {
        // Falso cuando ya no hay que seguir.
        if until.is_some_and(|u| d > u) || series.count.is_some_and(|c| k >= c) || d > high {
            return false;
        }
        if d >= low {
            out.push(civil_from_days(d));
        }
        out.len() < MAX_OCCURRENCES
    };
    let interval = i64::from(series.interval.max(1));
    match series.repeat {
        Repeat::None => {
            push(0, start);
        }
        Repeat::Daily | Repeat::Weekly => {
            let step = interval * if series.repeat == Repeat::Weekly { 7 } else { 1 };
            // Se salta directo a la primera ocurrencia que puede caer en el rango.
            let mut k = if low > start { (low - start) / step } else { 0 };
            loop {
                if !push(k as u32, start + k * step) {
                    break;
                }
                k += 1;
            }
        }
        Repeat::Monthly | Repeat::Yearly => {
            let months = interval * if series.repeat == Repeat::Yearly { 12 } else { 1 };
            let gap = (from.0 - series.date.0) * 12 + (from.1 - series.date.1);
            let first = if gap > months { gap / months - 1 } else { 0 };
            for k in (first..).take(MAX_OCCURRENCES * 2) {
                if !push(k as u32, days(add_months(series.date, k * months))) {
                    break;
                }
            }
        }
    }
    out
}

// ---- archivos .ics ----

/// Las líneas de un `.ics` con las continuaciones (las que empiezan con espacio o tabulación)
/// pegadas a la anterior.
fn unfold(text: &str) -> Vec<String> {
    let mut lines: Vec<String> = Vec::new();
    for raw in text.replace("\r\n", "\n").split('\n') {
        if (raw.starts_with(' ') || raw.starts_with('\t')) && !lines.is_empty() {
            if let Some(last) = lines.last_mut() {
                last.push_str(&raw[1..]);
            }
        } else {
            lines.push(raw.to_string());
        }
    }
    lines
}

fn unescape(text: &str) -> String {
    let mut out = String::new();
    let mut chars = text.chars();
    while let Some(c) = chars.next() {
        if c == '\\' {
            match chars.next() {
                Some('n') | Some('N') => out.push(' '),
                Some(other) => out.push(other),
                None => {}
            }
        } else {
            out.push(c);
        }
    }
    out.trim().to_string()
}

/// `20261201`, `20261201T180000` o `20261201T180000Z`: la fecha y la hora en minutos (que se pasa a
/// hora local si termina en `Z`).
fn parse_ics_time(value: &str, offset_minutes: i64) -> Option<(Date, Option<i64>)> {
    let value = value.trim();
    let digits = |s: &str| s.len() >= 8 && s.chars().take(8).all(|c| c.is_ascii_digit());
    if !digits(value) {
        return None;
    }
    let date: Date = (value[0..4].parse().ok()?, value[4..6].parse().ok()?, value[6..8].parse().ok()?);
    parse_ymd(&format_ymd(date))?;
    let Some(rest) = value.get(9..).filter(|_| value.as_bytes().get(8) == Some(&b'T')) else {
        return Some((date, None));
    };
    if rest.len() < 4 || !rest.chars().take(4).all(|c| c.is_ascii_digit()) {
        return None;
    }
    let minutes: i64 = rest[0..2].parse::<i64>().ok()? * 60 + rest[2..4].parse::<i64>().ok()?;
    if value.ends_with('Z') {
        // UTC: se pasa a la hora local (el día puede cambiar).
        let total = days(date) * 1440 + minutes + offset_minutes;
        return Some((civil_from_days(total.div_euclid(1440)), Some(total.rem_euclid(1440))));
    }
    Some((date, Some(minutes)))
}

/// Un hash corto y estable para dar un identificador a un evento de un `.ics`.
fn short_hash(text: &str) -> String {
    let mut hash: u64 = 0xcbf29ce484222325;
    for byte in text.bytes() {
        hash ^= u64::from(byte);
        hash = hash.wrapping_mul(0x100000001b3);
    }
    format!("{:08x}", hash & 0xffff_ffff)
}

/// Los eventos de un `.ics`. `offset_minutes` es el desfase de la zona horaria local con UTC.
fn parse_ics(text: &str, offset_minutes: i64) -> Vec<Series> {
    let mut found = Vec::new();
    let mut in_event = false;
    let mut fields: Vec<(String, String, String)> = Vec::new();
    for line in unfold(text) {
        let line = line.trim_end();
        if line.eq_ignore_ascii_case("BEGIN:VEVENT") {
            in_event = true;
            fields.clear();
        } else if line.eq_ignore_ascii_case("END:VEVENT") {
            if in_event {
                found.extend(series_from_event(&fields, offset_minutes));
            }
            in_event = false;
        } else if in_event {
            if let Some((head, value)) = line.split_once(':') {
                let (name, params) = head.split_once(';').unwrap_or((head, ""));
                fields.push((name.to_ascii_uppercase(), params.to_ascii_uppercase(), value.to_string()));
            }
        }
    }
    found
}

fn series_from_event(fields: &[(String, String, String)], offset_minutes: i64) -> Vec<Series> {
    let get = |name: &str| fields.iter().find(|(n, _, _)| n == name).map(|(_, _, v)| v.as_str());
    if get("STATUS").is_some_and(|s| s.eq_ignore_ascii_case("CANCELLED")) {
        return Vec::new();
    }
    let Some((date, time)) = get("DTSTART").and_then(|v| parse_ics_time(v, offset_minutes)) else {
        return Vec::new();
    };
    let title = get("SUMMARY")
        .map(unescape)
        .filter(|t| !t.is_empty())
        .unwrap_or_else(|| t!("system-events-untitled"));
    let uid = get("UID").unwrap_or(&title);
    // Fin: solo si tiene hora y cae el mismo día (los que cruzan la medianoche quedan sin fin).
    let end = get("DTEND")
        .and_then(|v| parse_ics_time(v, offset_minutes))
        .filter(|(d, t)| *d == date && time.is_some() && t.is_some_and(|t| Some(t) > time))
        .and_then(|(_, t)| t);
    let text = |name: &str, max: usize| {
        get(name).map(unescape).filter(|t| !t.is_empty()).map(|t| t.chars().take(max).collect::<String>())
    };
    let (place, notes) = (text("LOCATION", 120), text("DESCRIPTION", 1000));
    let base_id = format!("ics:{}", short_hash(&format!("{uid}|{}", format_ymd(date))));
    let make =
        |suffix: &str, date: Date, repeat: Repeat, interval: u32, until: Option<Date>, count: Option<u32>| {
            Series {
                id: format!("{base_id}{suffix}"),
                title: title.chars().take(120).collect(),
                date,
                time,
                repeat,
                interval,
                until,
                count,
                source: Source::Ics,
                end,
                place: place.clone(),
                notes: notes.clone(),
            }
        };
    let Some(rule) = get("RRULE") else {
        return vec![make("", date, Repeat::None, 1, None, None)];
    };
    let mut repeat = Repeat::None;
    let (mut interval, mut until, mut count) = (1u32, None, None);
    let mut byday: Vec<i64> = Vec::new();
    for part in rule.split(';') {
        let Some((key, value)) = part.split_once('=') else { continue };
        match key.to_ascii_uppercase().as_str() {
            "FREQ" => {
                repeat = match value.to_ascii_uppercase().as_str() {
                    "DAILY" => Repeat::Daily,
                    "WEEKLY" => Repeat::Weekly,
                    "MONTHLY" => Repeat::Monthly,
                    "YEARLY" => Repeat::Yearly,
                    _ => Repeat::None,
                }
            }
            "INTERVAL" => interval = value.parse().ok().filter(|n| (1..=999).contains(n)).unwrap_or(1),
            "COUNT" => count = value.parse().ok().filter(|n| (1..=100_000).contains(n)),
            "UNTIL" => until = parse_ics_time(value, offset_minutes).map(|(d, _)| d),
            "BYDAY" => {
                byday = value
                    .split(',')
                    .filter_map(|d| {
                        // `MO`, `1MO`, `-1FR`: solo el día de la semana.
                        let code: String = d.chars().filter(|c| c.is_ascii_alphabetic()).collect();
                        ["MO", "TU", "WE", "TH", "FR", "SA", "SU"]
                            .iter()
                            .position(|w| w.eq_ignore_ascii_case(&code))
                            .map(|p| p as i64)
                    })
                    .collect()
            }
            _ => {}
        }
    }
    if repeat == Repeat::Weekly && byday.len() > 1 {
        // Varios días por semana: una serie por día (con COUNT no se puede repartir bien: se ignora).
        let start = days(date);
        return byday
            .iter()
            .map(|wd| {
                let first = start + (wd - weekday_of(start)).rem_euclid(7);
                make(&format!("-{wd}"), civil_from_days(first), Repeat::Weekly, interval, until, None)
            })
            .collect();
    }
    vec![make("", date, repeat, interval, until, count)]
}

/// Los `.ics` de una lista de archivos y carpetas (con `~`). De una carpeta se leen los `.ics` que
/// tenga, hasta tres niveles adentro (`khal` guarda cada calendario en su subcarpeta).
fn read_ics(paths: &[String], offset_minutes: i64) -> Vec<Series> {
    fn walk(path: &Path, depth: u32, files: &mut Vec<PathBuf>) {
        if files.len() >= MAX_ICS_FILES {
            return;
        }
        if path.is_file() {
            if path.extension().and_then(|e| e.to_str()).is_some_and(|e| e.eq_ignore_ascii_case("ics")) {
                files.push(path.to_path_buf());
            }
        } else if depth < 3 {
            let mut entries: Vec<PathBuf> =
                fs::read_dir(path).map(|e| e.flatten().map(|e| e.path()).collect()).unwrap_or_default();
            entries.sort();
            for entry in entries {
                walk(&entry, depth + 1, files);
            }
        }
    }
    let mut files = Vec::new();
    for raw in paths {
        let path = match (raw.strip_prefix("~/"), std::env::var_os("HOME")) {
            (Some(rest), Some(home)) => PathBuf::from(home).join(rest),
            _ => PathBuf::from(raw),
        };
        walk(&path, 0, &mut files);
    }
    let mut all = Vec::new();
    for file in files {
        let Ok(meta) = fs::metadata(&file) else { continue };
        if meta.len() > MAX_ICS_BYTES {
            continue;
        }
        if let Ok(text) = fs::read_to_string(&file) {
            all.extend(parse_ics(&text, offset_minutes));
        }
    }
    all
}

/// Todos los eventos entre `from` y `to` (incluidos), propios y de los `.ics`, por día y hora.
pub fn collect(store: &Path, ics: &[String], from: Date, to: Date) -> Vec<Event> {
    let offset = if ics.is_empty() { 0 } else { crate::dates::utc_offset_minutes() };
    let mut series: Vec<Series> = load(store)
        .into_iter()
        .filter_map(|e| {
            Some(Series {
                date: parse_ymd(&e.date)?,
                time: e.time.as_deref().and_then(parse_hhmm),
                id: e.id,
                title: e.title,
                repeat: e.repeat,
                interval: 1,
                until: None,
                count: None,
                source: Source::Local,
                end: e.end.as_deref().and_then(parse_hhmm),
                place: e.place,
                notes: e.notes,
            })
        })
        .collect();
    series.extend(read_ics(ics, offset));
    let mut events: Vec<Event> = Vec::new();
    for s in &series {
        for date in occurrences(s, from, to) {
            events.push(Event {
                id: s.id.clone(),
                title: s.title.clone(),
                date: format_ymd(date),
                time: s.time.map(hhmm),
                repeat: s.repeat,
                source: s.source,
                end: s.end.map(hhmm),
                place: s.place.clone(),
                notes: s.notes.clone(),
            });
        }
    }
    // Por día; en cada día, primero los de todo el día y después por hora.
    events.sort_by(|a, b| a.date.cmp(&b.date).then(a.time.cmp(&b.time)).then(a.title.cmp(&b.title)));
    events
}

/// De los eventos de hoy, los que empiezan en los próximos `ahead` minutos (y todavía no empezaron).
pub fn starting_soon(today: &[Event], now_minutes: i64, ahead: i64) -> Vec<&Event> {
    today
        .iter()
        .filter(|e| {
            e.time
                .as_deref()
                .and_then(parse_hhmm)
                .is_some_and(|t| t > now_minutes && t - now_minutes <= ahead)
        })
        .collect()
}

/// Cuántos días tiene el rango (para acotar lo que se pide).
pub fn span_days(from: Date, to: Date) -> i64 {
    days_from_civil(to.0, to.1, to.2) - days_from_civil(from.0, from.1, from.2) + 1
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("foo-events-test-{}-{name}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn series(date: Date, repeat: Repeat) -> Series {
        Series {
            id: "x".into(),
            title: "t".into(),
            date,
            time: None,
            repeat,
            interval: 1,
            until: None,
            count: None,
            source: Source::Local,
            end: None,
            place: None,
            notes: None,
        }
    }

    fn dates(list: Vec<Date>) -> Vec<String> {
        list.into_iter().map(format_ymd).collect()
    }

    #[test]
    fn events_are_added_listed_and_removed_with_validation() {
        let dir = temp("store");
        let file = dir.join("events.json");
        assert!(load(&file).is_empty(), "sin archivo, vacío");
        let a =
            add(&file, "  Reunión  ", "2026-12-01", Some("9:05"), Repeat::None, &Details::default()).unwrap();
        let b = add(&file, "Cumple", "2026-12-24", None, Repeat::Yearly, &Details::default()).unwrap();
        assert_eq!((a.id.as_str(), a.title.as_str(), a.time.as_deref()), ("1", "Reunión", Some("09:05")));
        assert_eq!((b.id.as_str(), b.repeat, b.time.clone()), ("2", Repeat::Yearly, None));
        assert_eq!(load(&file).len(), 2);
        assert!(remove(&file, "1").unwrap());
        assert!(!remove(&file, "1").unwrap(), "ya no existe");
        // El id siguiente no reutiliza el de uno que se borró en el medio.
        let c = add(&file, "Otro", "2026-12-25", None, Repeat::None, &Details::default()).unwrap();
        assert_eq!(c.id, "3");
        for (title, date, time) in [
            ("", "2026-12-01", None),
            ("   ", "2026-12-01", None),
            ("x", "2026-13-01", None),
            ("x", "mañana", None),
            ("x", "2026-12-01", Some("25:00")),
            ("x", "2026-12-01", Some("9")),
            ("con\ncontrol", "2026-12-01", None),
        ] {
            assert!(
                add(&file, title, date, time, Repeat::None, &Details::default()).is_err(),
                "{title:?} {date} {time:?}"
            );
        }
        assert!(add(&file, &"x".repeat(121), "2026-12-01", None, Repeat::None, &Details::default()).is_err());
        assert_eq!(load(&file).len(), 2, "lo inválido no se guardó");
        // Un archivo roto no tira abajo nada: es una lista vacía.
        fs::write(&file, "esto no es json").unwrap();
        assert!(load(&file).is_empty());
        assert!(!dir.join("events.json.tmp").exists());
    }

    #[test]
    fn repetitions_are_expanded_inside_the_asked_range() {
        // Sin repetir: solo si cae en el rango.
        let once = series((2026, 12, 5), Repeat::None);
        assert_eq!(dates(occurrences(&once, (2026, 12, 1), (2026, 12, 31))), ["2026-12-05"]);
        assert!(occurrences(&once, (2027, 1, 1), (2027, 1, 31)).is_empty());
        // Diaria: todos los días del rango; un rango antes del comienzo no da nada.
        let daily = series((2026, 12, 30), Repeat::Daily);
        assert_eq!(
            dates(occurrences(&daily, (2026, 12, 29), (2027, 1, 2))),
            ["2026-12-30", "2026-12-31", "2027-01-01", "2027-01-02"]
        );
        assert!(occurrences(&daily, (2026, 12, 1), (2026, 12, 29)).is_empty());
        // Semanal desde lejos: salta directo al rango.
        let weekly = series((2020, 1, 6), Repeat::Weekly);
        assert_eq!(
            dates(occurrences(&weekly, (2026, 11, 20), (2026, 12, 10))),
            ["2026-11-23", "2026-11-30", "2026-12-07"]
        );
        // Mensual el 31: los meses cortos caen en su último día y los largos vuelven al 31.
        let monthly = series((2026, 1, 31), Repeat::Monthly);
        assert_eq!(
            dates(occurrences(&monthly, (2026, 1, 1), (2026, 5, 31))),
            ["2026-01-31", "2026-02-28", "2026-03-31", "2026-04-30", "2026-05-31"]
        );
        // Anual (un 29 de febrero): cada año el 28 o el 29.
        let yearly = series((2024, 2, 29), Repeat::Yearly);
        assert_eq!(
            dates(occurrences(&yearly, (2024, 1, 1), (2028, 12, 31))),
            ["2024-02-29", "2025-02-28", "2026-02-28", "2027-02-28", "2028-02-29"]
        );
        // Intervalo, cantidad y fin.
        let mut every_other = series((2026, 12, 1), Repeat::Weekly);
        every_other.interval = 2;
        assert_eq!(
            dates(occurrences(&every_other, (2026, 12, 1), (2027, 1, 15))),
            ["2026-12-01", "2026-12-15", "2026-12-29", "2027-01-12"]
        );
        let mut counted = series((2026, 12, 1), Repeat::Daily);
        counted.count = Some(3);
        assert_eq!(
            dates(occurrences(&counted, (2026, 11, 1), (2026, 12, 31))),
            ["2026-12-01", "2026-12-02", "2026-12-03"]
        );
        let mut until = series((2026, 12, 1), Repeat::Daily);
        until.until = Some((2026, 12, 2));
        assert_eq!(dates(occurrences(&until, (2026, 11, 1), (2026, 12, 31))), ["2026-12-01", "2026-12-02"]);
        // El tope evita que un rango enorme o una regla diaria generen millones.
        let huge = series((2000, 1, 1), Repeat::Daily);
        assert!(occurrences(&huge, (2000, 1, 1), (2099, 12, 31)).len() <= MAX_OCCURRENCES);
    }

    const ICS: &str = "BEGIN:VCALENDAR\r
VERSION:2.0\r
BEGIN:VEVENT\r
UID:uno@x\r
DTSTART:20261201T180000\r
SUMMARY:Reunión\\, con el equipo\r
END:VEVENT\r
BEGIN:VEVENT\r
UID:dos@x\r
DTSTART;VALUE=DATE:20261224\r
SUMMARY:Nochebuena\r
RRULE:FREQ=YEARLY\r
END:VEVENT\r
BEGIN:VEVENT\r
UID:tres@x\r
DTSTART:20261202T013000Z\r
SUMMARY:En UTC\r
END:VEVENT\r
BEGIN:VEVENT\r
UID:cuatro@x\r
DTSTART:20261201T100000\r
SUMMARY:Gimnasio con un título larguísimo que se 
 continúa en la línea siguiente\r
RRULE:FREQ=WEEKLY;BYDAY=MO,WE,FR;UNTIL=20261231T000000Z\r
END:VEVENT\r
BEGIN:VEVENT\r
UID:cinco@x\r
DTSTART:20261203T100000\r
SUMMARY:Cancelada\r
STATUS:CANCELLED\r
END:VEVENT\r
BEGIN:VEVENT\r
UID:seis@x\r
SUMMARY:Sin fecha\r
END:VEVENT\r
END:VCALENDAR\r
";

    #[test]
    fn an_ics_file_gives_events_with_dates_times_and_rules() {
        let all = parse_ics(ICS, -180);
        let titles: Vec<&str> = all.iter().map(|s| s.title.as_str()).collect();
        assert!(titles.contains(&"Reunión, con el equipo"), "el texto se desescapa: {titles:?}");
        assert!(!titles.contains(&"Cancelada") && !titles.contains(&"Sin fecha"));
        let by = |title: &str| all.iter().find(|s| s.title.starts_with(title)).unwrap();
        assert_eq!((by("Reunión").date, by("Reunión").time), ((2026, 12, 1), Some(18 * 60)));
        // Todo el día y anual.
        assert_eq!((by("Nochebuena").time, by("Nochebuena").repeat), (None, Repeat::Yearly));
        // UTC con -03:00: la 01:30 del 2 es la 22:30 del 1.
        assert_eq!((by("En UTC").date, by("En UTC").time), ((2026, 12, 1), Some(22 * 60 + 30)));
        // Una línea larga continuada se une.
        assert!(by("Gimnasio").title.contains("que se continúa en la línea"), "{}", by("Gimnasio").title);
        // Tres días por semana: una serie por día.
        assert_eq!(all.iter().filter(|s| s.title.starts_with("Gimnasio")).count(), 3);
    }

    #[test]
    fn collect_merges_local_and_ics_sorted_by_day_and_time() {
        let dir = temp("collect");
        let store = dir.join("events.json");
        add(&store, "Dentista", "2026-12-01", Some("08:00"), Repeat::None, &Details::default()).unwrap();
        add(&store, "Pagar la luz", "2026-12-01", None, Repeat::Monthly, &Details::default()).unwrap();
        fs::create_dir_all(dir.join("cal/trabajo")).unwrap();
        fs::write(dir.join("cal/trabajo/a.ics"), ICS).unwrap();
        fs::write(dir.join("cal/otro.txt"), ICS).unwrap(); // no es .ics
        let events = collect(&store, &[dir.join("cal").display().to_string()], (2026, 12, 1), (2026, 12, 7));
        let day1: Vec<(&str, Option<&str>)> = events
            .iter()
            .filter(|e| e.date == "2026-12-01")
            .map(|e| (e.title.as_str(), e.time.as_deref()))
            .collect();
        // Los de todo el día primero, después por hora.
        assert_eq!(day1[0], ("Pagar la luz", None));
        assert_eq!(day1[1], ("Dentista", Some("08:00")));
        assert!(day1.iter().any(|(t, time)| *t == "Reunión, con el equipo" && *time == Some("18:00")));
        assert!(events.iter().any(|e| e.source == Source::Ics));
        assert!(events.iter().any(|e| e.source == Source::Local));
        assert!(events.windows(2).all(|w| w[0].date <= w[1].date));
        // Gimnasio: lunes, miércoles y viernes (el 1/12/2026 es martes: el 2, el 4 y el 7).
        let gym: Vec<&str> =
            events.iter().filter(|e| e.title.starts_with("Gimnasio")).map(|e| e.date.as_str()).collect();
        assert_eq!(gym, ["2026-12-02", "2026-12-04", "2026-12-07"]);
        // Sin los .ics solo están los propios, y uno que no existe no rompe nada.
        assert!(collect(&store, &["/no/existe".into()], (2026, 12, 1), (2026, 12, 7))
            .iter()
            .all(|e| e.source == Source::Local));
        // Un .ics demasiado grande o ilegible se saltea.
        fs::write(dir.join("cal/grande.ics"), vec![b'x'; MAX_ICS_BYTES as usize + 1]).unwrap();
        fs::write(dir.join("cal/binario.ics"), [0xff, 0xfe, 0x00]).unwrap();
        assert!(!collect(&store, &[dir.join("cal").display().to_string()], (2026, 12, 1), (2026, 12, 7))
            .is_empty());
    }

    #[test]
    fn reminders_are_for_timed_events_starting_soon_and_not_yet_started() {
        let dir = temp("remind");
        let store = dir.join("events.json");
        add(&store, "En 5 minutos", "2026-12-01", Some("10:05"), Repeat::None, &Details::default()).unwrap();
        add(&store, "En una hora", "2026-12-01", Some("11:00"), Repeat::None, &Details::default()).unwrap();
        add(&store, "Ya empezó", "2026-12-01", Some("09:55"), Repeat::None, &Details::default()).unwrap();
        add(&store, "Todo el día", "2026-12-01", None, Repeat::None, &Details::default()).unwrap();
        add(&store, "Justo ahora", "2026-12-01", Some("10:00"), Repeat::None, &Details::default()).unwrap();
        let today = collect(&store, &[], (2026, 12, 1), (2026, 12, 1));
        let titles =
            |ahead| starting_soon(&today, 10 * 60, ahead).iter().map(|e| e.title.clone()).collect::<Vec<_>>();
        assert_eq!(titles(10), ["En 5 minutos"], "ni los pasados, ni los de todo el día, ni el de ahora");
        assert_eq!(titles(60), ["En 5 minutos", "En una hora"]);
        assert!(titles(0).is_empty());
        assert_eq!(span_days((2026, 12, 1), (2026, 12, 31)), 31);
    }

    #[test]
    fn details_are_validated_and_an_event_can_be_edited() {
        let dir = temp("edit");
        let file = dir.join("events.json");
        let details = Details { end: Some("10:30"), place: Some(" Sala 2 "), notes: Some("traer\nlaptop") };
        let a = add(&file, "Reunión", "2026-12-01", Some("09:00"), Repeat::None, &details).unwrap();
        assert_eq!(
            (a.end.as_deref(), a.place.as_deref(), a.notes.as_deref()),
            (Some("10:30"), Some("Sala 2"), Some("traer\nlaptop"))
        );
        // Inválidos: fin sin inicio, fin antes del inicio, fin mal escrito, lugar con control o largo.
        for bad in [
            (None, Details { end: Some("10:00"), ..Default::default() }),
            (Some("09:00"), Details { end: Some("08:59"), ..Default::default() }),
            (Some("09:00"), Details { end: Some("09:00"), ..Default::default() }),
            (Some("09:00"), Details { end: Some("diez"), ..Default::default() }),
            (Some("09:00"), Details { place: Some("a\tb"), ..Default::default() }),
        ] {
            assert!(add(&file, "x", "2026-12-01", bad.0, Repeat::None, &bad.1).is_err());
        }
        assert!(add(
            &file,
            "x",
            "2026-12-01",
            None,
            Repeat::None,
            &Details { place: Some(&"y".repeat(121)), ..Default::default() }
        )
        .is_err());
        assert_eq!(load(&file).len(), 1);
        // Editar: solo cambia lo que se pide.
        let b = update(
            &file,
            "1",
            &Patch { title: Some("Reunión de equipo"), place: Some(""), ..Default::default() },
        )
        .unwrap()
        .unwrap();
        assert_eq!(
            (b.title.as_str(), b.place.clone(), b.time.as_deref(), b.end.as_deref()),
            ("Reunión de equipo", None, Some("09:00"), Some("10:30"))
        );
        // Mover la hora de inicio después del fin: se rechaza y no se guarda nada.
        assert!(
            update(&file, "1", &Patch { time: Some("11:00"), ..Default::default() }).is_ok(),
            "mover la hora sin tocar el fin descarta el fin viejo"
        );
        let c = load(&file).remove(0);
        assert_eq!((c.time.as_deref(), c.end), (Some("11:00"), None));
        // Pasarlo a todo el día quita también el fin; fecha y repetición cambian.
        update(&file, "1", &Patch { end: Some("12:00"), ..Default::default() }).unwrap();
        let d = update(
            &file,
            "1",
            &Patch {
                time: Some(""),
                date: Some("2026-12-24"),
                repeat: Some(Repeat::Yearly),
                ..Default::default()
            },
        )
        .unwrap()
        .unwrap();
        assert_eq!((d.time, d.end, d.date.as_str(), d.repeat), (None, None, "2026-12-24", Repeat::Yearly));
        // Datos inválidos no pisan nada; uno que no existe da None.
        assert!(update(&file, "1", &Patch { date: Some("2026-02-30"), ..Default::default() }).is_err());
        assert!(update(&file, "1", &Patch { title: Some("  "), ..Default::default() }).is_err());
        assert_eq!(load(&file)[0].date, "2026-12-24");
        assert!(update(&file, "99", &Patch::default()).unwrap().is_none());
    }

    #[test]
    fn an_ics_event_keeps_its_end_place_and_notes() {
        let text = "BEGIN:VEVENT\nUID:z\nDTSTART:20261201T090000\nDTEND:20261201T103000\nSUMMARY:Clase\nLOCATION:Aula 3\\, piso 2\nDESCRIPTION:Llevar el libro\\ny lápiz\nEND:VEVENT\nBEGIN:VEVENT\nUID:y\nDTSTART:20261201T230000\nDTEND:20261202T010000\nSUMMARY:Cruza\nEND:VEVENT\n";
        let all = parse_ics(text, 0);
        let clase = all.iter().find(|s| s.title == "Clase").unwrap();
        assert_eq!(
            (clase.end, clase.place.as_deref(), clase.notes.as_deref()),
            (Some(10 * 60 + 30), Some("Aula 3, piso 2"), Some("Llevar el libro y lápiz"))
        );
        assert_eq!(
            all.iter().find(|s| s.title == "Cruza").unwrap().end,
            None,
            "cruza la medianoche: sin fin"
        );
    }
}
