//! `foo power profile`: el perfil de energía (ahorro, equilibrado, rendimiento), con `powerprofilesctl`
//! (ver `foo_system::power_profile` y docs/power.md).

use foo_i18n::t;
use foo_system::power_profile;
use serde_json::json;

use crate::{print_json, CliError};

/// Comandos `foo power profile ...`. `None` si `words` no es uno de ellos.
pub fn command(words: &[&str], json: bool) -> Option<Result<(), CliError>> {
    let ["power", "profile", rest @ ..] = words else { return None };
    Some(match rest {
        [] => show(json),
        ["set", profile] => set(profile, json),
        _ => Err(CliError::Usage(t!("cli-power-profile-usage"))),
    })
}

fn show(json: bool) -> Result<(), CliError> {
    let state = power_profile::read();
    if json {
        return print_json(&state);
    }
    if !state.available {
        println!("{}", t!("cli-power-profile-unavailable"));
        return Ok(());
    }
    for profile in &state.profiles {
        let mark = if state.current.as_deref() == Some(profile.as_str()) { '*' } else { ' ' };
        println!("{mark} {profile}");
    }
    Ok(())
}

fn set(profile: &str, json: bool) -> Result<(), CliError> {
    power_profile::set(profile)?;
    if json {
        return print_json(&json!({ "ok": true, "profile": profile }));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_command_parses_its_words_and_rejects_the_rest() {
        assert!(command(&["power", "menu"], false).is_none(), "el resto de `foo power` sigue en power.rs");
        assert!(command(&["power"], false).is_none());
        assert!(matches!(command(&["power", "profile", "turbo"], false), Some(Err(CliError::Usage(_)))));
        assert!(matches!(command(&["power", "profile", "set"], false), Some(Err(CliError::Usage(_)))));
        // Un perfil que no existe se rechaza antes de llamar a nada.
        assert!(matches!(
            command(&["power", "profile", "set", "turbo"], false),
            Some(Err(CliError::System(foo_system::Error::Invalid(_))))
        ));
    }
}
