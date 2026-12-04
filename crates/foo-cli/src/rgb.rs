//! `foo rgb`: las luces RGB de la máquina, para la página «RGB» de Ajustes.
//!
//! - `foo rgb` lista los componentes con luces: los que se pueden controlar (con OpenRGB o el kernel)
//!   y los que solo se detectan, con el motivo.
//! - `foo rgb set <id> [--mode <modo>] [--color RRGGBB[,RRGGBB…]] [--brightness 0-100]` las cambia y
//!   lo guarda en `rgb.json`, junto a la configuración; `food` lo vuelve a aplicar al arrancar.
//! - `foo rgb apply` vuelve a aplicar lo guardado ahora; `foo rgb forget` lo borra (deja de aplicarse).
//!
//! Decisiones: docs/adr/0040-rgb-lighting.md.

use std::path::PathBuf;

use foo_i18n::t;
use foo_system::rgb::{self, Blocked, Change, Env, Saved};
use foo_system::Error as SystemError;
use serde_json::json;

use crate::{print_json, CliError};

/// Comandos `foo rgb ...`. `None` si `words` no es uno de ellos.
pub fn command(words: &[&str], json: bool) -> Option<Result<(), CliError>> {
    let ["rgb", rest @ ..] = words else { return None };
    Some(run(rest, json))
}

fn run(args: &[&str], json: bool) -> Result<(), CliError> {
    match args {
        [] | ["list"] => list(json),
        ["set", id, options @ ..] if !options.is_empty() => set(id, options, json),
        ["apply"] => apply(json),
        ["forget"] => forget(json),
        _ => Err(CliError::Usage(t!("cli-rgb-usage"))),
    }
}

/// Lo guardado: `rgb.json` en la carpeta de la configuración (la de `FOO_CONFIG`, si está).
pub fn saved_path() -> PathBuf {
    foo_config::path().with_file_name(rgb::SAVED_FILE)
}

fn list(json: bool) -> Result<(), CliError> {
    let report = rgb::detect();
    if json {
        return print_json(&report);
    }
    if !report.backend.installed {
        println!("{}", t!("cli-rgb-backend-missing"));
    } else if let Some(error) = &report.backend.error {
        println!("{}", t!("cli-rgb-backend-failed", error = error.as_str()));
    }
    if report.devices.is_empty() {
        println!("{}", t!("cli-rgb-none"));
    }
    for device in &report.devices {
        let state = match (device.controllable, device.blocked) {
            (true, _) => device.active_mode.clone().unwrap_or_default(),
            (false, Some(Blocked::BackendMissing)) => t!("cli-rgb-blocked-backend-missing"),
            (false, _) => t!("cli-rgb-blocked-not-listed"),
        };
        println!("{:<44} {:<12} {}", device.id, device.kind, state);
    }
    Ok(())
}

/// Las opciones de `set`, de a pares.
fn parse_change(options: &[&str]) -> Result<Change, CliError> {
    let usage = || CliError::Usage(t!("cli-rgb-usage"));
    let mut change = Change::default();
    let mut rest = options;
    while let [flag, value, more @ ..] = rest {
        match *flag {
            "--mode" if !value.trim().is_empty() => change.mode = Some(value.trim().to_string()),
            "--color" | "--colors" => {
                change.colors = value.split(',').map(rgb::parse_color).collect::<Result<_, _>>()?;
            }
            "--brightness" => change.brightness = Some(rgb::parse_brightness(value)?),
            _ => return Err(usage()),
        }
        rest = more;
    }
    if !rest.is_empty() || change.is_empty() {
        return Err(usage());
    }
    Ok(change)
}

fn set(id: &str, options: &[&str], json: bool) -> Result<(), CliError> {
    let mut change = parse_change(options)?;
    let env = Env::system();
    // A OpenRGB se le pasa el número del componente, que sale de la lista (con el servidor que deja
    // `food`, al instante); los LEDs del kernel se cambian directo.
    let report = rgb::needs_report(id).then(|| rgb::detect_in(&env));
    // El modo se guarda con el nombre exacto que da OpenRGB (`static` → `Static`).
    let device = report.as_ref().and_then(|r| r.devices.iter().find(|d| d.id == id));
    if let (Some(device), Some(mode)) = (device, &change.mode) {
        if let Some(found) = device.modes.iter().find(|m| m.name.eq_ignore_ascii_case(mode)) {
            change.mode = Some(found.name.clone());
        }
    }
    rgb::apply_in(&env, report.as_ref(), &[(id.to_string(), change.clone())])?;
    let path = saved_path();
    let mut saved = Saved::load(&path);
    saved.remember(id, &change);
    saved.save(&path)?;
    if json {
        return print_json(&json!({ "ok": true, "id": id, "saved": saved.devices[id] }));
    }
    Ok(())
}

fn apply(json: bool) -> Result<(), CliError> {
    let count = rgb::restore_in(&Env::system(), &saved_path(), std::time::Duration::ZERO)?;
    if json {
        return print_json(&json!({ "ok": true, "devices": count }));
    }
    println!("{}", t!("cli-rgb-applied", count = count));
    Ok(())
}

fn forget(json: bool) -> Result<(), CliError> {
    match std::fs::remove_file(saved_path()) {
        Ok(()) => {}
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
        Err(e) => return Err(SystemError::Failed(e.to_string()).into()),
    }
    if json {
        return print_json(&json!({ "ok": true }));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_rgb_words_are_taken() {
        assert!(command(&["volume"], false).is_none());
        for bad in
            [&["rgb", "set"][..], &["rgb", "set", "openrgb:Placa"], &["rgb", "nope"], &["rgb", "apply", "ya"]]
        {
            assert!(matches!(command(bad, false), Some(Err(CliError::Usage(_)))), "{bad:?}");
        }
    }

    #[test]
    fn set_options_are_parsed_in_pairs() {
        foo_i18n::set_language("es");
        let change =
            parse_change(&["--mode", "Static", "--color", "#ff0000,00ff00", "--brightness", "40%"]).ok();
        assert_eq!(
            change,
            Some(Change {
                mode: Some("Static".into()),
                colors: vec!["FF0000".into(), "00FF00".into()],
                brightness: Some(40)
            })
        );
        assert_eq!(parse_change(&["--brightness", "0"]).ok().and_then(|c| c.brightness), Some(0));
        for bad in [&["--mode"][..], &["--mode", " "], &["--speed", "10"], &["--mode", "Static", "--color"]] {
            assert!(matches!(parse_change(bad), Err(CliError::Usage(_))), "{bad:?}");
        }
        assert!(matches!(parse_change(&["--color", "rojo"]), Err(CliError::System(SystemError::Invalid(_)))));
        assert!(matches!(
            parse_change(&["--brightness", "200"]),
            Err(CliError::System(SystemError::Invalid(_)))
        ));
    }
}
