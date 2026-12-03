//! `foo dock`: el dock del diseño (docs/dock.md).
//!
//! - `foo dock [--json]`: los íconos del dock como los dibuja la UI (fijadas y abiertas), que arma `food`.
//! - `foo dock pin <app>` / `foo dock unpin <app>`: fija o saca una aplicación (`dock.pinned`); `<app>`
//!   es el id del `.desktop` (`firefox` o `firefox.desktop`) o su nombre.

use foo_apps::dock::DockItem;
use foo_apps::{desktop, Sources};
use foo_i18n::t;
use serde_json::json;

use crate::{food_request, print_json, CliError};

/// Comandos `foo dock ...`. `None` si `words` no es uno de ellos.
pub fn command(words: &[&str], json: bool) -> Option<Result<(), CliError>> {
    let ["dock", rest @ ..] = words else { return None };
    Some(run(rest, json))
}

fn run(args: &[&str], json: bool) -> Result<(), CliError> {
    match args {
        [] | ["list"] => list(json),
        ["pin", target] => change(target, true, json),
        ["unpin", target] => change(target, false, json),
        _ => Err(CliError::Usage(t!("cli-dock-usage"))),
    }
}

fn list(json: bool) -> Result<(), CliError> {
    let reply = food_request(&json!({ "request": "dock" }))?;
    let items: Vec<DockItem> = serde_json::from_value(reply["ok"].clone()).unwrap_or_default();
    if json {
        return print_json(&items);
    }
    for item in items {
        let pin = if item.pinned { "*" } else { " " };
        let windows =
            if item.windows.is_empty() { String::new() } else { format!("  ({})", item.windows.len()) };
        println!("{pin} {:<30} {}{windows}", item.name, item.id.strip_suffix(".desktop").unwrap_or(&item.id));
    }
    Ok(())
}

fn bare(id: &str) -> &str {
    id.strip_suffix(".desktop").unwrap_or(id)
}

/// La lista nueva de fijadas: `id` al final (si no estaba) o sin él.
fn pinned_after(pinned: &[String], id: &str, pin: bool) -> Vec<String> {
    let mut out: Vec<String> = pinned.iter().filter(|p| bare(p) != bare(id)).cloned().collect();
    if pin {
        // Si ya estaba, queda donde estaba.
        match pinned.iter().position(|p| bare(p) == bare(id)) {
            Some(index) => out.insert(index, pinned[index].clone()),
            None => out.push(id.to_string()),
        }
    }
    out
}

fn change(target: &str, pin: bool, json: bool) -> Result<(), CliError> {
    let apps = desktop::load(&Sources::from_env());
    // Para sacar alcanza el id escrito tal cual, aunque la aplicación ya no esté instalada.
    let id = match foo_apps::find(&apps, target) {
        Ok(app) => app.id.clone(),
        Err(_) if !pin => target.to_string(),
        Err(e) => return Err(e.into()),
    };
    let config = foo_config::modify_in(&foo_config::path(), |c| {
        c.dock.pinned = pinned_after(&c.dock.pinned, &id, pin);
    })?;
    if json {
        return print_json(&json!({ "ok": true, "pinned": config.dock.pinned }));
    }
    println!("{}", if pin { t!("cli-dock-pinned", app = id) } else { t!("cli-dock-unpinned", app = id) });
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pinning_keeps_the_order_and_has_no_duplicates() {
        let pinned = vec!["firefox.desktop".to_string(), "kitty.desktop".to_string()];
        assert_eq!(
            pinned_after(&pinned, "code.desktop", true),
            ["firefox.desktop", "kitty.desktop", "code.desktop"]
        );
        assert_eq!(pinned_after(&pinned, "firefox", true), ["firefox.desktop", "kitty.desktop"]);
        assert_eq!(pinned_after(&pinned, "firefox", false), ["kitty.desktop"]);
        assert_eq!(pinned_after(&pinned, "nada", false), pinned);
    }

    #[test]
    fn the_command_parses_its_words() {
        assert!(command(&["docker"], false).is_none());
        assert!(matches!(command(&["dock", "pin"], false), Some(Err(CliError::Usage(_)))));
        assert!(matches!(command(&["dock", "explotar", "x"], false), Some(Err(CliError::Usage(_)))));
    }
}
