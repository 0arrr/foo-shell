//! La luz nocturna: qué herramienta la aplica, con qué argumentos y, cuando la herramienta no sabe
//! del atardecer, si ahora es de noche.
//!
//! No corre nada: `food` mantiene vivo el proceso que dice [`plan`] y `foo` solo cambia la
//! configuración. Las tres herramientas usan el protocolo de gamma del compositor, que vuelve los
//! colores a la normalidad cuando el cliente se cierra, así que apagarla es terminar el proceso.
//! Decisiones: docs/adr/0012-display-settings-and-night-light.md.

use std::ffi::OsStr;
use std::os::unix::fs::PermissionsExt;
use std::path::Path;

/// La temperatura de día (sin cambio de color).
pub const DAY_TEMPERATURE: u32 = 6500;

/// Horario fijo cuando no se sabe dónde está la persona: de 19:00 a 7:00.
pub const FALLBACK_SUNSET_MINUTES: i64 = 19 * 60;
pub const FALLBACK_SUNRISE_MINUTES: i64 = 7 * 60;

/// Las herramientas que se saben usar, en orden de preferencia.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tool {
    /// La preferida: anda en niri, Hyprland y cualquier compositor con `wlr-gamma-control`, y
    /// calcula el atardecer sola.
    Wlsunset,
    /// También calcula el atardecer (`-l lat:lon`).
    Gammastep,
    /// Solo Hyprland (usa su protocolo propio) y no sabe del atardecer: lo calcula foo.
    Hyprsunset,
}

impl Tool {
    pub const ALL: [Tool; 3] = [Tool::Wlsunset, Tool::Gammastep, Tool::Hyprsunset];

    /// El nombre del programa (es también el de `night.tool` en el JSON).
    pub fn name(self) -> &'static str {
        match self {
            Tool::Wlsunset => "wlsunset",
            Tool::Gammastep => "gammastep",
            Tool::Hyprsunset => "hyprsunset",
        }
    }
}

/// La primera herramienta instalada (un ejecutable con ese nombre en `path`, la variable `PATH`).
/// hyprsunset cuenta solo en Hyprland.
pub fn detect(path: Option<&OsStr>, hyprland: bool) -> Option<Tool> {
    let path = path?;
    Tool::ALL
        .into_iter()
        .filter(|t| hyprland || *t != Tool::Hyprsunset)
        .find(|tool| std::env::split_paths(path).any(|dir| is_executable(&dir.join(tool.name()))))
}

fn is_executable(file: &Path) -> bool {
    file.metadata().is_ok_and(|m| m.is_file() && m.permissions().mode() & 0o111 != 0)
}

/// Lo que pide la configuración.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Settings {
    pub enabled: bool,
    /// Kelvin de noche (2500 a 6500).
    pub temperature: u32,
    /// Solo de noche (del atardecer al amanecer).
    pub auto: bool,
    /// Latitud y longitud, si se saben.
    pub location: Option<(f64, f64)>,
}

/// Qué tiene que estar corriendo.
#[derive(Debug, Clone, PartialEq)]
pub enum Plan {
    /// Nada (apagada).
    Off,
    /// Este comando (programa y argumentos), siempre: la herramienta se ocupa del horario si lo hay.
    Always(Vec<String>),
    /// Este comando solo de noche: la herramienta no sabe del atardecer y lo decide `food` con
    /// [`is_night`] (con esta ubicación, o con el horario fijo si no hay).
    AtNight { command: Vec<String>, location: Option<(f64, f64)> },
}

/// El comando para cada caso. Con la luz fija (no automática), wlsunset y gammastep reciben la
/// misma temperatura de día y de noche (wlsunset pide que la de día sea mayor: va un grado más).
pub fn plan(tool: Tool, settings: &Settings) -> Plan {
    if !settings.enabled {
        return Plan::Off;
    }
    let t = settings.temperature;
    let day = DAY_TEMPERATURE.max(t + 1);
    let command = |args: Vec<String>| {
        let mut command = vec![tool.name().to_string()];
        command.extend(args);
        command
    };
    let s = |text: &str| text.to_string();
    match (tool, settings.auto, settings.location) {
        (Tool::Wlsunset, false, _) => {
            // Un horario cualquiera: de día y de noche es (casi) la misma temperatura.
            Plan::Always(command(vec![
                s("-t"),
                t.to_string(),
                s("-T"),
                (t + 1).to_string(),
                s("-S"),
                s("06:00"),
                s("-s"),
                s("18:00"),
            ]))
        }
        (Tool::Wlsunset, true, Some((lat, lon))) => Plan::Always(command(vec![
            s("-t"),
            t.to_string(),
            s("-T"),
            day.to_string(),
            s("-l"),
            coordinate(lat),
            s("-L"),
            coordinate(lon),
        ])),
        (Tool::Wlsunset, true, None) => Plan::Always(command(vec![
            s("-t"),
            t.to_string(),
            s("-T"),
            day.to_string(),
            s("-S"),
            clock(FALLBACK_SUNRISE_MINUTES),
            s("-s"),
            clock(FALLBACK_SUNSET_MINUTES),
        ])),
        // `-l 0:0` es una ubicación cualquiera (gammastep pide una): con la misma temperatura de día
        // y de noche no importa. `-r`: sin transición, el cambio se ve enseguida.
        (Tool::Gammastep, false, _) => {
            Plan::Always(command(vec![s("-l"), s("0:0"), s("-t"), format!("{t}:{t}"), s("-r")]))
        }
        (Tool::Gammastep, true, Some((lat, lon))) => Plan::Always(command(vec![
            s("-l"),
            format!("{}:{}", coordinate(lat), coordinate(lon)),
            s("-t"),
            format!("{}:{t}", DAY_TEMPERATURE.max(t)),
        ])),
        (Tool::Gammastep, true, None) => Plan::AtNight {
            command: command(vec![s("-l"), s("0:0"), s("-t"), format!("{t}:{t}"), s("-r")]),
            location: None,
        },
        (Tool::Hyprsunset, false, _) => Plan::Always(command(vec![s("-t"), t.to_string()])),
        (Tool::Hyprsunset, true, location) => {
            Plan::AtNight { command: command(vec![s("-t"), t.to_string()]), location }
        }
    }
}

/// Una coordenada con cuatro decimales (unos 10 m): `-34.6037`.
fn coordinate(value: f64) -> String {
    let text = format!("{value:.4}");
    text.trim_end_matches('0').trim_end_matches('.').to_string()
}

/// `HH:MM` de minutos desde la medianoche.
fn clock(minutes: i64) -> String {
    format!("{:02}:{:02}", minutes.div_euclid(60) % 24, minutes.rem_euclid(60))
}

/// El sol en un día y un lugar.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Sun {
    /// Salida y puesta, en minutos desde 1970-01-01 00:00 UTC.
    Rises { sunrise: f64, sunset: f64 },
    /// No sale en todo el día (noche polar).
    AlwaysDown,
    /// No se pone en todo el día (sol de medianoche).
    AlwaysUp,
}

/// La salida y la puesta del sol (la ecuación del amanecer, con la refracción de siempre: -0.833°).
/// `day` es el día civil en días desde 1970-01-01; `lon` positiva al este. El error es de un par de
/// minutos, más que suficiente para encender una luz.
pub fn sun(lat: f64, lon: f64, day: i64) -> Sun {
    const J2000: f64 = 2_451_545.0;
    const UNIX_EPOCH_JD: f64 = 2_440_587.5;
    let rad = f64::to_radians;
    // El mediodía civil del día pedido, en días julianos desde J2000.
    let n = (day as f64 + UNIX_EPOCH_JD + 0.5 - J2000 + 0.0008).round();
    let mean_noon = n - lon / 360.0;
    let m = (357.5291 + 0.985_600_28 * mean_noon).rem_euclid(360.0);
    let c = 1.9148 * rad(m).sin() + 0.02 * rad(2.0 * m).sin() + 0.0003 * rad(3.0 * m).sin();
    let lambda = (m + c + 180.0 + 102.9372).rem_euclid(360.0);
    let transit = J2000 + mean_noon + 0.0053 * rad(m).sin() - 0.0069 * rad(2.0 * lambda).sin();
    let declination = (rad(lambda).sin() * rad(23.4397).sin()).asin();
    let cos_hour =
        (rad(-0.833).sin() - rad(lat).sin() * declination.sin()) / (rad(lat).cos() * declination.cos());
    if cos_hour > 1.0 {
        return Sun::AlwaysDown;
    }
    if cos_hour < -1.0 {
        return Sun::AlwaysUp;
    }
    let half_day = cos_hour.acos().to_degrees() / 360.0;
    let to_minutes = |jd: f64| (jd - UNIX_EPOCH_JD) * 1440.0;
    Sun::Rises { sunrise: to_minutes(transit - half_day), sunset: to_minutes(transit + half_day) }
}

/// ¿Es de noche? `now` en minutos desde 1970-01-01 00:00 UTC y `offset` el de la zona horaria (en
/// minutos, `-180` en Buenos Aires). Sin ubicación, de 19:00 a 7:00 hora local.
pub fn is_night(location: Option<(f64, f64)>, now: i64, offset: i64) -> bool {
    let local = now + offset;
    let Some((lat, lon)) = location else {
        let minute = local.rem_euclid(1440);
        return !(FALLBACK_SUNRISE_MINUTES..FALLBACK_SUNSET_MINUTES).contains(&minute);
    };
    match sun(lat, lon, local.div_euclid(1440)) {
        Sun::Rises { sunrise, sunset } => (now as f64) < sunrise || (now as f64) >= sunset,
        Sun::AlwaysDown => true,
        Sun::AlwaysUp => false,
    }
}

#[cfg(test)]
mod tests {
    use std::fs;

    use super::*;
    use crate::dates::days_from_civil;

    fn settings(enabled: bool, auto: bool, location: Option<(f64, f64)>) -> Settings {
        Settings { enabled, temperature: 4000, auto, location }
    }

    fn line(plan: &Plan) -> String {
        match plan {
            Plan::Off => "off".into(),
            Plan::Always(c) => c.join(" "),
            Plan::AtNight { command, .. } => format!("night: {}", command.join(" ")),
        }
    }

    #[test]
    fn detects_the_preferred_tool() {
        let dir = std::env::temp_dir().join(format!("foo-night-detect-{}", std::process::id()));
        let (a, b) = (dir.join("a"), dir.join("b"));
        fs::create_dir_all(&a).unwrap();
        fs::create_dir_all(&b).unwrap();
        let install = |dir: &Path, name: &str, mode: u32| {
            let file = dir.join(name);
            fs::write(&file, "#!/bin/sh\n").unwrap();
            fs::set_permissions(&file, fs::Permissions::from_mode(mode)).unwrap();
        };
        let path = std::env::join_paths([&a, &b]).unwrap();
        assert_eq!(detect(Some(&path), true), None);
        install(&b, "hyprsunset", 0o755);
        assert_eq!(detect(Some(&path), false), None, "hyprsunset solo en Hyprland");
        assert_eq!(detect(Some(&path), true), Some(Tool::Hyprsunset));
        install(&a, "gammastep", 0o755);
        assert_eq!(detect(Some(&path), true), Some(Tool::Gammastep));
        install(&b, "wlsunset", 0o644);
        assert_eq!(detect(Some(&path), true), Some(Tool::Gammastep), "sin permiso de ejecución no cuenta");
        install(&b, "wlsunset", 0o755);
        assert_eq!(detect(Some(&path), false), Some(Tool::Wlsunset));
        assert_eq!(detect(None, true), None);
        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn plans_each_tool() {
        let here = Some((-34.6037, -58.3816));
        assert_eq!(plan(Tool::Wlsunset, &settings(false, true, here)), Plan::Off);
        assert_eq!(
            line(&plan(Tool::Wlsunset, &settings(true, false, None))),
            "wlsunset -t 4000 -T 4001 -S 06:00 -s 18:00"
        );
        assert_eq!(
            line(&plan(Tool::Wlsunset, &settings(true, true, here))),
            "wlsunset -t 4000 -T 6500 -l -34.6037 -L -58.3816"
        );
        assert_eq!(
            line(&plan(Tool::Wlsunset, &settings(true, true, None))),
            "wlsunset -t 4000 -T 6500 -S 07:00 -s 19:00"
        );
        assert_eq!(
            line(&plan(Tool::Gammastep, &settings(true, false, here))),
            "gammastep -l 0:0 -t 4000:4000 -r"
        );
        assert_eq!(
            line(&plan(Tool::Gammastep, &settings(true, true, here))),
            "gammastep -l -34.6037:-58.3816 -t 6500:4000"
        );
        assert_eq!(
            line(&plan(Tool::Gammastep, &settings(true, true, None))),
            "night: gammastep -l 0:0 -t 4000:4000 -r"
        );
        assert_eq!(line(&plan(Tool::Hyprsunset, &settings(true, false, here))), "hyprsunset -t 4000");
        assert_eq!(
            plan(Tool::Hyprsunset, &settings(true, true, here)),
            Plan::AtNight { command: vec!["hyprsunset".into(), "-t".into(), "4000".into()], location: here }
        );
        // A 6500 K de noche, wlsunset igual necesita una de día mayor.
        let warmest = Settings { temperature: 6500, ..settings(true, true, here) };
        assert!(line(&plan(Tool::Wlsunset, &warmest)).starts_with("wlsunset -t 6500 -T 6501 "));
    }

    #[test]
    fn coordinates_and_clock_as_text() {
        assert_eq!(coordinate(-34.60372), "-34.6037");
        assert_eq!(coordinate(10.0), "10");
        assert_eq!(clock(7 * 60), "07:00");
        assert_eq!(clock(19 * 60 + 5), "19:05");
    }

    /// Minutos UTC de una fecha y hora UTC.
    fn utc(y: i64, mo: i64, d: i64, h: i64, mi: i64) -> i64 {
        days_from_civil(y, mo, d) * 1440 + h * 60 + mi
    }

    #[test]
    fn sunrise_and_sunset_in_buenos_aires() {
        // 2026-12-21 en Buenos Aires: el sol sale cerca de las 5:40 y se pone cerca de las 20:08
        // (UTC-3); se aceptan 10 minutos de diferencia.
        let Sun::Rises { sunrise, sunset } = sun(-34.6037, -58.3816, days_from_civil(2026, 12, 21)) else {
            panic!("el sol sale en Buenos Aires");
        };
        let (rise, set) = (utc(2026, 12, 21, 8, 40) as f64, utc(2026, 12, 21, 23, 8) as f64);
        assert!((sunrise - rise).abs() < 10.0, "salida {} min corrida", sunrise - rise);
        assert!((sunset - set).abs() < 10.0, "puesta {} min corrida", sunset - set);

        let offset = -180;
        let here = Some((-34.6037, -58.3816));
        assert!(!is_night(here, utc(2026, 12, 21, 15, 0), offset), "mediodía");
        assert!(is_night(here, utc(2026, 12, 22, 1, 0), offset), "22 h");
        assert!(is_night(here, utc(2026, 12, 21, 7, 0), offset), "4 de la mañana");
    }

    #[test]
    fn polar_days_and_nights() {
        let june = days_from_civil(2026, 6, 21);
        assert_eq!(sun(78.2, 15.6, june), Sun::AlwaysUp);
        assert_eq!(sun(-78.2, 15.6, june), Sun::AlwaysDown);
        assert!(!is_night(Some((78.2, 15.6)), june * 1440, 60));
        assert!(is_night(Some((-78.2, 15.6)), june * 1440 + 720, 0));
    }

    #[test]
    fn fixed_schedule_without_location() {
        let day = days_from_civil(2026, 11, 30) * 1440;
        // Buenos Aires: las 19:00 locales son las 22:00 UTC.
        assert!(!is_night(None, day + 21 * 60 + 59, -180));
        assert!(is_night(None, day + 22 * 60, -180));
        assert!(is_night(None, day + 9 * 60 + 59, -180), "6:59 local");
        assert!(!is_night(None, day + 10 * 60, -180), "7:00 local");
    }
}
