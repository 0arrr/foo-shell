//! Los atajos de ventanas y de edición de foo (docs/keybindings.md):
//!
//! - `foo window cycle`: la ventana con foco pasa al modo siguiente, en mosaico → flotante →
//!   pantalla completa → en mosaico (`Mod+T`).
//! - `foo browser`: abre el navegador por defecto (`Mod+Ctrl+F`).
//! - `foo edit copy|paste|cut`: copiar, pegar o cortar en la ventana con foco (`Mod+C/V/X`).
//! - `foo launch <aplicación> --beside`: la lanza y la deja al lado de la ventana con foco, las dos
//!   con la mitad del ancho (lo usa el lanzador abierto con `Ctrl+Mod+Space`).

use std::collections::HashSet;
use std::time::{Duration, Instant};

use foo_apps::edit::{self, EditKey};
use foo_apps::{desktop, history, launch, Sources};
use foo_compositor::connect;
use foo_i18n::t;
use serde_json::json;

use crate::CliError;

/// Cuánto se espera a que aparezca la ventana de una aplicación lanzada con `--beside`.
const BESIDE_TIMEOUT: Duration = Duration::from_secs(10);

/// Estos comandos. `None` si `words` no es uno de ellos.
pub fn command(words: &[&str], json: bool) -> Option<Result<(), CliError>> {
    Some(match words {
        ["window", "cycle"] => cycle(json),
        ["window", ..] => Err(CliError::Usage(t!("cli-window-usage"))),
        ["browser"] => browser(json),
        ["browser", ..] => Err(CliError::Usage(t!("cli-browser-usage"))),
        ["edit", name] => match EditKey::from_name(name) {
            Some(key) => edit_key(key, json),
            None => Err(CliError::Usage(t!("cli-edit-usage"))),
        },
        ["edit", ..] => Err(CliError::Usage(t!("cli-edit-usage"))),
        ["launch", target, "--beside"] => launch_beside(target, json),
        _ => return None,
    })
}

fn cycle(json: bool) -> Result<(), CliError> {
    let mode = connect()?.cycle_window_mode()?;
    if json {
        println!("{}", json!({ "ok": true, "mode": mode }));
    }
    Ok(())
}

fn browser(json: bool) -> Result<(), CliError> {
    let id = launch::default_browser().ok_or_else(|| CliError::Usage(t!("cli-browser-none")))?;
    let sources = Sources::from_env();
    let apps = desktop::load(&sources);
    let app = foo_apps::find(&apps, &id)?;
    let pid = launch::spawn(app, None, &sources.path)?;
    if json {
        println!("{}", json!({ "ok": true, "id": app.id, "pid": pid }));
    }
    Ok(())
}

fn edit_key(key: EditKey, json: bool) -> Result<(), CliError> {
    // Sin compositor (o sin ventana con foco) se manda como a cualquier aplicación.
    let terminal = connect()
        .ok()
        .and_then(|c| c.windows().ok())
        .and_then(|windows| windows.into_iter().find(|w| w.focused))
        .and_then(|w| w.app_id)
        .is_some_and(|id| edit::is_terminal(&id));
    edit::send(key, terminal, &Sources::from_env().path)?;
    if json {
        println!("{}", json!({ "ok": true, "terminal": terminal }));
    }
    Ok(())
}

fn launch_beside(target: &str, json: bool) -> Result<(), CliError> {
    let compositor = connect()?;
    let before = compositor.windows()?;
    let beside = before.iter().find(|w| w.focused).map(|w| w.id);
    let known: HashSet<u64> = before.iter().map(|w| w.id).collect();

    let sources = Sources::from_env();
    let apps = desktop::load(&sources);
    let app = foo_apps::find(&apps, target)?;
    let terminal = foo_config::load().ok().map(|c| c.launcher.terminal).filter(|t| !t.is_empty());
    let pid = launch::spawn(app, terminal.as_deref(), &sources.path)?;
    // El historial es una comodidad: si no se puede guardar, no es un error.
    let _ = history::record_launch(&app.id);

    // Sin ventana con foco no hay al lado de qué ponerla: queda como la abra el compositor.
    let mut placed = None;
    if let Some(beside) = beside {
        let deadline = Instant::now() + BESIDE_TIMEOUT;
        while placed.is_none() && Instant::now() < deadline {
            std::thread::sleep(Duration::from_millis(100));
            let windows = compositor.windows()?;
            if let Some(new) = windows.iter().find(|w| !known.contains(&w.id)) {
                compositor.place_beside(beside, new.id)?;
                placed = Some(new.id);
            }
        }
    }
    if json {
        println!("{}", json!({ "ok": true, "id": app.id, "pid": pid, "window": placed }));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn takes_only_its_words() {
        assert!(command(&["windows"], false).is_none());
        assert!(command(&["launch", "firefox"], false).is_none());
        assert!(matches!(command(&["window", "spin"], false), Some(Err(CliError::Usage(_)))));
        assert!(matches!(command(&["edit", "delete"], false), Some(Err(CliError::Usage(_)))));
        assert!(matches!(command(&["browser", "now"], false), Some(Err(CliError::Usage(_)))));
    }
}
