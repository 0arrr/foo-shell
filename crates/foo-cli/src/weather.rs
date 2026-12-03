//! `foo weather`: el clima de Open-Meteo para la ciudad configurada (docs/weather.md,
//! docs/adr/0013-settings-core-data.md).
//!
//! `foo weather` usa el caché que comparte con `food` (`~/.cache/foo/weather.json`) si todavía sirve, y
//! si no lo pide. `search` y `set-city` buscan el texto en Open-Meteo: es lo único que se manda, además
//! de las coordenadas de la ciudad elegida.

use foo_config::weather::Units;
use foo_i18n::t;
use foo_system::weather::{self, Place, Settings};
use serde_json::json;

use crate::{nudge_food, print_json, CliError};

/// Comandos `foo weather ...`. `None` si `words` no es uno de ellos.
pub fn command(words: &[&str], json: bool) -> Option<Result<(), CliError>> {
    let ["weather", rest @ ..] = words else { return None };
    Some(run(rest, json))
}

fn run(args: &[&str], json: bool) -> Result<(), CliError> {
    match args {
        [] => show(json),
        ["search", text @ ..] if !text.is_empty() => search(&text.join(" "), json),
        ["set-city", text @ ..] if !text.is_empty() => set_city(&text.join(" "), json),
        _ => Err(CliError::Usage(t!("cli-weather-usage"))),
    }
}

/// La configuración del clima, como la entiende `foo-system`.
pub fn settings(config: &foo_config::Config) -> Settings {
    let w = &config.weather;
    Settings {
        enabled: w.enabled,
        city: w.city.clone(),
        latitude: w.latitude,
        longitude: w.longitude,
        fahrenheit: w.units == Units::Fahrenheit,
        refresh_minutes: w.refresh_minutes,
    }
}

fn show(json: bool) -> Result<(), CliError> {
    let settings = settings(&foo_config::load()?);
    let now = weather::current(&settings, &weather::cache_path())?;
    if json {
        return print_json(&now);
    }
    if !now.available {
        println!("{}", t!("cli-weather-off"));
        return Ok(());
    }
    let unit = if settings.fahrenheit { "°F" } else { "°C" };
    let degrees = |v: Option<f64>| v.map(|v| format!("{v:.0}{unit}")).unwrap_or_else(|| "-".into());
    println!(
        "{}",
        t!(
            "cli-weather-now",
            city = now.city.as_str(),
            temperature = degrees(now.temperature),
            description = now.description.clone().unwrap_or_default(),
            high = degrees(now.high),
            low = degrees(now.low)
        )
    );
    Ok(())
}

/// `Madrid, Comunidad de Madrid, España`.
fn place_text(place: &Place) -> String {
    [Some(place.name.as_str()), place.admin1.as_deref(), place.country.as_deref()]
        .into_iter()
        .flatten()
        .filter(|s| !s.is_empty())
        .collect::<Vec<_>>()
        .join(", ")
}

fn search(text: &str, json: bool) -> Result<(), CliError> {
    let places = weather::search(text)?;
    if json {
        return print_json(&places);
    }
    if places.is_empty() {
        println!("{}", t!("cli-weather-no-results"));
    }
    for place in &places {
        println!("{}  ({:.4}, {:.4})", place_text(place), place.latitude, place.longitude);
    }
    Ok(())
}

fn set_city(text: &str, json: bool) -> Result<(), CliError> {
    let place = weather::first_place(text)?;
    foo_config::modify_in(&foo_config::path(), |c| {
        c.weather.enabled = true;
        c.weather.city = place.name.clone();
        c.weather.latitude = Some(place.latitude);
        c.weather.longitude = Some(place.longitude);
    })?;
    // `food` vigila la configuración y lo pide solo; esto es para que no espere a su próxima vuelta.
    nudge_food(r#"{"request":"weather_refresh"}"#);
    if json {
        return print_json(&json!({ "ok": true, "place": place }));
    }
    println!("{}", t!("cli-weather-city-set", place = place_text(&place)));
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_command_parses_its_words_and_rejects_the_rest() {
        assert!(command(&["power"], false).is_none());
        assert!(matches!(command(&["weather", "explotar"], false), Some(Err(CliError::Usage(_)))));
        assert!(matches!(command(&["weather", "search"], false), Some(Err(CliError::Usage(_)))));
        assert!(matches!(command(&["weather", "set-city"], false), Some(Err(CliError::Usage(_)))));
    }

    #[test]
    fn the_config_becomes_the_settings_of_foo_system() {
        let mut config = foo_config::Config::default();
        assert_eq!(settings(&config).location(), None);
        config.weather.enabled = true;
        config.weather.latitude = Some(1.5);
        config.weather.longitude = Some(-2.5);
        config.weather.units = Units::Fahrenheit;
        let s = settings(&config);
        assert_eq!(s.location(), Some((1.5, -2.5)));
        assert!(s.fahrenheit);
        assert_eq!(s.refresh_minutes, 30);
    }

    #[test]
    fn a_place_is_written_with_its_region_and_country() {
        let mut place = Place {
            name: "Madrid".into(),
            admin1: Some("Cundinamarca".into()),
            country: Some("Colombia".into()),
            latitude: 4.7,
            longitude: -74.2,
        };
        assert_eq!(place_text(&place), "Madrid, Cundinamarca, Colombia");
        place.admin1 = None;
        assert_eq!(place_text(&place), "Madrid, Colombia");
    }
}
