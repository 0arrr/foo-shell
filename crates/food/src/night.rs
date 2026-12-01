//! La luz nocturna: mientras `night.enabled` esté encendida, `food` mantiene corriendo la
//! herramienta que pinta la pantalla (wlsunset, gammastep o hyprsunset, la primera instalada).
//!
//! Un hilo mira la configuración cada segundo y compara el comando que corresponde
//! ([`foo_system::night::plan`]) con el que está corriendo: si cambió (otra temperatura, se apagó, se
//! pasó a automática), termina el proceso y arranca el nuevo. Cuando la herramienta no sabe del
//! atardecer (hyprsunset, o gammastep sin ubicación) el hilo decide si es de noche. El proceso muere
//! con `food` (`PR_SET_PDEATHSIG`), y al terminar el compositor vuelve los colores a la normalidad.
//! Decisiones: docs/adr/0012-display-settings-and-night-light.md.

use std::os::unix::process::CommandExt;
use std::process::{Child, Command, Stdio};
use std::thread;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use foo_compositor::Kind;
use foo_config::Config;
use foo_i18n::t;
use foo_system::night::{self, Plan, Settings};

/// Cuánto se espera para volver a arrancar una herramienta que se cerró enseguida (no tiene sentido
/// insistir cada segundo si, por ejemplo, el compositor no le da el control de la gamma).
const RETRY_AFTER: Duration = Duration::from_secs(30);
/// Una herramienta que dura menos que esto «se cerró enseguida».
const QUICK_EXIT: Duration = Duration::from_secs(10);

/// El proceso que está corriendo y el comando con el que se arrancó.
pub struct Supervisor {
    running: Option<(Vec<String>, Child, Instant)>,
    /// Hasta cuándo no se reintenta un comando que se cerró enseguida.
    backoff: Option<(Vec<String>, Instant)>,
}

impl Supervisor {
    pub fn new() -> Supervisor {
        Supervisor { running: None, backoff: None }
    }

    /// Deja corriendo `wanted` (o nada). Si ya corre ese mismo comando, no hace nada; si se cerró,
    /// lo vuelve a arrancar (o espera, si se cerró enseguida).
    pub fn apply(&mut self, wanted: Option<Vec<String>>, now: Instant) {
        if let Some((command, child, started)) = &mut self.running {
            match child.try_wait() {
                Ok(None) if Some(&*command) == wanted.as_ref() => return,
                Ok(None) => {}
                // Se cerró sola.
                result => {
                    let status = result.ok().flatten().map(|s| s.to_string()).unwrap_or_default();
                    eprintln!(
                        "food: {}",
                        t!("food-night-exited", tool = command[0].as_str(), status = status)
                    );
                    if now.saturating_duration_since(*started) < QUICK_EXIT {
                        self.backoff = Some((command.clone(), now + RETRY_AFTER));
                    }
                }
            }
        }
        self.stop();
        let Some(command) = wanted else {
            self.backoff = None;
            return;
        };
        if let Some((failed, until)) = &self.backoff {
            if *failed == command && now < *until {
                return;
            }
        }
        self.backoff = None;
        match spawn(&command) {
            Ok(child) => self.running = Some((command, child, now)),
            Err(e) => {
                let reason = e.to_string();
                eprintln!("food: {}", t!("food-night-failed", tool = command[0].as_str(), reason = reason));
                self.backoff = Some((command, now + RETRY_AFTER));
            }
        }
    }

    /// Termina el proceso, si hay uno: primero con SIGTERM (para que suelte la gamma prolijo) y, si
    /// no termina en un segundo, a la fuerza.
    pub fn stop(&mut self) {
        let Some((_, mut child, _)) = self.running.take() else { return };
        if let Ok(pid) = i32::try_from(child.id()) {
            // SAFETY: mandar una señal a un proceso hijo propio (que todavía no se esperó) es seguro.
            unsafe {
                libc::kill(pid, libc::SIGTERM);
            }
        }
        let deadline = Instant::now() + Duration::from_secs(1);
        while Instant::now() < deadline {
            if !matches!(child.try_wait(), Ok(None)) {
                return;
            }
            thread::sleep(Duration::from_millis(20));
        }
        let _ = child.kill();
        let _ = child.wait();
    }

    /// El comando que está corriendo ahora.
    #[cfg(test)]
    fn current(&self) -> Option<&[String]> {
        self.running.as_ref().map(|(c, _, _)| c.as_slice())
    }
}

impl Drop for Supervisor {
    fn drop(&mut self) {
        self.stop();
    }
}

fn spawn(command: &[String]) -> std::io::Result<Child> {
    let mut cmd = Command::new(&command[0]);
    cmd.args(&command[1..]).stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null());
    // SAFETY: en el hijo, antes del exec, solo se llama a `prctl` (seguro después de fork). La señal
    // llega cuando termina el hilo que lo creó: es el de la luz nocturna, que vive lo que `food`.
    unsafe {
        cmd.pre_exec(|| {
            libc::prctl(libc::PR_SET_PDEATHSIG, libc::SIGTERM);
            Ok(())
        });
    }
    cmd.spawn()
}

/// Lo que pide la configuración en este momento: el comando a dejar corriendo, o nada.
/// `is_night` se llama solo si hace falta (cuando la herramienta no sabe del atardecer).
pub fn wanted(
    config: &Config,
    tool: Option<night::Tool>,
    is_night: impl FnOnce(Option<(f64, f64)>) -> bool,
) -> Option<Vec<String>> {
    let tool = tool?;
    let location = foo_config::night::location(config).map(|(lat, lon, _)| (lat, lon));
    let settings = Settings {
        enabled: config.night.enabled,
        temperature: config.night.temperature,
        auto: config.night.auto,
        location,
    };
    match night::plan(tool, &settings) {
        Plan::Off => None,
        Plan::Always(command) => Some(command),
        Plan::AtNight { command, location } => is_night(location).then_some(command),
    }
}

/// Arranca el hilo. `compositor` es el nombre del de la sesión (hyprsunset solo sirve en Hyprland).
pub fn start(compositor: &str) {
    let hyprland = Kind::from_name(compositor) == Some(Kind::Hyprland);
    thread::spawn(move || {
        let mut supervisor = Supervisor::new();
        // El desfase horario se pide a `date` una vez por minuto, no cada segundo.
        let mut offset: Option<(i64, Instant)> = None;
        loop {
            let now = Instant::now();
            if let Ok(config) = foo_config::load() {
                let tool = night::detect(std::env::var_os("PATH").as_deref(), hyprland);
                let command = wanted(&config, tool, |location| {
                    let fresh =
                        offset.filter(|(_, at)| now.saturating_duration_since(*at) < Duration::from_secs(60));
                    let minutes = match fresh {
                        Some((minutes, _)) => minutes,
                        None => {
                            let minutes = foo_system::dates::utc_offset_minutes();
                            offset = Some((minutes, now));
                            minutes
                        }
                    };
                    let unix = SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs() as i64);
                    night::is_night(location, unix / 60, minutes)
                });
                supervisor.apply(command, now);
            }
            thread::sleep(Duration::from_secs(1));
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sleep_for(seconds: &str) -> Vec<String> {
        vec!["sleep".into(), seconds.into()]
    }

    #[test]
    fn wanted_follows_the_config() {
        let mut config = Config::default();
        let never = |_: Option<(f64, f64)>| -> bool { panic!("no hacía falta saber si es de noche") };
        assert_eq!(wanted(&config, Some(night::Tool::Wlsunset), never), None, "apagada");
        config.night.enabled = true;
        assert_eq!(wanted(&config, None, never), None, "sin herramienta");
        let command = wanted(&config, Some(night::Tool::Wlsunset), never).unwrap();
        assert_eq!(command[..3], ["wlsunset", "-t", "4500"]);

        // hyprsunset automática: solo de noche, con la ubicación de la configuración.
        config.night.auto = true;
        config.night.latitude = Some(-34.6);
        config.night.longitude = Some(-58.4);
        let mut asked = None;
        let day = wanted(&config, Some(night::Tool::Hyprsunset), |location| {
            asked = location;
            false
        });
        assert_eq!((day, asked), (None, Some((-34.6, -58.4))));
        let at_night = wanted(&config, Some(night::Tool::Hyprsunset), |_| true).unwrap();
        assert_eq!(at_night, ["hyprsunset", "-t", "4500"]);
    }

    /// Con `sleep` en lugar de una herramienta de verdad: nunca toca la pantalla.
    #[test]
    fn supervisor_starts_replaces_and_stops() {
        let mut s = Supervisor::new();
        let now = Instant::now();
        s.apply(Some(sleep_for("30")), now);
        let first = s.running.as_ref().unwrap().1.id();
        s.apply(Some(sleep_for("30")), now);
        assert_eq!(s.running.as_ref().unwrap().1.id(), first, "el mismo comando no se reinicia");

        s.apply(Some(sleep_for("31")), now);
        assert_eq!(s.current().unwrap(), ["sleep", "31"]);
        assert_ne!(s.running.as_ref().unwrap().1.id(), first);

        s.apply(None, now);
        assert!(s.current().is_none());
    }

    #[test]
    fn a_tool_that_exits_at_once_waits_before_retrying() {
        let mut s = Supervisor::new();
        let start = Instant::now();
        let quick = vec!["true".to_string()];
        s.apply(Some(quick.clone()), start);
        let pid = s.running.as_ref().unwrap().1.id();
        thread::sleep(Duration::from_millis(200));
        // Se cerró: no se vuelve a arrancar enseguida.
        s.apply(Some(quick.clone()), start + Duration::from_secs(1));
        assert!(s.current().is_none());
        s.apply(Some(quick.clone()), start + Duration::from_secs(5));
        assert!(s.current().is_none());
        // Pasado el tiempo de espera, sí.
        s.apply(Some(quick.clone()), start + Duration::from_secs(1) + RETRY_AFTER);
        assert_ne!(s.running.as_ref().unwrap().1.id(), pid);
        // Otro comando no espera.
        s.apply(Some(sleep_for("30")), start + Duration::from_secs(1) + RETRY_AFTER);
        assert_eq!(s.current().unwrap(), ["sleep", "30"]);
    }

    #[test]
    fn a_missing_program_is_not_retried_every_second() {
        let mut s = Supervisor::new();
        let now = Instant::now();
        let missing = vec!["foo-no-such-night-tool".to_string()];
        s.apply(Some(missing.clone()), now);
        assert!(s.current().is_none());
        assert!(s.backoff.is_some());
    }
}
