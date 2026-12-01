//! La luz nocturna (`night.*`): la pantalla más cálida de noche. La configuración solo dice qué se
//! quiere; `food` mantiene corriendo la herramienta que la aplica (wlsunset, gammastep o
//! hyprsunset). Decisiones: docs/adr/0012-display-settings-and-night-light.md.

use foo_i18n::t;
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::{check_range, Config, Error, Result};

/// Temperatura más cálida que se permite (la del extremo del control deslizante).
pub const MIN_TEMPERATURE: u32 = 2500;
/// La de la luz de día: con esta no cambia nada.
pub const MAX_TEMPERATURE: u32 = 6500;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Night {
    /// Encendida.
    pub enabled: bool,
    /// Temperatura de color de noche, en kelvin (2500 a 6500).
    pub temperature: u32,
    /// Automática: se enciende al atardecer y se apaga al amanecer (con `enabled`).
    pub auto: bool,
    /// Dónde está la persona, para calcular el atardecer. Si falta, se usa la del clima
    /// (`weather.latitude` y `weather.longitude`, si esa sección existe).
    pub latitude: Option<f64>,
    pub longitude: Option<f64>,
}

// Las coordenadas se validan finitas (JSON no tiene NaN): la igualdad es reflexiva y `Config` puede
// seguir siendo `Eq`.
impl Eq for Night {}

impl Default for Night {
    fn default() -> Night {
        Night { enabled: false, temperature: 4500, auto: false, latitude: None, longitude: None }
    }
}

impl Night {
    pub(crate) fn validate(&self) -> Result<()> {
        check_range("night.temperature", self.temperature, MIN_TEMPERATURE, MAX_TEMPERATURE)?;
        for (key, value, limit) in
            [("night.latitude", self.latitude, 90.0), ("night.longitude", self.longitude, 180.0)]
        {
            if let Some(v) = value {
                if !v.is_finite() || v.abs() > limit {
                    let (value, min, max) = (v.to_string(), -limit, limit);
                    return Err(Error::Invalid(t!(
                        "config-night-coordinate-invalid",
                        key = key,
                        min = min,
                        max = max,
                        value = value
                    )));
                }
            }
        }
        Ok(())
    }
}

/// De dónde salió la ubicación.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LocationSource {
    Night,
    Weather,
}

impl LocationSource {
    pub fn name(self) -> &'static str {
        match self {
            LocationSource::Night => "night",
            LocationSource::Weather => "weather",
        }
    }
}

/// La ubicación para el atardecer: `night.latitude`/`longitude` si están las dos; si no, las del
/// clima. La sección `weather` se lee por nombre de clave (no por tipo), así esto no depende de cómo
/// esté definida, ni de que exista.
pub fn location(config: &Config) -> Option<(f64, f64, LocationSource)> {
    let tree = serde_json::to_value(config).unwrap_or_default();
    location_in(&config.night, &tree)
}

/// Como [`location`], con la configuración ya pasada a JSON (`tree`).
fn location_in(night: &Night, tree: &Value) -> Option<(f64, f64, LocationSource)> {
    if let (Some(lat), Some(lon)) = (night.latitude, night.longitude) {
        return Some((lat, lon, LocationSource::Night));
    }
    let weather = tree.get("weather")?;
    let number = |key: &str| weather.get(key).and_then(Value::as_f64).filter(|v| v.is_finite());
    let (lat, lon) = (number("latitude")?, number("longitude")?);
    ((-90.0..=90.0).contains(&lat) && (-180.0..=180.0).contains(&lon)).then_some((
        lat,
        lon,
        LocationSource::Weather,
    ))
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn defaults_and_ranges() {
        foo_i18n::set_language("es");
        let night = Night::default();
        assert_eq!((night.enabled, night.temperature, night.auto), (false, 4500, false));
        assert!(night.validate().is_ok());
        for bad in [
            Night { temperature: 2499, ..Night::default() },
            Night { temperature: 6501, ..Night::default() },
            Night { latitude: Some(91.0), ..Night::default() },
            Night { longitude: Some(-180.5), ..Night::default() },
            Night { longitude: Some(f64::INFINITY), ..Night::default() },
        ] {
            assert!(bad.validate().is_err(), "{bad:?}");
        }
        let ok =
            Night { latitude: Some(-34.6), longitude: Some(-58.4), temperature: 2500, ..Night::default() };
        assert!(ok.validate().is_ok());
    }

    #[test]
    fn location_from_night_only_with_both() {
        let mut config = Config::default();
        assert_eq!(location(&config), None);
        config.night.latitude = Some(-34.6);
        assert_eq!(location(&config), None, "falta la longitud");
        config.night.longitude = Some(-58.4);
        assert_eq!(location(&config), Some((-34.6, -58.4, LocationSource::Night)));
    }

    #[test]
    fn location_falls_back_to_the_weather_section() {
        let night = Night::default();
        let tree = json!({ "weather": { "latitude": -31.4, "longitude": -64.2, "units": "metric" } });
        assert_eq!(location_in(&night, &tree), Some((-31.4, -64.2, LocationSource::Weather)));
        // La de la luz nocturna manda sobre la del clima.
        let own = Night { latitude: Some(1.0), longitude: Some(2.0), ..Night::default() };
        assert_eq!(location_in(&own, &tree), Some((1.0, 2.0, LocationSource::Night)));
        // Sin sección, con coordenadas vacías, de otro tipo o fuera de rango: nada.
        for tree in [
            json!({}),
            json!({ "weather": { "latitude": null, "longitude": null } }),
            json!({ "weather": { "latitude": "-31.4", "longitude": "-64.2" } }),
            json!({ "weather": { "latitude": 120.0, "longitude": 0.0 } }),
            json!({ "weather": true }),
        ] {
            assert_eq!(location_in(&night, &tree), None, "{tree}");
        }
    }
}
