//! El pedido `dock`: los íconos del dock (fijadas y abiertas) ya resueltos, con lo que `food` tiene
//! en memoria (las aplicaciones y las ventanas). La forma de cada ícono: [`foo_apps::dock::DockItem`].
//! Lo usan la UI (shell/dock/) y `foo dock`.

use std::sync::Mutex;

use foo_apps::dock::{self, DockWindow};
use foo_apps::App;
use foo_compositor::Snapshot;
use foo_i18n::t;
use serde_json::{json, Value};

pub fn reply(state: &Mutex<Snapshot>, apps: &Mutex<Vec<App>>) -> Value {
    let config = foo_config::load().unwrap_or_default();
    let windows: Vec<DockWindow> = match state.lock() {
        Ok(snapshot) => snapshot
            .windows
            .iter()
            .map(|w| DockWindow {
                id: w.id,
                app_id: w.app_id.clone().unwrap_or_default(),
                focused: w.focused,
            })
            .collect(),
        Err(_) => return json!({ "error": t!("food-state-unavailable") }),
    };
    match apps.lock() {
        Ok(apps) => json!({ "ok": dock::items(&apps, &config.dock.pinned, &windows, config.dock.running) }),
        Err(_) => json!({ "error": t!("food-state-unavailable") }),
    }
}
