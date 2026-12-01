//! El dock (artboard «Dock, capturas y bloqueo»): junta las aplicaciones fijadas (`dock.pinned`) y las
//! ventanas abiertas en una lista de íconos, en el orden en que se dibujan.
//!
//! - Primero las fijadas, en el orden de la configuración (estén abiertas o no).
//! - Después, si `running` (`dock.running`), las abiertas que no están fijadas, en el orden en que se
//!   abrió su primera ventana (el id de ventana más chico).
//!
//! Una ventana se asocia a una aplicación por su `app_id` (ver [`app_for`]). Lo usa `food` (pedido
//! `dock`) y, a través de él, `foo dock` y la UI (shell/dock/). Decisión: docs/adr/0018-dock-screenshots-lock.md.

use serde::{Deserialize, Serialize};

use crate::desktop::App;

/// Una ventana abierta, lo que el dock necesita de ella.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DockWindow {
    pub id: u64,
    pub app_id: String,
    pub focused: bool,
}

/// Un ícono del dock. La forma JSON es un contrato (`foo dock --json`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DockItem {
    /// El id del `.desktop` (`org.mozilla.firefox.desktop`) o, si la ventana no tiene uno, su `app_id`.
    pub id: String,
    /// El nombre para personas (`Name=` del `.desktop`, o el id sin `.desktop`).
    pub name: String,
    /// Nombre de ícono del tema o ruta absoluta (`Icon=`), o el `app_id` en minúsculas si no hay `.desktop`.
    pub icon: Option<String>,
    /// Está en `dock.pinned`.
    pub pinned: bool,
    /// Se puede lanzar (tiene un `.desktop`): un clic sin ventanas abiertas la abre.
    pub launchable: bool,
    /// Las ventanas abiertas de la aplicación, en orden de id.
    pub windows: Vec<u64>,
    /// Una de sus ventanas es la enfocada.
    pub focused: bool,
}

/// Sin `.desktop` al final.
fn bare(id: &str) -> &str {
    id.strip_suffix(".desktop").unwrap_or(id)
}

/// La aplicación de una ventana por su `app_id`, sin distinguir mayúsculas: el id del `.desktop`
/// (`firefox`), su última parte (`org.mozilla.firefox` → `firefox`), el nombre (`Firefox`) o el programa
/// de `Exec=` (`/usr/bin/code` → `code`). En ese orden de preferencia.
pub fn app_for<'a>(apps: &'a [App], app_id: &str) -> Option<&'a App> {
    if app_id.is_empty() {
        return None;
    }
    let want = app_id.to_lowercase();
    let last = |s: &str| s.rsplit('.').next().unwrap_or(s).to_lowercase();
    let program = |app: &App| {
        crate::exec::command(app)
            .and_then(|argv| argv.first().map(|p| p.rsplit('/').next().unwrap_or(p).to_lowercase()))
    };
    let tests: [&dyn Fn(&App) -> bool; 4] = [
        &|a| bare(&a.id).to_lowercase() == want,
        &|a| last(bare(&a.id)) == want || last(bare(&a.id)) == last(&want),
        &|a| a.name.to_lowercase() == want,
        &|a| program(a).as_deref() == Some(want.as_str()),
    ];
    tests.iter().find_map(|test| apps.iter().find(|a| test(a)))
}

/// Arma la lista del dock.
pub fn items(apps: &[App], pinned: &[String], windows: &[DockWindow], running: bool) -> Vec<DockItem> {
    let mut out: Vec<DockItem> = Vec::new();
    for id in pinned {
        if out.iter().any(|i| bare(&i.id) == bare(id)) {
            continue;
        }
        let app = apps.iter().find(|a| bare(&a.id) == bare(id));
        out.push(DockItem {
            id: app.map(|a| a.id.clone()).unwrap_or_else(|| id.clone()),
            name: app.map(|a| a.name.clone()).unwrap_or_else(|| bare(id).to_string()),
            icon: app.and_then(|a| a.icon.clone()),
            pinned: true,
            launchable: app.is_some(),
            windows: Vec::new(),
            focused: false,
        });
    }

    let mut sorted: Vec<&DockWindow> = windows.iter().collect();
    sorted.sort_by_key(|w| w.id);
    for window in sorted {
        let app = app_for(apps, &window.app_id);
        let key = app.map(|a| bare(&a.id).to_string()).unwrap_or_else(|| window.app_id.clone());
        let slot = out.iter().position(|i| bare(&i.id) == key || (app.is_none() && i.id == window.app_id));
        let index = match slot {
            Some(index) => index,
            None if !running => continue,
            None => {
                out.push(DockItem {
                    id: app.map(|a| a.id.clone()).unwrap_or_else(|| window.app_id.clone()),
                    name: app.map(|a| a.name.clone()).unwrap_or_else(|| window.app_id.clone()),
                    icon: app
                        .and_then(|a| a.icon.clone())
                        .or_else(|| (!window.app_id.is_empty()).then(|| window.app_id.to_lowercase())),
                    pinned: false,
                    launchable: app.is_some(),
                    windows: Vec::new(),
                    focused: false,
                });
                out.len() - 1
            }
        };
        out[index].windows.push(window.id);
        out[index].focused |= window.focused;
    }
    // Una ventana sin `app_id` no tiene ícono ni nombre: no va al dock.
    out.retain(|i| !i.id.is_empty());
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn app(id: &str, name: &str, exec: &str) -> App {
        App {
            id: id.into(),
            name: name.into(),
            icon: Some(bare(id).to_lowercase()),
            exec: exec.into(),
            ..App::default()
        }
    }

    fn apps() -> Vec<App> {
        vec![
            app("org.mozilla.firefox.desktop", "Firefox", "firefox %u"),
            app("org.gnome.Nautilus.desktop", "Archivos", "nautilus --new-window"),
            app("kitty.desktop", "kitty", "kitty"),
            app("code-oss.desktop", "Code - OSS", "/usr/bin/code-oss %F"),
            app("spotify.desktop", "Spotify", "spotify --uri=%u"),
        ]
    }

    fn win(id: u64, app_id: &str, focused: bool) -> DockWindow {
        DockWindow { id, app_id: app_id.into(), focused }
    }

    #[test]
    fn windows_find_their_app_by_id_last_part_name_or_program() {
        let apps = apps();
        assert_eq!(app_for(&apps, "kitty").unwrap().id, "kitty.desktop");
        assert_eq!(app_for(&apps, "org.mozilla.firefox").unwrap().id, "org.mozilla.firefox.desktop");
        assert_eq!(app_for(&apps, "firefox").unwrap().id, "org.mozilla.firefox.desktop");
        assert_eq!(app_for(&apps, "Spotify").unwrap().id, "spotify.desktop");
        assert_eq!(app_for(&apps, "code-oss").unwrap().id, "code-oss.desktop");
        assert_eq!(app_for(&apps, "nautilus").unwrap().id, "org.gnome.Nautilus.desktop");
        assert!(app_for(&apps, "").is_none() && app_for(&apps, "gimp").is_none());
    }

    #[test]
    fn pinned_first_then_running_in_opening_order() {
        let pinned = vec!["org.mozilla.firefox.desktop".into(), "kitty".into(), "spotify.desktop".into()];
        let windows = [
            win(9, "code-oss", true),
            win(3, "kitty", false),
            win(4, "kitty", false),
            win(7, "firefox", false),
        ];
        let got = items(&apps(), &pinned, &windows, true);
        let ids: Vec<&str> = got.iter().map(|i| i.id.as_str()).collect();
        assert_eq!(
            ids,
            ["org.mozilla.firefox.desktop", "kitty.desktop", "spotify.desktop", "code-oss.desktop"]
        );
        assert_eq!(got[1].windows, [3, 4]);
        assert!(got[2].windows.is_empty() && got[2].pinned && got[2].launchable);
        assert!(got[3].focused && !got[3].pinned);
        assert_eq!(got[0].name, "Firefox");
    }

    #[test]
    fn without_running_only_the_pinned_ones_show_with_their_windows() {
        let pinned = vec!["kitty.desktop".into()];
        let got = items(&apps(), &pinned, &[win(1, "kitty", true), win(2, "code-oss", false)], false);
        assert_eq!(got.len(), 1);
        assert_eq!(got[0].windows, [1]);
        assert!(got[0].focused);
    }

    #[test]
    fn unknown_apps_keep_their_app_id_and_pinned_duplicates_collapse() {
        let pinned = vec!["gone.desktop".into(), "gone".into()];
        let got = items(&apps(), &pinned, &[win(5, "Gimp", false), win(6, "", false)], true);
        assert_eq!(got.len(), 2);
        assert_eq!(
            (got[0].id.as_str(), got[0].name.as_str(), got[0].launchable),
            ("gone.desktop", "gone", false)
        );
        assert_eq!((got[1].id.as_str(), got[1].icon.as_deref()), ("Gimp", Some("gimp")));
        assert_eq!(got[1].windows, [5]);
    }
}
