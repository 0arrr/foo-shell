//! `foo clipboard …` y los trabajos de paquetes del lanzador (`foo package remove|status`), del
//! artboard «LauncherInstall» (ADR 0016).
//!
//! - `foo clipboard list [texto] [--limit N]`: el historial de `cliphist` (la pestaña Portapapeles).
//! - `foo clipboard copy <id>`: vuelve a poner esa entrada en el portapapeles.
//! - `foo clipboard delete <id>`: la borra del historial.
//! - `foo package remove [--flatpak] <nombre>`: quita un paquete en segundo plano, con `pkexec`.
//! - `foo package status [--remove] <nombre>`: cómo va la instalación (o la quitada) de un paquete.

use foo_apps::packages::{self, Job};
use foo_apps::{clipboard, Error as AppsError, Sources};
use foo_i18n::t;
use serde_json::json;

use crate::{print_json, CliError};

/// `None` si `words` no es uno de estos comandos.
pub fn command(words: &[&str], json: bool) -> Option<Result<(), CliError>> {
    Some(match words {
        ["clipboard", "list", rest @ ..] => list(rest, json),
        ["clipboard", "copy", id] => done(clipboard::copy(id, &Sources::from_env().path), json),
        ["clipboard", "delete", id] => done(clipboard::delete(id, &Sources::from_env().path), json),
        ["clipboard", ..] => Err(CliError::Usage(t!("cli-clipboard-usage"))),
        ["package", "remove", rest @ ..] => remove(rest, json),
        ["package", "status", rest @ ..] => status(rest, json),
        _ => return None,
    })
}

fn done(result: foo_apps::Result<()>, json: bool) -> Result<(), CliError> {
    result?;
    if json {
        println!("{}", json!({ "ok": true }));
    }
    Ok(())
}

fn list(rest: &[&str], json: bool) -> Result<(), CliError> {
    let mut limit = 100usize;
    let mut query = Vec::new();
    let mut args = rest.iter();
    while let Some(arg) = args.next() {
        if *arg == "--limit" {
            match args.next().and_then(|n| n.parse::<usize>().ok()).filter(|n| *n > 0) {
                Some(n) => limit = n,
                None => return Err(CliError::Usage(t!("cli-limit-invalid"))),
            }
        } else {
            query.push(*arg);
        }
    }
    let Some(clips) = clipboard::list(&Sources::from_env().path) else {
        return Err(AppsError::Launch(t!("apps-clipboard-no-cliphist")).into());
    };
    let found = clipboard::filter(clips, &query.join(" "), limit);
    if json {
        return print_json(&found);
    }
    for clip in &found {
        println!("{:>6}  {}", clip.id, clip.preview);
    }
    Ok(())
}

fn remove(rest: &[&str], json: bool) -> Result<(), CliError> {
    let (flatpak, name) = match rest {
        ["--flatpak", name] => (true, *name),
        [name] if !name.starts_with("--") => (false, *name),
        _ => return Err(CliError::Usage(t!("cli-package-remove-usage"))),
    };
    if !packages::valid_name(name) {
        return Err(AppsError::Invalid(t!("cli-package-invalid-name", name = name)).into());
    }
    let origin = packages::resolve_origin(false, flatpak, &Sources::from_env().path)?;
    let log = packages::job_log_path(Job::Remove, name);
    packages::begin_job(&log)
        .map_err(|e| AppsError::Launch(t!("cli-package-job-failed", error = e.to_string())))?;
    let script = packages::remove_background_script(name, origin, &log);
    let pid = foo_apps::launch::run_shell(&script, false, None, &Sources::from_env().path)?;
    if json {
        println!("{}", json!({ "ok": true, "pid": pid, "log": log }));
    }
    Ok(())
}

fn status(rest: &[&str], json: bool) -> Result<(), CliError> {
    let (job, name) = match rest {
        ["--remove", name] => (Job::Remove, *name),
        [name] if !name.starts_with("--") => (Job::Install, *name),
        _ => return Err(CliError::Usage(t!("cli-package-status-usage"))),
    };
    if !packages::valid_name(name) {
        return Err(AppsError::Invalid(t!("cli-package-invalid-name", name = name)).into());
    }
    let status = packages::job_status(job, name);
    if json {
        return print_json(&status);
    }
    // El estado y el avance son para scripts: van tal cual, sin traducir.
    println!("{:?} {}%", status.state, status.progress); // i18n: no
    for line in &status.lines {
        println!("  {line}");
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_its_own_commands_are_taken() {
        assert!(command(&["package", "install", "kitty"], false).is_none());
        assert!(command(&["launcher", "toggle"], false).is_none());
        assert!(matches!(command(&["clipboard"], false), Some(Err(CliError::Usage(_)))));
        assert!(matches!(command(&["package", "remove"], false), Some(Err(CliError::Usage(_)))));
        assert!(matches!(command(&["package", "status", "--x", "y"], false), Some(Err(CliError::Usage(_)))));
        assert!(command(&["package", "status", "no/vale"], false).unwrap().is_err());
    }
}
