//! Cambiar el fondo de pantalla solo, cada tanto (`wallpaper.interval`).
//!
//! Un hilo mira la configuración cada 15 segundos y, cuando pasó el tiempo, pasa al fondo que sigue
//! (en orden o al azar, `wallpaper.order`): escribe `wallpaper.image` como lo haría `foo wallpaper
//! next`, y la UI y los colores del tema cambian por el aviso de configuración de siempre. Vive en
//! `food` y no en la UI para que ande aunque la shell se reinicie. Si alguien cambia el fondo a mano,
//! el tiempo empieza de nuevo. Decisiones: docs/adr/0033-fondos-por-monitor-y-animados.md.

use std::thread;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use foo_config::Config;

/// Cada cuánto se mira si toca cambiar: 15 segundos (`FOO_SLIDESHOW_CHECK_MS` lo cambia, para
/// probar sin esperar).
fn check_every() -> Duration {
    let ms = std::env::var("FOO_SLIDESHOW_CHECK_MS")
        .ok()
        .and_then(|v| v.parse::<u64>().ok())
        .filter(|ms| *ms >= 100);
    Duration::from_millis(ms.unwrap_or(15_000))
}

/// Lo que se recuerda entre una mirada y la siguiente.
#[derive(Debug)]
pub struct State {
    /// El fondo que había la última vez que se miró.
    image: String,
    /// Cuándo empezó a contar el tiempo.
    since: Instant,
}

impl State {
    pub fn new(now: Instant) -> State {
        State { image: String::new(), since: now }
    }
}

/// ¿Toca cambiar el fondo ahora? Si no está activado, o alguien lo cambió a mano desde la última
/// vez, el tiempo empieza de nuevo y no toca.
pub fn due(state: &mut State, config: &Config, now: Instant) -> bool {
    let w = &config.wallpaper;
    if !w.enabled || w.interval == 0 || w.image.is_empty() {
        state.image = w.image.clone();
        state.since = now;
        return false;
    }
    if state.image != w.image {
        // El primer vistazo, o un cambio a mano: se cuenta desde ahora.
        state.image = w.image.clone();
        state.since = now;
        return false;
    }
    now.saturating_duration_since(state.since) >= Duration::from_secs(u64::from(w.interval) * 60)
}

/// Pasa al fondo que sigue y devuelve cuál es (si hubo alguno).
pub fn advance(state: &mut State, now: Instant) -> Option<String> {
    let config = foo_config::load().ok()?;
    let seed = SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_nanos() as u64);
    let next = foo_config::wallpaper::auto_next(&config.wallpaper, seed)?.display().to_string();
    let saved = foo_config::modify_in(&foo_config::path(), |c| c.wallpaper.image = next.clone()).ok()?;
    // La paleta del fondo nuevo, lista antes de que la UI la pida (si los colores salen del fondo).
    if saved.theme.auto {
        let resolved = foo_config::theme::resolve(&saved);
        let _ = foo_config::export::apply(&saved, &resolved);
    }
    state.image = next.clone();
    state.since = now;
    Some(next)
}

/// Arranca el hilo.
pub fn start() {
    thread::spawn(|| {
        let mut state = State::new(Instant::now());
        loop {
            thread::sleep(check_every());
            let Ok(config) = foo_config::load() else { continue };
            let now = Instant::now();
            if due(&mut state, &config, now) {
                advance(&mut state, now);
            }
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    fn config(interval: u32, image: &str) -> Config {
        let mut c = Config::default();
        c.wallpaper.enabled = true;
        c.wallpaper.interval = interval;
        c.wallpaper.image = image.into();
        c.wallpaper.dir = "/fondos".into();
        c
    }

    #[test]
    fn it_changes_only_after_the_interval_and_a_manual_change_restarts_the_count() {
        let t0 = Instant::now();
        let mut state = State::new(t0);
        let minute = |n: u64| t0 + Duration::from_secs(n * 60);
        let c = config(30, "/fondos/a.png");
        // El primer vistazo no cambia nada: empieza a contar.
        assert!(!due(&mut state, &c, minute(0)));
        assert!(!due(&mut state, &c, minute(29)));
        assert!(due(&mut state, &c, minute(30)), "a los 30 minutos toca");
        assert!(due(&mut state, &c, minute(45)), "y sigue tocando hasta que se cambie");
        // Alguien lo cambió a mano a los 45: se cuenta de nuevo desde ahí.
        let manual = config(30, "/fondos/b.png");
        assert!(!due(&mut state, &manual, minute(46)));
        assert!(!due(&mut state, &manual, minute(75)));
        assert!(due(&mut state, &manual, minute(76)));
    }

    #[test]
    fn it_does_nothing_when_off_or_without_an_image() {
        let t0 = Instant::now();
        let later = t0 + Duration::from_secs(10 * 3600);
        for (name, c) in [
            ("intervalo 0", config(0, "/fondos/a.png")),
            ("sin imagen", config(30, "")),
            ("apagado", {
                let mut c = config(30, "/fondos/a.png");
                c.wallpaper.enabled = false;
                c
            }),
        ] {
            let mut state = State::new(t0);
            assert!(!due(&mut state, &c, t0), "{name}");
            assert!(!due(&mut state, &c, later), "{name}: nunca cambia");
        }
        // Se vuelve a encender: cuenta desde ese momento y no cambia de golpe.
        let mut state = State::new(t0);
        assert!(!due(&mut state, &config(0, "/fondos/a.png"), later));
        assert!(!due(&mut state, &config(30, "/fondos/a.png"), later));
        assert!(due(&mut state, &config(30, "/fondos/a.png"), later + Duration::from_secs(30 * 60)));
    }
}
