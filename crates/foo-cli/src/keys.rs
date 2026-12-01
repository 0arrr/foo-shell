//! `foo keys`: los atajos de foo que tiene el compositor (ver `foo_compositor::keys`), para la página de
//! atajos de Ajustes. Solo lee: el archivo de niri o `hyprctl binds -j`.

use foo_compositor::keys;
use foo_i18n::t;

use crate::{print_json, CliError};

/// `foo keys`. `None` si `words` no es este comando.
pub fn command(words: &[&str], json: bool) -> Option<Result<(), CliError>> {
    match words {
        ["keys"] => Some(show(json)),
        ["keys", ..] => Some(Err(CliError::Usage(t!("cli-keys-usage")))),
        _ => None,
    }
}

fn show(json: bool) -> Result<(), CliError> {
    let binds = keys::read();
    if json {
        return print_json(&binds);
    }
    if binds.is_empty() {
        println!("{}", t!("cli-keys-none"));
    }
    for bind in &binds {
        println!("{:<28} {}", bind.combo, bind.label);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_command_parses_its_words_and_rejects_the_rest() {
        assert!(command(&["keyboard"], false).is_none());
        assert!(matches!(command(&["keys", "todas"], false), Some(Err(CliError::Usage(_)))));
    }
}
