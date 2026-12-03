//! `foo welcome`: la bienvenida animada del primer inicio de sesión (docs/welcome.md).
//!
//! La UI la muestra sola la primera vez (le pregunta a `foo welcome check`); acá están el comando para
//! abrirla a mano y la marca que dice si ya se vio.

use std::path::{Path, PathBuf};

use foo_i18n::t;
use serde_json::json;

use crate::{food_request, print_json, CliError};

/// Comandos `foo welcome ...`. `None` si `words` no es uno de ellos.
pub fn command(words: &[&str], json: bool) -> Option<Result<(), CliError>> {
    let ["welcome", rest @ ..] = words else { return None };
    Some(run(rest, json, &marker()))
}

/// El archivo que dice que la bienvenida ya se mostró (`welcome.done` en la carpeta de estado de foo).
fn marker() -> PathBuf {
    foo_apps::history::path().with_file_name("welcome.done")
}

fn run(args: &[&str], json: bool, marker: &Path) -> Result<(), CliError> {
    match args {
        [] => send("open", json),
        [a @ ("open" | "close" | "toggle")] => send(a, json),
        ["check"] => {
            let first = first_run(marker)?;
            if json {
                return print_json(&json!({ "first_run": first }));
            }
            println!("{}", if first { "first-run" } else { "seen" });
            Ok(())
        }
        ["reset"] => {
            match std::fs::remove_file(marker) {
                Ok(()) => {}
                // Si no estaba la marca, ya está como se pedía.
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
                Err(e) => {
                    return Err(file_error(marker, &e, |path, error| {
                        t!("cli-file-remove-failed", path = path, error = error)
                    }))
                }
            }
            if json {
                return print_json(&json!({ "ok": true }));
            }
            println!("{}", t!("cli-welcome-reset-done"));
            Ok(())
        }
        _ => Err(CliError::Usage(t!("cli-welcome-usage"))),
    }
}

fn send(action: &str, json: bool) -> Result<(), CliError> {
    food_request(&json!({ "request": "welcome", "action": action })).map(|_| {
        if json {
            println!("{}", json!({ "ok": true }));
        }
    })
}

/// Un error con un archivo: `message` arma el texto con la ruta y el error.
fn file_error(path: &Path, error: &std::io::Error, message: impl Fn(String, String) -> String) -> CliError {
    CliError::Usage(message(path.display().to_string(), error.to_string()))
}

/// ¿Es la primera vez? Si lo es, deja la marca (así no se repite aunque la sesión se cierre a mitad).
fn first_run(marker: &Path) -> Result<bool, CliError> {
    if marker.exists() {
        return Ok(false);
    }
    if let Some(dir) = marker.parent() {
        std::fs::create_dir_all(dir).map_err(|e| {
            file_error(dir, &e, |path, error| t!("cli-dir-create-failed", path = path, error = error))
        })?;
    }
    std::fs::write(marker, "").map_err(|e| {
        file_error(marker, &e, |path, error| t!("cli-file-write-failed", path = path, error = error))
    })?;
    Ok(true)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_marker(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("foo-welcome-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        dir.join("state").join("welcome.done")
    }

    #[test]
    fn it_is_the_first_run_only_once_until_reset() {
        let m = temp_marker("once");
        assert!(matches!(first_run(&m), Ok(true)));
        assert!(matches!(first_run(&m), Ok(false)));
        assert!(run(&["reset"], false, &m).is_ok());
        assert!(matches!(first_run(&m), Ok(true)));
        let _ = std::fs::remove_dir_all(m.parent().unwrap().parent().unwrap());
    }

    #[test]
    fn reset_without_a_marker_is_not_an_error() {
        let m = temp_marker("reset");
        assert!(run(&["reset"], false, &m).is_ok());
    }

    #[test]
    fn unknown_arguments_are_a_usage_error() {
        let m = temp_marker("usage");
        assert!(matches!(run(&["wat"], false, &m), Err(CliError::Usage(_))));
        assert!(command(&["settings"], false).is_none());
    }
}
