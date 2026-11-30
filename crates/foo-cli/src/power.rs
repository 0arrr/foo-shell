//! `foo power`: apagar, reiniciar, suspender y cerrar sesión, y la ventana que los ofrece (docs/power.md).
//!
//! Nada de esto es de un compositor: apagar, reiniciar y suspender son de `systemd` (`systemctl`), y cerrar
//! la sesión es de `logind` (`loginctl`), así que sirve igual en niri y en Hyprland. La ventana
//! (`foo power menu`) la dibuja la UI; `food` solo le reenvía el pedido.

use std::process::Command;

use foo_i18n::t;
use foo_system::Error as SystemError;
use serde_json::json;

use crate::{fud_request, print_json, CliError};

/// Las acciones, con lo que hace cada una en systemd o logind.
const ACTIONS: [(&str, &str); 4] =
    [("off", "poweroff"), ("reboot", "reboot"), ("suspend", "suspend"), ("logout", "terminate-session")];

/// Comandos `foo power ...`. `None` si `words` no es uno de ellos.
pub fn command(words: &[&str], json: bool) -> Option<Result<(), CliError>> {
    let ["power", rest @ ..] = words else { return None };
    Some(run(rest, json))
}

fn run(args: &[&str], json: bool) -> Result<(), CliError> {
    match args {
        [] | ["menu"] => menu("toggle", json),
        ["menu", a @ ("open" | "close" | "toggle")] => menu(a, json),
        [action] if ACTIONS.iter().any(|(name, _)| name == action) => perform(action, json),
        _ => Err(CliError::Usage(t!("cli-power-usage"))),
    }
}

fn menu(action: &str, json: bool) -> Result<(), CliError> {
    fud_request(&json!({ "request": "power_menu", "action": action })).map(|_| {
        if json {
            println!("{}", json!({ "ok": true }));
        }
    })
}

/// El programa y los argumentos de una acción. `session` es `$XDG_SESSION_ID` y `user` es `$USER`: cerrar la
/// sesión termina la sesión actual (o, si no se sabe cuál es, todas las del usuario).
fn argv(action: &str, session: Option<&str>, user: Option<&str>) -> Option<Vec<String>> {
    let strings = |list: &[&str]| list.iter().map(|s| s.to_string()).collect::<Vec<_>>();
    Some(match action {
        "off" => strings(&["systemctl", "poweroff"]),
        "reboot" => strings(&["systemctl", "reboot"]),
        "suspend" => strings(&["systemctl", "suspend"]),
        "logout" => match (session.filter(|s| !s.is_empty()), user.filter(|u| !u.is_empty())) {
            (Some(session), _) => strings(&["loginctl", "terminate-session", session]),
            (None, Some(user)) => strings(&["loginctl", "terminate-user", user]),
            (None, None) => return None,
        },
        _ => return None,
    })
}

fn perform(action: &str, json: bool) -> Result<(), CliError> {
    let session = std::env::var("XDG_SESSION_ID").ok();
    let user = std::env::var("USER").ok();
    let argv = argv(action, session.as_deref(), user.as_deref())
        .ok_or_else(|| CliError::System(SystemError::Unavailable(t!("cli-power-no-session"))))?;
    let status = Command::new(&argv[0]).args(&argv[1..]).status().map_err(|e| {
        let (program, error) = (argv[0].as_str(), e.to_string());
        let message = t!("cli-power-run-failed", program = program, error = error);
        CliError::System(SystemError::Unavailable(message))
    })?;
    if !status.success() {
        let command = argv.join(" ");
        let message = match status.code() {
            Some(code) => t!("cli-power-command-failed", command = command, code = code.to_string()),
            None => t!("cli-power-command-killed", command = command),
        };
        return Err(CliError::System(SystemError::Failed(message)));
    }
    if json {
        return print_json(&json!({ "ok": true, "action": action }));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_action_maps_to_its_systemd_or_logind_command() {
        assert_eq!(argv("off", None, None).unwrap(), ["systemctl", "poweroff"]);
        assert_eq!(argv("reboot", None, None).unwrap(), ["systemctl", "reboot"]);
        assert_eq!(argv("suspend", None, None).unwrap(), ["systemctl", "suspend"]);
        assert_eq!(argv("logout", Some("3"), Some("ana")).unwrap(), ["loginctl", "terminate-session", "3"]);
        assert_eq!(argv("logout", Some(""), Some("ana")).unwrap(), ["loginctl", "terminate-user", "ana"]);
        assert_eq!(argv("logout", None, None), None);
        assert_eq!(argv("hibernate", None, None), None);
    }

    #[test]
    fn the_command_parses_its_words_and_rejects_the_rest() {
        assert!(command(&["wallpaper"], false).is_none());
        assert!(matches!(command(&["power", "explotar"], false), Some(Err(CliError::Usage(_)))));
        assert!(matches!(command(&["power", "menu", "abrir"], false), Some(Err(CliError::Usage(_)))));
        assert!(matches!(command(&["power", "off", "ya"], false), Some(Err(CliError::Usage(_)))));
    }
}
