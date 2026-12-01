//! El perfil de energía (ahorro, equilibrado, rendimiento), con `powerprofilesctl` de
//! power-profiles-daemon (o de `tuned-ppd`, que trae el mismo comando).
//!
//! Sin `powerprofilesctl`, o si el servicio no contesta, queda `available: false`.

use std::time::Duration;

use foo_i18n::t;
use serde::{Deserialize, Serialize};

use crate::{exec, Error, Result};

/// Los perfiles que se pueden pedir, de menos a más consumo.
pub const PROFILES: [&str; 3] = ["power-saver", "balanced", "performance"];

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct PowerProfile {
    pub available: bool,
    /// El perfil activo.
    pub current: Option<String>,
    /// Los que ofrece este equipo (`performance` solo si el hardware lo permite), en el orden de
    /// [`PROFILES`].
    pub profiles: Vec<String>,
}

/// Lee el perfil activo y los disponibles (`powerprofilesctl list`). Nunca falla.
pub fn read() -> PowerProfile {
    exec::run("powerprofilesctl", &["list"]).map(|out| parse_list(&out)).unwrap_or_default()
}

/// La salida de `powerprofilesctl list`: un perfil por línea que termina en `:`, el activo con `*`.
///
/// ```text
///   performance:
///     CpuDriver:  amd_pstate
/// * balanced:
///     CpuDriver:  amd_pstate
/// ```
pub fn parse_list(text: &str) -> PowerProfile {
    let mut current = None;
    let mut found = Vec::new();
    for line in text.lines() {
        // Los perfiles van en la columna 0 con «* » o «  » delante; sus datos, más adentro.
        let (active, rest) = match line.strip_prefix("* ") {
            Some(rest) => (true, rest),
            None => (false, line.strip_prefix("  ").unwrap_or(line)),
        };
        if rest.starts_with(' ') || rest.starts_with('\t') {
            continue;
        }
        let Some(name) = rest.trim_end().strip_suffix(':') else { continue };
        if name.is_empty() || name.contains(char::is_whitespace) {
            continue;
        }
        if active {
            current = Some(name.to_string());
        }
        found.push(name.to_string());
    }
    let mut profiles: Vec<String> =
        PROFILES.iter().filter(|p| found.iter().any(|f| f == *p)).map(|p| p.to_string()).collect();
    // Alguno que no conocemos (otro daemon) también se muestra, al final.
    profiles.extend(found.into_iter().filter(|f| !PROFILES.contains(&f.as_str())));
    PowerProfile { available: !profiles.is_empty(), current, profiles }
}

/// El comando para pasar a `profile`. Falla si no es uno de [`PROFILES`].
pub fn set_argv(profile: &str) -> Result<Vec<String>> {
    if !PROFILES.contains(&profile) {
        let valid = PROFILES.join(", ");
        return Err(Error::Invalid(t!("system-power-profile-invalid", value = profile, valid = valid)));
    }
    Ok(vec!["powerprofilesctl".into(), "set".into(), profile.into()])
}

/// Pasa a `profile`. Si este equipo no lo ofrece, falla sin intentarlo.
pub fn set(profile: &str) -> Result<()> {
    let argv = set_argv(profile)?;
    let state = read();
    if !state.available {
        return Err(Error::Unavailable(t!(
            "system-tool-missing",
            tool = "powerprofilesctl",
            what = "power-profiles-daemon"
        )));
    }
    if !state.profiles.iter().any(|p| p == profile) {
        return Err(Error::Invalid(t!("system-power-profile-unsupported", value = profile)));
    }
    let args: Vec<&str> = argv[1..].iter().map(String::as_str).collect();
    exec::run_checked(&argv[0], &args, Duration::from_secs(5))
        .map(|_| ())
        .map_err(|e| e.into_error("powerprofilesctl", "power-profiles-daemon"))
}

#[cfg(test)]
mod tests {
    use super::*;

    const LIST: &str = "  performance:\n    CpuDriver:\tamd_pstate\n    Degraded:   no\n\n* balanced:\n    CpuDriver:\tamd_pstate\n    PlatformDriver:\tplaceholder\n\n  power-saver:\n    CpuDriver:\tamd_pstate\n    PlatformDriver:\tplaceholder\n";

    #[test]
    fn the_list_gives_the_current_and_the_available_profiles() {
        let p = parse_list(LIST);
        assert!(p.available);
        assert_eq!(p.current.as_deref(), Some("balanced"));
        assert_eq!(p.profiles, ["power-saver", "balanced", "performance"]);
    }

    #[test]
    fn a_machine_without_performance_lists_only_two() {
        let p =
            parse_list("* power-saver:\n    Driver:  placeholder\n\n  balanced:\n    Driver:  placeholder\n");
        assert_eq!(p.current.as_deref(), Some("power-saver"));
        assert_eq!(p.profiles, ["power-saver", "balanced"]);
    }

    #[test]
    fn nothing_readable_is_unavailable() {
        assert_eq!(parse_list(""), PowerProfile::default());
        assert!(!parse_list("Failed to connect\n").available);
    }

    #[test]
    fn setting_builds_the_command_and_rejects_unknown_profiles() {
        assert_eq!(set_argv("performance").unwrap(), ["powerprofilesctl", "set", "performance"]);
        assert_eq!(set_argv("power-saver").unwrap(), ["powerprofilesctl", "set", "power-saver"]);
        assert!(matches!(set_argv("turbo"), Err(Error::Invalid(_))));
        assert!(matches!(set_argv(""), Err(Error::Invalid(_))));
        // Sin `powerprofilesctl` (como en esta máquina de pruebas) ni lo intenta: no cambia nada.
        if exec::run("powerprofilesctl", &["--help"]).is_none() {
            assert!(matches!(set("balanced"), Err(Error::Unavailable(_))));
        }
    }
}
