//! `foo power`: bloquear, suspender, hibernar, cerrar sesión, reiniciar y apagar, y la ventana que los
//! ofrece (docs/power.md).
//!
//! Nada de esto es de un compositor: suspender, hibernar, reiniciar y apagar son de `systemd`
//! (`systemctl`), y bloquear y cerrar la sesión son de `logind` (`loginctl`), así que sirve igual en niri
//! y en Hyprland. La ventana (`foo power menu`) la dibuja la UI; `food` solo le reenvía el pedido.
//! `foo power info` le da a la ventana lo que muestra arriba: usuario, equipo y tiempo encendido.

use std::process::Command;

use foo_i18n::t;
use foo_system::Error as SystemError;
use serde_json::json;

use crate::{food_request, print_json, CliError};

/// Las acciones, en el orden del menú.
const ACTIONS: [&str; 6] = ["lock", "suspend", "hibernate", "logout", "reboot", "off"];

/// Comandos `foo power ...`. `None` si `words` no es uno de ellos.
pub fn command(words: &[&str], json: bool) -> Option<Result<(), CliError>> {
    let ["power", rest @ ..] = words else { return None };
    Some(run(rest, json))
}

fn run(args: &[&str], json: bool) -> Result<(), CliError> {
    match args {
        [] | ["menu"] => menu("toggle", json),
        ["menu", a @ ("open" | "close" | "toggle")] => menu(a, json),
        ["info"] => info(json),
        [action] if ACTIONS.contains(action) => perform(action, json),
        _ => Err(CliError::Usage(t!("cli-power-usage"))),
    }
}

fn menu(action: &str, json: bool) -> Result<(), CliError> {
    food_request(&json!({ "request": "power_menu", "action": action })).map(|_| {
        if json {
            println!("{}", json!({ "ok": true }));
        }
    })
}

/// El programa y los argumentos de una acción. `session` es `$XDG_SESSION_ID` y `user` es `$USER`: cerrar la
/// sesión termina la sesión actual (o, si no se sabe cuál es, todas las del usuario). Bloquear le pide a
/// logind que bloquee la sesión: lo hace el bloqueador que esté escuchando (el de foo, a través de `food`, u otro).
fn argv(action: &str, session: Option<&str>, user: Option<&str>) -> Option<Vec<String>> {
    let strings = |list: &[&str]| list.iter().map(|s| s.to_string()).collect::<Vec<_>>();
    let session = session.filter(|s| !s.is_empty());
    Some(match action {
        "off" => strings(&["systemctl", "poweroff"]),
        "reboot" => strings(&["systemctl", "reboot"]),
        "suspend" => strings(&["systemctl", "suspend"]),
        "hibernate" => strings(&["systemctl", "hibernate"]),
        "lock" => match session {
            Some(session) => strings(&["loginctl", "lock-session", session]),
            None => strings(&["loginctl", "lock-sessions"]),
        },
        "logout" => match (session, user.filter(|u| !u.is_empty())) {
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

/// Lo que muestra la ventana arriba: `usuario@equipo · encendido hace 3 h 12 min`, y si se puede
/// hibernar (`null` si logind no contesta).
fn info(json: bool) -> Result<(), CliError> {
    // `$USER`, o `$LOGNAME`, o lo que diga `id` (un entorno sin variables, como el de las pruebas).
    let user = ["USER", "LOGNAME"]
        .iter()
        .find_map(|v| std::env::var(v).ok().filter(|u| !u.is_empty()))
        .or_else(|| {
            let out = Command::new("id").arg("-un").output().ok()?;
            Some(String::from_utf8_lossy(&out.stdout).trim().to_string()).filter(|u| !u.is_empty())
        })
        .unwrap_or_default();
    let host = std::fs::read_to_string("/proc/sys/kernel/hostname")
        .or_else(|_| std::fs::read_to_string("/etc/hostname"))
        .map(|h| h.trim().to_string())
        .unwrap_or_default();
    let uptime = std::fs::read_to_string("/proc/uptime").ok().and_then(|t| parse_uptime(&t)).unwrap_or(0);
    let can_hibernate = Command::new("busctl")
        .args(["--system", "call", "org.freedesktop.login1", "/org/freedesktop/login1"])
        .args(["org.freedesktop.login1.Manager", "CanHibernate"])
        .output()
        .ok()
        .filter(|o| o.status.success())
        .and_then(|o| parse_can(&String::from_utf8_lossy(&o.stdout)));
    if json {
        return print_json(&json!({
            "user": user,
            "host": host,
            "uptime_seconds": uptime,
            "can_hibernate": can_hibernate,
        }));
    }
    println!("{}", t!("cli-power-info", user = user, host = host, uptime = uptime_text(uptime)));
    if can_hibernate == Some(false) {
        println!("{}", t!("cli-power-no-hibernate"));
    }
    Ok(())
}

/// Los segundos encendido, de `/proc/uptime` (`12345.67 54321.00`).
fn parse_uptime(text: &str) -> Option<u64> {
    text.split_whitespace().next()?.parse::<f64>().ok().map(|s| s as u64)
}

/// La respuesta de `CanHibernate` (`s "yes"`): sí solo con `yes`.
fn parse_can(text: &str) -> Option<bool> {
    let value = text.trim().strip_prefix("s ")?.trim_matches('"');
    Some(value == "yes")
}

/// `3 h 12 min`, `45 min` o `2 d 5 h`.
fn uptime_text(seconds: u64) -> String {
    let (days, hours, minutes) = (seconds / 86_400, seconds % 86_400 / 3600, seconds % 3600 / 60);
    if days > 0 {
        t!("cli-power-uptime-days", days = days, hours = hours)
    } else if hours > 0 {
        t!("cli-power-uptime-hours", hours = hours, minutes = minutes)
    } else {
        t!("cli-power-uptime-minutes", minutes = minutes)
    }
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
        assert_eq!(argv("hibernate", None, None).unwrap(), ["systemctl", "hibernate"]);
        assert_eq!(argv("lock", Some("3"), None).unwrap(), ["loginctl", "lock-session", "3"]);
        assert_eq!(argv("lock", None, None).unwrap(), ["loginctl", "lock-sessions"]);
        assert_eq!(argv("explotar", None, None), None);
    }

    #[test]
    fn the_info_reads_uptime_and_logind_answers() {
        assert_eq!(parse_uptime("11520.42 40000.00\n"), Some(11520));
        assert_eq!(parse_uptime(""), None);
        assert_eq!(parse_can("s \"yes\"\n"), Some(true));
        assert_eq!(parse_can("s \"na\""), Some(false));
        assert_eq!(parse_can("s \"challenge\""), Some(false));
        assert_eq!(parse_can("basura"), None);
        foo_i18n::set_language("es");
        assert_eq!(uptime_text(11_520), "3 h 12 min");
        assert_eq!(uptime_text(45 * 60 + 30), "45 min");
        assert_eq!(uptime_text(2 * 86_400 + 5 * 3600), "2 d 5 h");
    }

    #[test]
    fn the_command_parses_its_words_and_rejects_the_rest() {
        assert!(command(&["wallpaper"], false).is_none());
        assert!(matches!(command(&["power", "explotar"], false), Some(Err(CliError::Usage(_)))));
        assert!(matches!(command(&["power", "menu", "abrir"], false), Some(Err(CliError::Usage(_)))));
        assert!(matches!(command(&["power", "off", "ya"], false), Some(Err(CliError::Usage(_)))));
    }
}
