//! `foo launcher terminals`: los terminales que conoce foo y cuáles están instalados, para que la lista
//! «Terminal» de Ajustes ofrezca solo los que hay (ver `foo_apps::launch::terminals`).

use foo_apps::{launch, Sources};
use foo_i18n::t;

use crate::{print_json, CliError};

/// `foo launcher terminals`. `None` si `words` no es este comando.
pub fn command(words: &[&str], json: bool) -> Option<Result<(), CliError>> {
    let ["launcher", "terminals"] = words else { return None };
    let list = launch::terminals(&Sources::from_env().path);
    if json {
        return Some(print_json(&list));
    }
    for terminal in &list {
        let state =
            if terminal.installed { t!("cli-terminals-installed") } else { t!("cli-terminals-missing") };
        println!("{:<16} {:<16} {state}", terminal.id, terminal.name);
    }
    Some(Ok(()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_launcher_terminals_is_taken() {
        assert!(command(&["launcher", "toggle"], false).is_none());
        assert!(command(&["terminal"], false).is_none());
    }
}
