//! El clima, de Open-Meteo (<https://open-meteo.com>): sin clave y sin cuenta.
//!
//! Lo único que sale de la máquina es lo que la persona configuró: el texto que busca
//! (`foo weather search`, contra `geocoding-api.open-meteo.com`, con el idioma de la interfaz para
//! que los nombres vengan traducidos) y la latitud y longitud de su ciudad (contra
//! `api.open-meteo.com`). Nada de ubicar por IP. Decisión: docs/adr/0013-settings-core-data.md.
//!
//! No hay un cliente HTTP en el workspace: se usa `curl` (está en cualquier Arch) con el mismo
//! ayudante que las demás herramientas externas, con límite de tiempo y sin leer el `~/.curlrc`.
//!
//! Lo usan `foo weather` y `food`, que lo pide cada `weather.refresh_minutes` y lo pone en el estado
//! del sistema que recibe la UI. Los dos comparten el caché `~/.cache/foo/weather.json`.

use std::fs;
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use foo_i18n::t;
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::{exec, Error, Result};

const GEOCODING_URL: &str = "https://geocoding-api.open-meteo.com/v1/search";
const FORECAST_URL: &str = "https://api.open-meteo.com/v1/forecast";
/// Cuánto se espera a Open-Meteo (curl corta a los 12 s; esto es el margen para matarlo).
const TIMEOUT: Duration = Duration::from_secs(15);
/// Días del pronóstico.
pub const DAYS: usize = 7;

/// El clima de una ciudad: lo de ahora, la máxima y la mínima de hoy y los próximos días.
///
/// `available: false` (y el resto vacío) si está apagado, si no hay ciudad o si nunca se pudo pedir.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Weather {
    pub available: bool,
    /// La ciudad configurada (`weather.city`), tal como se guardó.
    pub city: String,
    /// `celsius` o `fahrenheit`: en qué vienen las temperaturas.
    pub units: String,
    pub temperature: Option<f64>,
    /// La sensación térmica.
    pub apparent: Option<f64>,
    /// El código WMO de Open-Meteo (0 despejado … 99 tormenta con granizo).
    pub code: Option<u32>,
    /// `clear`, `partly`, `cloudy`, `fog`, `drizzle`, `rain`, `snow` o `storm`.
    pub icon: Option<String>,
    /// El estado en palabras, en el idioma de la interfaz.
    pub description: Option<String>,
    /// Es de día en la ciudad (para elegir sol o luna).
    pub is_day: Option<bool>,
    /// Máxima y mínima de hoy.
    pub high: Option<f64>,
    pub low: Option<f64>,
    /// Hoy y los días que siguen (hasta [`DAYS`]).
    pub daily: Vec<Day>,
    /// Cuándo se pidió a Open-Meteo, en segundos desde 1970.
    pub updated: Option<u64>,
}

// Las temperaturas nunca son NaN (vienen de JSON): la igualdad es reflexiva. `System` necesita `Eq`.
impl Eq for Weather {}

/// Un día del pronóstico.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Day {
    /// `AAAA-MM-DD`, en la hora de la ciudad.
    pub date: String,
    pub code: Option<u32>,
    pub icon: Option<String>,
    pub high: Option<f64>,
    pub low: Option<f64>,
}

impl Eq for Day {}

/// Un lugar que encontró la búsqueda.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Place {
    pub name: String,
    /// La provincia, el estado o la región (no siempre está).
    pub admin1: Option<String>,
    pub country: Option<String>,
    pub latitude: f64,
    pub longitude: f64,
}

/// Lo que hace falta de la configuración (`weather.*`), sin depender de `foo-config`.
#[derive(Debug, Clone, PartialEq)]
pub struct Settings {
    pub enabled: bool,
    pub city: String,
    pub latitude: Option<f64>,
    pub longitude: Option<f64>,
    pub fahrenheit: bool,
    pub refresh_minutes: u32,
}

impl Settings {
    /// Las coordenadas, si está encendido y hay ciudad.
    pub fn location(&self) -> Option<(f64, f64)> {
        match (self.enabled, self.latitude, self.longitude) {
            (true, Some(lat), Some(lon)) => Some((lat, lon)),
            _ => None,
        }
    }

    fn units(&self) -> &'static str {
        units_name(self.fahrenheit)
    }

    /// El clima «no disponible» de esta configuración (con la ciudad, para que la UI la muestre).
    pub fn unavailable(&self) -> Weather {
        Weather { city: self.city.clone(), units: self.units().to_string(), ..Weather::default() }
    }
}

fn units_name(fahrenheit: bool) -> &'static str {
    if fahrenheit {
        "fahrenheit"
    } else {
        "celsius"
    }
}

/// El ícono de un código WMO (tabla de <https://open-meteo.com/en/docs>).
pub fn icon(code: u32) -> &'static str {
    match code {
        0 => "clear",
        1 | 2 => "partly",
        45 | 48 => "fog",
        51..=57 => "drizzle",
        61..=67 | 80..=82 => "rain",
        71..=77 | 85 | 86 => "snow",
        95..=99 => "storm",
        _ => "cloudy",
    }
}

/// El estado en palabras, en el idioma actual.
pub fn description(code: u32) -> String {
    match code {
        0 => t!("system-weather-clear"),
        1 => t!("system-weather-mainly-clear"),
        2 => t!("system-weather-partly-cloudy"),
        3 => t!("system-weather-overcast"),
        45 | 48 => t!("system-weather-fog"),
        51..=55 => t!("system-weather-drizzle"),
        56 | 57 => t!("system-weather-freezing-drizzle"),
        61 => t!("system-weather-rain-light"),
        63 => t!("system-weather-rain"),
        65 => t!("system-weather-rain-heavy"),
        66 | 67 => t!("system-weather-freezing-rain"),
        71..=77 => t!("system-weather-snow"),
        80..=82 => t!("system-weather-showers"),
        85 | 86 => t!("system-weather-snow-showers"),
        95 => t!("system-weather-storm"),
        96..=99 => t!("system-weather-storm-hail"),
        _ => t!("system-weather-unknown"),
    }
}

impl Weather {
    /// Vuelve a escribir `description` en el idioma actual (el caché pudo quedar en otro).
    pub fn localize(&mut self) {
        self.description = self.code.map(description);
    }
}

/// Los argumentos de `curl` para pedir `url` con `params`. `-q` primero: no lee el `~/.curlrc`.
/// `--data-urlencode nombre=valor` codifica el valor tal cual (nunca lo toma como archivo).
fn curl_args(url: &str, params: &[(&str, String)]) -> Vec<String> {
    let mut args: Vec<String> = ["-q", "-fsS", "--max-time", "12", "--proto", "=https", "--get"]
        .iter()
        .map(|s| s.to_string())
        .collect();
    for (name, value) in params {
        args.push("--data-urlencode".into());
        args.push(format!("{name}={value}"));
    }
    args.push(url.to_string());
    args
}

/// Los argumentos para buscar `text`, con los nombres en `language` (`es`, `en`...).
pub fn search_args(text: &str, language: &str) -> Vec<String> {
    let params = [
        ("name", text.trim().to_string()),
        ("count", "8".to_string()),
        ("language", language.to_string()),
        ("format", "json".to_string()),
    ];
    curl_args(GEOCODING_URL, &params)
}

/// Los argumentos para pedir el pronóstico de unas coordenadas.
pub fn forecast_args(latitude: f64, longitude: f64, fahrenheit: bool) -> Vec<String> {
    let mut params = vec![
        ("latitude", format!("{latitude:.4}")),
        ("longitude", format!("{longitude:.4}")),
        ("current", "temperature_2m,apparent_temperature,weather_code,is_day".to_string()),
        ("daily", "weather_code,temperature_2m_max,temperature_2m_min".to_string()),
        ("timezone", "auto".to_string()),
        ("forecast_days", DAYS.to_string()),
    ];
    if fahrenheit {
        params.push(("temperature_unit", "fahrenheit".to_string()));
    }
    curl_args(FORECAST_URL, &params)
}

fn curl(args: &[String]) -> Result<String> {
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    exec::run_checked("curl", &args, TIMEOUT).map_err(|e| e.into_error("curl", "Open-Meteo"))
}

fn bad_reply(reason: impl ToString) -> Error {
    Error::Failed(t!("system-weather-bad-reply", reason = reason.to_string()))
}

/// Los lugares de una respuesta de la búsqueda. Sin resultados, Open-Meteo no manda `results`.
pub fn parse_places(text: &str) -> Result<Vec<Place>> {
    let value: Value = serde_json::from_str(text).map_err(bad_reply)?;
    if let Some(reason) = value.get("reason").and_then(Value::as_str) {
        return Err(bad_reply(reason));
    }
    let Some(results) = value.get("results") else { return Ok(Vec::new()) };
    let text_of = |v: &Value, key: &str| v.get(key).and_then(Value::as_str).map(str::to_string);
    let places = results
        .as_array()
        .ok_or_else(|| bad_reply("results"))?
        .iter()
        .filter_map(|r| {
            Some(Place {
                name: text_of(r, "name")?,
                admin1: text_of(r, "admin1"),
                country: text_of(r, "country"),
                latitude: r.get("latitude")?.as_f64()?,
                longitude: r.get("longitude")?.as_f64()?,
            })
        })
        .collect();
    Ok(places)
}

/// El clima de una respuesta del pronóstico. `now` es cuándo se pidió.
pub fn parse_forecast(text: &str, settings: &Settings, now: u64) -> Result<Weather> {
    let value: Value = serde_json::from_str(text).map_err(bad_reply)?;
    if let Some(reason) = value.get("reason").and_then(Value::as_str) {
        return Err(bad_reply(reason));
    }
    let current = value.get("current").ok_or_else(|| bad_reply("current"))?;
    let number = |v: &Value, key: &str| v.get(key).and_then(Value::as_f64);
    let code_of = |v: Option<&Value>| v.and_then(Value::as_u64).and_then(|c| u32::try_from(c).ok());
    let code = code_of(current.get("weather_code"));
    let temperature = number(current, "temperature_2m");
    if temperature.is_none() {
        return Err(bad_reply("temperature_2m"));
    }

    let daily = value.get("daily");
    let column = |key: &str| -> Vec<Value> {
        daily.and_then(|d| d.get(key)).and_then(Value::as_array).cloned().unwrap_or_default()
    };
    let (dates, codes, highs, lows) =
        (column("time"), column("weather_code"), column("temperature_2m_max"), column("temperature_2m_min"));
    let days: Vec<Day> = dates
        .iter()
        .take(DAYS)
        .enumerate()
        .filter_map(|(i, date)| {
            let code = code_of(codes.get(i));
            Some(Day {
                date: date.as_str()?.to_string(),
                code,
                icon: code.map(|c| icon(c).to_string()),
                high: highs.get(i).and_then(Value::as_f64),
                low: lows.get(i).and_then(Value::as_f64),
            })
        })
        .collect();

    Ok(Weather {
        available: true,
        city: settings.city.clone(),
        units: settings.units().to_string(),
        temperature,
        apparent: number(current, "apparent_temperature"),
        code,
        icon: code.map(|c| icon(c).to_string()),
        description: code.map(description),
        is_day: current.get("is_day").and_then(Value::as_u64).map(|d| d == 1),
        high: days.first().and_then(|d| d.high),
        low: days.first().and_then(|d| d.low),
        daily: days,
        updated: Some(now),
    })
}

/// El idioma para los nombres de la búsqueda: el de la interfaz, sin la región (`es`, `en`).
fn search_language() -> String {
    let current = foo_i18n::current();
    current.locale().split('-').next().unwrap_or("en").to_string()
}

/// Busca lugares por nombre en Open-Meteo.
pub fn search(text: &str) -> Result<Vec<Place>> {
    let text = text.trim();
    if text.is_empty() || text.chars().count() > 100 || text.chars().any(char::is_control) {
        return Err(Error::Invalid(t!("system-weather-search-invalid", max = 100)));
    }
    parse_places(&curl(&search_args(text, &search_language()))?)
}

/// El primer lugar que encuentra la búsqueda (el más poblado, según Open-Meteo).
pub fn first_place(text: &str) -> Result<Place> {
    search(text)?
        .into_iter()
        .next()
        .ok_or_else(|| Error::Invalid(t!("system-weather-city-not-found", text = text.trim())))
}

/// Segundos desde 1970.
pub fn now() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0)
}

/// Pide el clima a Open-Meteo, ahora. Falla si no hay ciudad o si Open-Meteo no contesta.
pub fn fetch(settings: &Settings) -> Result<Weather> {
    let (lat, lon) = settings.location().ok_or_else(|| Error::Unavailable(t!("system-weather-no-city")))?;
    parse_forecast(&curl(&forecast_args(lat, lon, settings.fahrenheit))?, settings, now())
}

// ---------------------------------------------------------------- caché

/// `$XDG_CACHE_HOME/foo/weather.json` (o `~/.cache/foo/weather.json`).
pub fn cache_path() -> PathBuf {
    std::env::var_os("XDG_CACHE_HOME")
        .map(PathBuf::from)
        .filter(|p| p.is_absolute())
        .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".cache")))
        .unwrap_or_else(|| PathBuf::from(".cache"))
        .join("foo")
        .join("weather.json")
}

/// Lo que se guarda: el clima y para qué coordenadas y unidades se pidió.
#[derive(Serialize, Deserialize)]
struct Cached {
    latitude: f64,
    longitude: f64,
    units: String,
    weather: Weather,
}

/// El clima guardado, si es de estas coordenadas y unidades (aunque sea viejo).
pub fn load_cache(path: &Path, settings: &Settings) -> Option<Weather> {
    let (lat, lon) = settings.location()?;
    let cached: Cached = serde_json::from_str(&fs::read_to_string(path).ok()?).ok()?;
    let same = (cached.latitude - lat).abs() < 1e-4
        && (cached.longitude - lon).abs() < 1e-4
        && cached.units == settings.units();
    if !same || !cached.weather.available {
        return None;
    }
    let mut weather = cached.weather;
    weather.city = settings.city.clone();
    weather.localize();
    Some(weather)
}

/// Guarda el clima (archivo temporal y `rename`: quien lee nunca ve uno a medias).
pub fn save_cache(path: &Path, settings: &Settings, weather: &Weather) -> std::io::Result<()> {
    let Some((latitude, longitude)) = settings.location() else { return Ok(()) };
    if let Some(dir) = path.parent() {
        fs::create_dir_all(dir)?;
    }
    let cached =
        Cached { latitude, longitude, units: settings.units().to_string(), weather: weather.clone() };
    let text = serde_json::to_string(&cached).map_err(std::io::Error::other)?;
    let tmp = path.with_extension(format!("json.{}.tmp", std::process::id()));
    fs::write(&tmp, text)?;
    fs::rename(&tmp, path)
}

/// ¿Es más nuevo que `refresh_minutes`?
pub fn is_fresh(weather: &Weather, refresh_minutes: u32, now: u64) -> bool {
    weather.updated.is_some_and(|at| now.saturating_sub(at) < u64::from(refresh_minutes) * 60)
}

/// El clima para mostrar: nada si está apagado o no hay ciudad; lo guardado si todavía sirve; si no,
/// lo pide y lo guarda. Si Open-Meteo falla y hay algo guardado (aunque sea viejo), devuelve eso.
pub fn current(settings: &Settings, cache: &Path) -> Result<Weather> {
    if settings.location().is_none() {
        return Ok(settings.unavailable());
    }
    let cached = load_cache(cache, settings);
    if let Some(weather) = cached.as_ref().filter(|w| is_fresh(w, settings.refresh_minutes, now())) {
        return Ok(weather.clone());
    }
    match fetch(settings) {
        Ok(weather) => {
            let _ = save_cache(cache, settings, &weather);
            Ok(weather)
        }
        Err(e) => cached.ok_or(e),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const FORECAST: &str = include_str!("fixtures/open-meteo-forecast.json");
    const GEOCODING: &str = include_str!("fixtures/open-meteo-geocoding.json");

    fn madrid(fahrenheit: bool) -> Settings {
        Settings {
            enabled: true,
            city: "Madrid".into(),
            latitude: Some(40.4165),
            longitude: Some(-3.70256),
            fahrenheit,
            refresh_minutes: 30,
        }
    }

    fn temp(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("foo-weather-test-{}-{name}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        dir.join("weather.json")
    }

    #[test]
    fn the_forecast_is_read_from_open_meteo_json() {
        foo_i18n::set_language("es");
        let w = parse_forecast(FORECAST, &madrid(false), 1_000).unwrap();
        assert!(w.available);
        assert_eq!(w.city, "Madrid");
        assert_eq!(w.units, "celsius");
        assert_eq!(w.temperature, Some(6.6));
        assert_eq!(w.apparent, Some(5.1));
        assert_eq!(w.code, Some(0));
        assert_eq!(w.icon.as_deref(), Some("clear"));
        assert_eq!(w.description.as_deref(), Some("Despejado"));
        assert_eq!(w.is_day, Some(false));
        assert_eq!((w.high, w.low), (Some(12.0), Some(5.3)));
        assert_eq!(w.updated, Some(1_000));
        assert_eq!(w.daily.len(), 7);
        assert_eq!(w.daily[0].date, "2026-11-30");
        assert_eq!(w.daily[1].code, Some(45));
        assert_eq!(w.daily[1].icon.as_deref(), Some("fog"));
        assert_eq!((w.daily[6].high, w.daily[6].low), (Some(11.5), Some(4.4)));
        assert_eq!(w.daily[6].icon.as_deref(), Some("partly"));
    }

    #[test]
    fn a_broken_or_refused_forecast_is_an_error() {
        let s = madrid(false);
        assert!(parse_forecast("no es json", &s, 0).is_err());
        assert!(parse_forecast("{}", &s, 0).is_err());
        let refused = r#"{"error":true,"reason":"Latitude must be in range of -90 to 90°."}"#;
        let Err(Error::Failed(msg)) = parse_forecast(refused, &s, 0) else { panic!("debería fallar") };
        assert!(msg.contains("Latitude must be"), "{msg}");
        // Sin pronóstico diario igual sirve lo de ahora.
        let w = parse_forecast(r#"{"current":{"temperature_2m":20.5,"weather_code":95}}"#, &s, 0).unwrap();
        assert_eq!(w.icon.as_deref(), Some("storm"));
        assert!(w.daily.is_empty() && w.high.is_none());
    }

    #[test]
    fn the_search_reads_places_and_admin1_is_optional() {
        let places = parse_places(GEOCODING).unwrap();
        assert_eq!(places.len(), 3);
        assert_eq!(places[0].name, "Madrid");
        assert_eq!(places[0].country.as_deref(), Some("España"));
        assert_eq!(places[0].admin1.as_deref(), Some("Comunidad Autónoma de Madrid"));
        assert_eq!((places[0].latitude, places[0].longitude), (40.4165, -3.70256));
        assert_eq!(places[1].country.as_deref(), Some("Colombia"));
        assert_eq!(places[2].admin1, None);
        // Sin coincidencias, Open-Meteo no manda `results`.
        assert!(parse_places(r#"{"generationtime_ms":0.2}"#).unwrap().is_empty());
        assert!(parse_places("basura").is_err());
    }

    #[test]
    fn every_wmo_code_has_an_icon_and_a_description() {
        foo_i18n::set_language("es");
        let icons = ["clear", "partly", "cloudy", "fog", "drizzle", "rain", "snow", "storm"];
        for code in [
            0, 1, 2, 3, 45, 48, 51, 53, 55, 56, 57, 61, 63, 65, 66, 67, 71, 73, 75, 77, 80, 81, 82, 85, 86,
            95, 96, 99,
        ] {
            assert!(icons.contains(&icon(code)), "{code}");
            assert!(!description(code).starts_with("system-"), "{code}");
        }
        assert_eq!(icon(3), "cloudy");
        assert_eq!(icon(63), "rain");
        assert_eq!(icon(81), "rain");
        assert_eq!(icon(73), "snow");
        assert_eq!(icon(53), "drizzle");
        assert_eq!(description(96), "Tormenta con granizo");
        let en = foo_i18n::Localizer::new("en");
        assert_eq!(en.format("system-weather-clear", &[]), "Clear sky");
    }

    #[test]
    fn the_curl_arguments_send_only_the_text_or_the_coordinates() {
        let args = search_args("  São Paulo & co ", "es");
        assert_eq!(args[0], "-q", "sin ~/.curlrc");
        assert!(args.contains(&"=https".to_string()));
        assert!(args.contains(&"name=São Paulo & co".to_string()), "{args:?}");
        assert!(args.contains(&"language=es".to_string()));
        assert_eq!(args.last().unwrap(), GEOCODING_URL);

        let args = forecast_args(40.4165, -3.70256, false);
        assert!(args.contains(&"latitude=40.4165".to_string()));
        assert!(args.contains(&"longitude=-3.7026".to_string()), "{args:?}");
        assert!(args.contains(&"forecast_days=7".to_string()));
        assert!(!args.iter().any(|a| a.contains("fahrenheit")));
        assert!(forecast_args(1.0, 2.0, true).contains(&"temperature_unit=fahrenheit".to_string()));
        assert_eq!(forecast_args(1.0, 2.0, true).last().unwrap(), FORECAST_URL);
    }

    #[test]
    fn the_search_rejects_empty_or_huge_text_without_asking() {
        assert!(matches!(search("   "), Err(Error::Invalid(_))));
        assert!(matches!(search(&"a".repeat(101)), Err(Error::Invalid(_))));
        assert!(matches!(search("a\nb"), Err(Error::Invalid(_))));
    }

    #[test]
    fn without_a_city_or_turned_off_nothing_is_asked() {
        let mut s = madrid(false);
        s.enabled = false;
        let w = current(&s, &temp("off")).unwrap();
        assert!(!w.available);
        assert_eq!(w.city, "Madrid");
        let s = Settings { latitude: None, ..madrid(false) };
        assert!(!current(&s, &temp("no-city")).unwrap().available);
        assert!(matches!(fetch(&s), Err(Error::Unavailable(_))));
    }

    #[test]
    fn the_cache_is_only_used_for_the_same_place_and_units() {
        foo_i18n::set_language("es");
        let path = temp("cache");
        let s = madrid(false);
        let w = parse_forecast(FORECAST, &s, now()).unwrap();
        save_cache(&path, &s, &w).unwrap();
        let loaded = load_cache(&path, &s).unwrap();
        assert_eq!(loaded, w);
        // Fresco: `current` lo devuelve sin pedir nada.
        assert_eq!(current(&s, &path).unwrap(), w);
        assert!(load_cache(&path, &madrid(true)).is_none(), "otras unidades");
        let elsewhere = Settings { latitude: Some(4.73), longitude: Some(-74.26), ..madrid(false) };
        assert!(load_cache(&path, &elsewhere).is_none(), "otra ciudad");
        // El nombre que se muestra es el de la configuración, aunque cambie.
        let renamed = Settings { city: "Madrid, España".into(), ..madrid(false) };
        assert_eq!(load_cache(&path, &renamed).unwrap().city, "Madrid, España");
        let _ = fs::remove_dir_all(path.parent().unwrap());
    }

    #[test]
    fn freshness_follows_refresh_minutes() {
        let w = Weather { updated: Some(1_000), ..Weather::default() };
        assert!(is_fresh(&w, 30, 1_000 + 29 * 60));
        assert!(!is_fresh(&w, 30, 1_000 + 30 * 60));
        assert!(!is_fresh(&Weather::default(), 30, 1_000));
    }

    #[test]
    fn the_description_follows_the_language_after_loading() {
        let mut w = Weather { code: Some(3), description: Some("Overcast".into()), ..Weather::default() };
        foo_i18n::set_language("es");
        w.localize();
        assert_eq!(w.description.as_deref(), Some("Nublado"));
    }
}
