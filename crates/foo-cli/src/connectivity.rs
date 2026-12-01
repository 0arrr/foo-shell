//! `foo network airplane|saved|forget` y `foo bluetooth discoverable`: lo de la página «Red» y
//! «Bluetooth» de la configuración que no es el estado ni las conexiones (eso sigue en
//! `system_command`, en main.rs). Decisión: docs/adr/0011-settings-system-backend.md.

use foo_i18n::t;
use foo_system::{airplane, bluetooth, connections, network};
use serde_json::json;

use crate::{print_json, CliError};

/// Comandos de este módulo. `None` si `words` no es uno de ellos.
pub fn command(words: &[&str], json: bool) -> Option<Result<(), CliError>> {
    Some(match words {
        ["network", "airplane", rest @ ..] => airplane_command(rest, json),
        ["network", "saved"] => saved(json),
        ["network", "forget", target] => match connections::forget(target) {
            Ok(network) if json => print_json(&network),
            Ok(_) => Ok(()),
            Err(e) => Err(e.into()),
        },
        ["network", "forget", ..] => Err(CliError::Usage(t!("cli-network-forget-usage"))),
        ["bluetooth", "discoverable", rest @ ..] => discoverable(rest, json),
        _ => return None,
    })
}

/// `on`, `off` o `toggle` (que lee el estado actual con `now`). `None` si no es ninguno.
fn wanted(word: &str, now: impl FnOnce() -> bool) -> Option<bool> {
    match word {
        "on" => Some(true),
        "off" => Some(false),
        "toggle" => Some(!now()),
        _ => None,
    }
}

fn print_state(key: &str, on: bool, json: bool) -> Result<(), CliError> {
    if json {
        println!("{}", json!({ key: on }));
    } else {
        println!("{}", if on { "on" } else { "off" });
    }
    Ok(())
}

fn airplane_command(args: &[&str], json: bool) -> Result<(), CliError> {
    let now = || network::read().airplane;
    match args {
        [] => print_state("airplane", now(), json),
        [word] => {
            let on = wanted(word, now).ok_or_else(|| CliError::Usage(t!("cli-network-airplane-usage")))?;
            airplane::set(on)?;
            print_state("airplane", network::read().airplane, json)
        }
        _ => Err(CliError::Usage(t!("cli-network-airplane-usage"))),
    }
}

fn saved(json: bool) -> Result<(), CliError> {
    let list = connections::saved()?;
    if json {
        return print_json(&list);
    }
    for n in list {
        let auto = if n.autoconnect { " auto" } else { "" };
        println!("{} {:<28} {:<10}{auto}", if n.active { '*' } else { ' ' }, n.name, n.kind);
    }
    Ok(())
}

fn discoverable(args: &[&str], json: bool) -> Result<(), CliError> {
    let now = || bluetooth::read().discoverable;
    match args {
        [] => print_state("discoverable", now(), json),
        [word] => {
            let on =
                wanted(word, now).ok_or_else(|| CliError::Usage(t!("cli-bluetooth-discoverable-usage")))?;
            bluetooth::set_discoverable(on)?;
            print_state("discoverable", on, json)
        }
        _ => Err(CliError::Usage(t!("cli-bluetooth-discoverable-usage"))),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn on_off_and_toggle() {
        let never = || -> bool { panic!("on y off no leen el estado") };
        assert_eq!(wanted("on", never), Some(true));
        assert_eq!(wanted("off", never), Some(false));
        assert_eq!(wanted("toggle", || true), Some(false));
        assert_eq!(wanted("toggle", || false), Some(true));
        assert_eq!(wanted("prendido", never), None);
    }

    #[test]
    fn bad_usage_never_touches_the_system() {
        // Estos caminos fallan antes de llamar a nmcli o a BlueZ para cambiar algo.
        foo_i18n::set_language("es");
        let usage = |words: &[&str]| matches!(command(words, false), Some(Err(CliError::Usage(_))));
        assert!(usage(&["network", "forget"]));
        assert!(usage(&["network", "forget", "a", "b"]));
        assert!(usage(&["network", "airplane", "on", "ya"]));
        assert!(usage(&["network", "airplane", "prendido"]));
        assert!(usage(&["bluetooth", "discoverable", "on", "ya"]));
        assert!(usage(&["bluetooth", "discoverable", "visible"]));
        assert!(command(&["network", "wifi", "list"], false).is_none());
    }
}
