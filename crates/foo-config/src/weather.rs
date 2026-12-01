//! La sección `weather` de la configuración: el clima de Open-Meteo (ver `foo_system::weather` y
//! docs/adr/0013-settings-core-data.md).

use foo_i18n::t;
use serde::{Deserialize, Serialize};

use crate::{check_range, Error, Result};

/// En qué se muestran las temperaturas.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Units {
    #[default]
    Celsius,
    Fahrenheit,
}

/// El clima. Apagado por defecto: hasta que se enciende no se pide nada a Open-Meteo.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Weather {
    pub enabled: bool,
    /// El nombre que se muestra (`foo weather set-city` guarda el que encontró Open-Meteo).
    pub city: String,
    /// Las coordenadas de la ciudad: es lo único que se le manda a Open-Meteo.
    pub latitude: Option<f64>,
    pub longitude: Option<f64>,
    pub units: Units,
    /// Cada cuántos minutos `food` lo vuelve a pedir (10 a 1440).
    pub refresh_minutes: u32,
}

// Las coordenadas vienen de JSON y se validan: nunca son NaN. `Config` necesita `Eq`.
impl Eq for Weather {}

impl Default for Weather {
    fn default() -> Self {
        Self {
            enabled: false,
            city: String::new(),
            latitude: None,
            longitude: None,
            units: Units::Celsius,
            refresh_minutes: 30,
        }
    }
}

impl Weather {
    pub(crate) fn validate(&self) -> Result<()> {
        check_range("weather.refresh_minutes", self.refresh_minutes, 10, 1440)?;
        if self.city.chars().count() > 200 || self.city.chars().any(char::is_control) {
            return Err(Error::Invalid(t!("config-weather-city-invalid", max = 200)));
        }
        for (key, value, limit) in
            [("weather.latitude", self.latitude, 90.0), ("weather.longitude", self.longitude, 180.0)]
        {
            if value.is_some_and(|v| !v.is_finite() || v.abs() > limit) {
                let value = format!("{}", value.unwrap_or_default());
                return Err(Error::Invalid(t!(
                    "config-weather-coordinate-invalid",
                    key = key,
                    max = limit,
                    value = value
                )));
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::path::PathBuf;

    use super::*;
    use crate::{load_from, set_in};

    fn temp(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("foo-config-weather-{}-{name}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        dir.join("config.json")
    }

    #[test]
    fn weather_is_off_by_default_and_has_its_keys() {
        let config = load_from(&temp("default")).unwrap();
        assert_eq!(config.weather, Weather::default());
        assert!(!config.weather.enabled);
        assert_eq!(config.weather.units, Units::Celsius);
        assert_eq!(config.weather.refresh_minutes, 30);
        assert_eq!(config.get("weather.latitude"), Some(serde_json::Value::Null));
        assert_eq!(config.get("weather.units"), Some(serde_json::json!("celsius")));

        let file = temp("set");
        set_in(&file, "weather.city", "Madrid").unwrap();
        set_in(&file, "weather.latitude", "40.4165").unwrap();
        set_in(&file, "weather.longitude", "-3.70256").unwrap();
        set_in(&file, "weather.units", "fahrenheit").unwrap();
        set_in(&file, "weather.refresh_minutes", "60").unwrap();
        let w = set_in(&file, "weather.enabled", "true").unwrap().weather;
        assert_eq!(
            w,
            Weather {
                enabled: true,
                city: "Madrid".into(),
                latitude: Some(40.4165),
                longitude: Some(-3.70256),
                units: Units::Fahrenheit,
                refresh_minutes: 60,
            }
        );
        assert_eq!(load_from(&file).unwrap().weather, w, "se guardó");
        let _ = fs::remove_dir_all(file.parent().unwrap());
    }

    #[test]
    fn weather_rejects_bad_values_without_writing() {
        let file = temp("bad");
        set_in(&file, "weather.latitude", "10").unwrap();
        for (key, bad) in [
            ("weather.latitude", "91"),
            ("weather.latitude", "-90.5"),
            ("weather.longitude", "180.01"),
            ("weather.units", "kelvin"),
            ("weather.refresh_minutes", "5"),
            ("weather.refresh_minutes", "1441"),
            ("weather.enabled", "si"),
            ("weather.nope", "1"),
        ] {
            assert!(set_in(&file, key, bad).is_err(), "{key} = {bad}");
        }
        assert!(set_in(&file, "weather.city", &"x".repeat(201)).is_err());
        assert_eq!(load_from(&file).unwrap().weather.latitude, Some(10.0), "lo inválido no se guardó");
        // Se puede volver a dejar sin ciudad.
        assert_eq!(set_in(&file, "weather.latitude", "null").unwrap().weather.latitude, None);
        let _ = fs::remove_dir_all(file.parent().unwrap());
    }

    #[test]
    fn the_power_menu_confirms_everything_by_default() {
        let file = temp("power-confirm");
        let confirm = load_from(&file).unwrap().power.confirm;
        assert!(confirm.hibernate && confirm.logout && confirm.reboot && confirm.poweroff);
        let config = set_in(&file, "power.confirm.reboot", "false").unwrap();
        assert!(!config.power.confirm.reboot && config.power.confirm.poweroff);
        assert!(set_in(&file, "power.confirm.suspend", "false").is_err(), "suspender no pide confirmación");
        assert!(set_in(&file, "power.confirm.logout", "nunca").is_err());
        assert!(!load_from(&file).unwrap().power.confirm.reboot);
        let _ = fs::remove_dir_all(file.parent().unwrap());
    }
}
