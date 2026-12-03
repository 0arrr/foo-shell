//! `foo lock`: la pantalla de bloqueo de foo (docs/lock.md).
//!
//! - `foo lock`: bloquea ya. `food` se lo reenvía a la UI, que pone la pantalla de bloqueo con el
//!   protocolo de bloqueo de sesión de Wayland (`ext-session-lock-v1`).
//! - `foo lock status [--json]`: si está puesta (lo avisa la UI a `food`).
//!
//! `foo power lock` sigue pidiéndoselo a logind (`loginctl lock-session`), que avisa a `food` y termina en
//! lo mismo; sirve también con otro bloqueador.

use foo_i18n::t;
use serde_json::json;

use crate::{food_request, print_json, CliError};

/// Comandos `foo lock ...`. `None` si `words` no es uno de ellos.
pub fn command(words: &[&str], json: bool) -> Option<Result<(), CliError>> {
    let ["lock", rest @ ..] = words else { return None };
    Some(run(rest, json))
}

fn run(args: &[&str], json: bool) -> Result<(), CliError> {
    match args {
        [] | ["now"] => {
            food_request(&json!({ "request": "lock" }))?;
            if json {
                return print_json(&json!({ "ok": true }));
            }
            Ok(())
        }
        ["status"] => {
            let reply = food_request(&json!({ "request": "lock_state" }))?;
            let locked = reply["ok"]["locked"].as_bool().unwrap_or(false);
            if json {
                return print_json(&json!({ "locked": locked }));
            }
            println!(
                "{}",
                if locked { t!("cli-lock-status-locked") } else { t!("cli-lock-status-unlocked") }
            );
            Ok(())
        }
        _ => Err(CliError::Usage(t!("cli-lock-usage"))),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_command_parses_its_words() {
        assert!(command(&["locker"], false).is_none());
        assert!(matches!(command(&["lock", "explotar"], false), Some(Err(CliError::Usage(_)))));
    }
}
