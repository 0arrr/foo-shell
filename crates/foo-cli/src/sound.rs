//! `foo audio`: el mezclador de la página «Sonido» de la configuración: qué salida y qué entrada se
//! usan y el volumen de cada aplicación. El volumen general y el del micrófono siguen en
//! `foo volume` y `foo mic`. Decisión: docs/adr/0011-settings-system-backend.md.

use foo_i18n::t;
use foo_system::mixer;
use foo_system::Error as SystemError;
use serde_json::json;

use crate::{print_json, refresh_levels, CliError};

/// Lo que se le pide a una aplicación.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum AppAction {
    Volume(u32),
    /// `Some(true)` silencia, `Some(false)` quita el silencio, `None` alterna.
    Mute(Option<bool>),
}

/// Comandos `foo audio ...`. `None` si `words` no es uno de ellos.
pub fn command(words: &[&str], json: bool) -> Option<Result<(), CliError>> {
    let ["audio", rest @ ..] = words else { return None };
    Some(match rest {
        [] => show(json),
        ["default", target] => match mixer::set_default(target) {
            Ok(device) => {
                refresh_levels();
                if json {
                    print_json(&device)
                } else {
                    Ok(())
                }
            }
            Err(e) => Err(e.into()),
        },
        ["app", id, action @ ..] => parse_app(id, action).and_then(|(id, action)| {
            match action {
                AppAction::Volume(n) => mixer::set_app_volume(id, n)?,
                AppAction::Mute(m) => mixer::set_app_muted(id, m)?,
            }
            if json {
                println!("{}", json!({ "ok": true }));
            }
            Ok(())
        }),
        _ => Err(CliError::Usage(t!("cli-audio-usage"))),
    })
}

/// Interpreta `<id> volume <n>` y `<id> mute|unmute|toggle-mute`.
fn parse_app(id: &str, action: &[&str]) -> Result<(u32, AppAction), CliError> {
    let id = id.parse::<u32>().map_err(|_| CliError::Usage(t!("cli-audio-app-id-invalid", value = id)))?;
    let action = match action {
        ["volume", n] => AppAction::Volume(
            n.parse::<u32>()
                .ok()
                .filter(|n| *n <= 150)
                .ok_or_else(|| CliError::from(SystemError::Invalid(t!("cli-volume-invalid", value = *n))))?,
        ),
        ["mute"] => AppAction::Mute(Some(true)),
        ["unmute"] => AppAction::Mute(Some(false)),
        ["toggle-mute"] => AppAction::Mute(None),
        _ => return Err(CliError::Usage(t!("cli-audio-usage"))),
    };
    Ok((id, action))
}

fn show(json: bool) -> Result<(), CliError> {
    let m = mixer::read();
    if json {
        return print_json(&m);
    }
    if !m.available {
        println!("{}", t!("cli-audio-unavailable"));
        return Ok(());
    }
    let device = |d: &mixer::Device| {
        let muted = if d.muted { " [mute]" } else { "" };
        println!(
            "  {} {:>4}  {:>3}%{muted}  {}",
            if d.default { '*' } else { ' ' },
            d.id,
            d.volume,
            d.description
        );
    };
    println!("{}", t!("cli-audio-outputs"));
    m.outputs.iter().for_each(device);
    println!("{}", t!("cli-audio-inputs"));
    m.inputs.iter().for_each(device);
    println!("{}", t!("cli-audio-apps"));
    for a in &m.apps {
        let muted = if a.muted { " [mute]" } else { "" };
        println!("    {:>4}  {:>3}%{muted}  {}", a.id, a.volume, a.name);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_app_actions() {
        assert_eq!(parse_app("120", &["volume", "40"]).ok(), Some((120, AppAction::Volume(40))));
        assert_eq!(parse_app("7", &["mute"]).ok(), Some((7, AppAction::Mute(Some(true)))));
        assert_eq!(parse_app("7", &["unmute"]).ok(), Some((7, AppAction::Mute(Some(false)))));
        assert_eq!(parse_app("7", &["toggle-mute"]).ok(), Some((7, AppAction::Mute(None))));
    }

    #[test]
    fn rejects_bad_app_commands_before_touching_anything() {
        foo_i18n::set_language("es");
        assert!(matches!(parse_app("firefox", &["mute"]), Err(CliError::Usage(_))));
        assert!(matches!(parse_app("7", &["volume", "151"]), Err(CliError::System(SystemError::Invalid(_)))));
        assert!(matches!(parse_app("7", &["volume", "-1"]), Err(CliError::System(_))));
        assert!(matches!(parse_app("7", &["volume"]), Err(CliError::Usage(_))));
        assert!(matches!(parse_app("7", &["louder"]), Err(CliError::Usage(_))));
        assert!(matches!(command(&["audio", "app", "x", "mute"], false), Some(Err(CliError::Usage(_)))));
        assert!(matches!(command(&["audio", "nope"], false), Some(Err(CliError::Usage(_)))));
        assert!(command(&["volume"], false).is_none());
    }
}
