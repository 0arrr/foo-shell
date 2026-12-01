//! El clima en el estado del sistema: cada `weather.refresh_minutes` se le pide a Open-Meteo (ver
//! `foo_system::weather`) y se guarda en `System.weather`, que la UI recibe con `system_changed`.
//!
//! Apagado (`weather.enabled = false`, lo de por defecto) o sin ciudad no se pide nada. Al arrancar se
//! usa el caché (`~/.cache/foo/weather.json`), así no se pregunta de nuevo en cada inicio de sesión.
//! Si Open-Meteo no contesta se queda lo último que hubo y se reintenta a los 5 minutos.

use std::sync::atomic::{AtomicBool, Ordering};
use std::thread;
use std::time::Duration;

use foo_config::weather::Units;
use foo_system::weather::{self, Settings, Weather};

use crate::{store_system, Subscribers, SystemState};

/// `{"request":"weather_refresh"}` (lo manda `foo weather set-city`): pedirlo ya.
static REFRESH: AtomicBool = AtomicBool::new(false);

/// Cada cuánto se mira si cambió la configuración o si toca pedirlo.
const TICK: Duration = Duration::from_secs(5);
/// Después de un error, cuánto se espera para reintentar.
const RETRY_SECONDS: u64 = 5 * 60;

pub fn request_refresh() {
    REFRESH.store(true, Ordering::Relaxed);
}

fn settings(config: &foo_config::Config) -> Settings {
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

pub fn start(system: SystemState, subscribers: Subscribers) {
    thread::spawn(move || run(&system, &subscribers));
}

/// Qué hacer en esta vuelta.
#[derive(Debug, PartialEq)]
enum Step {
    /// Apagado o sin ciudad: no hay clima.
    Clear,
    /// Pedirlo a Open-Meteo.
    Fetch,
    /// Lo que hay sirve.
    Keep,
}

/// `last_try`: cuándo se intentó por última vez (con o sin éxito) para esta configuración.
fn next_step(settings: &Settings, current: &Weather, last_try: Option<u64>, forced: bool, now: u64) -> Step {
    if settings.location().is_none() {
        return Step::Clear;
    }
    if forced || last_try.is_none() {
        return Step::Fetch;
    }
    let since_try = now.saturating_sub(last_try.unwrap_or(0));
    if current.available && weather::is_fresh(current, settings.refresh_minutes, now) {
        Step::Keep
    } else if current.available && since_try < u64::from(settings.refresh_minutes) * 60 {
        // Se pidió hace poco y falló: lo viejo se queda hasta el reintento.
        if since_try >= RETRY_SECONDS {
            Step::Fetch
        } else {
            Step::Keep
        }
    } else if since_try >= RETRY_SECONDS.min(u64::from(settings.refresh_minutes) * 60) {
        Step::Fetch
    } else {
        Step::Keep
    }
}

fn run(system: &SystemState, subscribers: &Subscribers) {
    let cache = weather::cache_path();
    let mut seen: Option<Settings> = None;
    let mut last_try: Option<u64> = None;
    let mut current = Weather::default();
    loop {
        let config = foo_config::load().unwrap_or_default();
        let wanted = settings(&config);
        if seen.as_ref() != Some(&wanted) {
            // Otra ciudad, otras unidades o recién arrancado: lo guardado, si es de esta ciudad.
            current = weather::load_cache(&cache, &wanted).unwrap_or_else(|| wanted.unavailable());
            last_try = current.updated.filter(|_| current.available);
            seen = Some(wanted.clone());
        }
        let forced = REFRESH.swap(false, Ordering::Relaxed);
        let now = weather::now();
        match next_step(&wanted, &current, last_try, forced, now) {
            Step::Clear => current = wanted.unavailable(),
            Step::Fetch => {
                last_try = Some(now);
                if let Ok(fresh) = weather::fetch(&wanted) {
                    let _ = weather::save_cache(&cache, &wanted, &fresh);
                    current = fresh;
                }
            }
            Step::Keep => {}
        }
        // El idioma pudo cambiar: la descripción va en el de ahora.
        current.localize();
        if let Ok(mut next) = system.lock().map(|s| s.clone()) {
            next.weather = current.clone();
            store_system(system, subscribers, next);
        }
        thread::sleep(TICK);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn madrid() -> Settings {
        Settings {
            enabled: true,
            city: "Madrid".into(),
            latitude: Some(40.4),
            longitude: Some(-3.7),
            fahrenheit: false,
            refresh_minutes: 30,
        }
    }

    #[test]
    fn nothing_is_asked_while_off_or_without_a_city() {
        let off = Settings { enabled: false, ..madrid() };
        assert_eq!(next_step(&off, &Weather::default(), None, true, 1_000), Step::Clear);
        let no_city = Settings { latitude: None, ..madrid() };
        assert_eq!(next_step(&no_city, &Weather::default(), None, false, 1_000), Step::Clear);
    }

    #[test]
    fn it_is_asked_at_start_when_stale_and_when_forced() {
        let s = madrid();
        let fresh = Weather { available: true, updated: Some(1_000), ..Weather::default() };
        assert_eq!(next_step(&s, &Weather::default(), None, false, 1_000), Step::Fetch, "sin nada");
        assert_eq!(next_step(&s, &fresh, Some(1_000), false, 1_000 + 60), Step::Keep, "fresco");
        assert_eq!(next_step(&s, &fresh, Some(1_000), true, 1_000 + 60), Step::Fetch, "set-city");
        assert_eq!(next_step(&s, &fresh, Some(1_000), false, 1_000 + 30 * 60), Step::Fetch, "venció");
    }

    #[test]
    fn after_a_failure_it_waits_before_retrying() {
        let s = madrid();
        // Nunca anduvo: reintenta a los 5 minutos.
        let none = Weather::default();
        assert_eq!(next_step(&s, &none, Some(1_000), false, 1_000 + 60), Step::Keep);
        assert_eq!(next_step(&s, &none, Some(1_000), false, 1_000 + 5 * 60), Step::Fetch);
        // Anduvo, venció y el último intento falló: lo viejo se queda 5 minutos más.
        let old = Weather { available: true, updated: Some(0), ..Weather::default() };
        assert_eq!(next_step(&s, &old, Some(10_000), false, 10_000 + 60), Step::Keep);
        assert_eq!(next_step(&s, &old, Some(10_000), false, 10_000 + 5 * 60), Step::Fetch);
    }
}
