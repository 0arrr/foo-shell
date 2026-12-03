//! Estado de los agentes de IA dentro de `food` (lo que muestran los foodies, ADR 0006).
//!
//! Guarda un [`Registry`] y atiende `agent`, `agent_set` y `agent_clear`. Cuando algo cambia,
//! avisa con `{"event":"agent_changed"}` (sin contenido: la UI pide el estado con
//! `{"request":"agent"}`, igual que con `system_changed`). También avisa cuando un agente quieto se
//! duerme. Protocolo: docs/food-protocol.md.

use std::sync::{Mutex, OnceLock};
use std::thread;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use foo_agent::{Activity, ActivityKind, Registry, Report, State, SESSION_TTL_MS};
use foo_i18n::t;
use serde_json::{json, Value};

/// El aviso que reciben los suscriptores cuando cambia el estado de los agentes.
pub const CHANGED: &str = r#"{"event":"agent_changed"}"#;

/// Cada cuánto se descartan las sesiones que dejaron de dar señales y se mira si alguna se durmió.
const SWEEP_EVERY: Duration = Duration::from_secs(15);

/// El registro de este proceso. Es global para no sumar un parámetro más a todas las
/// funciones que atienden conexiones.
fn registry() -> &'static Mutex<Registry> {
    static REGISTRY: OnceLock<Mutex<Registry>> = OnceLock::new();
    REGISTRY.get_or_init(Mutex::default)
}

fn now_ms() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_millis() as u64).unwrap_or(0)
}

/// Atiende un pedido de agente (`name` es `agent`, `agent_set` o `agent_clear`).
/// `notify` manda una línea a todos los suscriptores.
pub fn handle(name: &str, request: &Value, notify: &dyn Fn(&str)) -> Value {
    handle_with(registry(), name, request, now_ms(), notify)
}

fn handle_with(
    registry: &Mutex<Registry>,
    name: &str,
    request: &Value,
    now_ms: u64,
    notify: &dyn Fn(&str),
) -> Value {
    let Ok(mut registry) = registry.lock() else {
        return json!({ "error": t!("food-state-unavailable") });
    };
    let text = |key: &str| request.get(key).and_then(Value::as_str);

    let changed = match name {
        "agent_set" => {
            let Some(state) = text("state") else {
                return json!({ "error": t!("food-field-missing", field = "state") });
            };
            let state = match state.parse::<State>() {
                Ok(state) => state,
                Err(e) => return json!({ "error": e.to_string() }),
            };
            let activity = match request.get("activity") {
                None | Some(Value::Null) => None,
                Some(a) => {
                    let kind = match a.get("kind").and_then(Value::as_str).map(str::parse::<ActivityKind>) {
                        Some(Ok(kind)) => kind,
                        Some(Err(e)) => return json!({ "error": e.to_string() }),
                        None => return json!({ "error": t!("food-field-missing", field = "activity.kind") }),
                    };
                    Activity::new(kind, a.get("target").and_then(Value::as_str).unwrap_or(""))
                }
            };
            let report =
                Report::new(text("agent").unwrap_or("unknown"), text("session").unwrap_or("default"), state)
                    .activity(activity)
                    .parent(text("parent").map(String::from))
                    .project(text("project").map(String::from))
                    .pids(
                        request
                            .get("pids")
                            .and_then(Value::as_array)
                            .map(|a| {
                                a.iter()
                                    .filter_map(Value::as_u64)
                                    .filter_map(|p| u32::try_from(p).ok())
                                    .collect()
                            })
                            .unwrap_or_default(),
                    );
            let result = registry.set(report, now_ms);
            match result {
                Ok(changed) => changed,
                Err(e) => return json!({ "error": e.to_string() }),
            }
        }
        "agent_clear" => registry.clear(text("agent"), text("session")),
        _ => false,
    };

    let reply = json!({ "ok": registry.status(now_ms) });
    drop(registry);
    if changed {
        notify(CHANGED);
    }
    reply
}

/// Cada tanto descarta las sesiones que no dieron señales (un agente que se mató sin avisar) y avisa
/// si un agente quieto se durmió (la UI no mira el reloj).
pub fn watch(notify: &dyn Fn(&str)) {
    let mut next_sleep: Option<u64> = None;
    loop {
        thread::sleep(SWEEP_EVERY);
        let now = now_ms();
        let changed = match registry().lock() {
            Ok(mut registry) => {
                let fell_asleep = next_sleep.is_some_and(|at| at <= now);
                next_sleep = registry.next_sleep_ms(now);
                registry.expire(now, SESSION_TTL_MS) || fell_asleep
            }
            Err(_) => false,
        };
        if changed {
            notify(CHANGED);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;

    fn ask(registry: &Mutex<Registry>, name: &str, request: Value, now: u64) -> (Value, usize) {
        let sent = RefCell::new(0);
        let reply = handle_with(registry, name, &request, now, &|line| {
            assert_eq!(line, CHANGED);
            *sent.borrow_mut() += 1;
        });
        (reply, sent.into_inner())
    }

    #[test]
    fn set_then_read_back() {
        let r = Mutex::default();
        let set = json!({ "request": "agent_set", "state": "building", "agent": "claude",
                          "session": "a", "project": "foo",
                          "activity": { "kind": "editing", "target": "main.rs" } });
        let (reply, sent) = ask(&r, "agent_set", set, 100);
        assert_eq!(sent, 1);
        assert_eq!(reply["ok"]["state"], "building");

        let (reply, sent) = ask(&r, "agent", json!({ "request": "agent" }), 200);
        assert_eq!(sent, 0, "leer no avisa a nadie");
        assert_eq!(reply["ok"]["agent"], "claude");
        assert_eq!(reply["ok"]["activity"], json!({ "kind": "editing", "target": "main.rs" }));
        let session = &reply["ok"]["sessions"][0];
        assert_eq!((session["species"].as_str(), session["project"].as_str()), (Some("robot"), Some("foo")));
        assert_eq!(session["updated_ms"], 100);
    }

    #[test]
    fn a_child_has_its_parent() {
        let r = Mutex::default();
        ask(&r, "agent_set", json!({ "state": "delegating", "agent": "claude", "session": "a" }), 1);
        let child = json!({ "state": "reading", "agent": "claude", "session": "a/x", "parent": "a" });
        let (reply, _) = ask(&r, "agent_set", child, 2);
        let sessions = reply["ok"]["sessions"].as_array().unwrap();
        assert_eq!(sessions.iter().find(|s| s["session"] == "a/x").unwrap()["parent"], "a");
    }

    #[test]
    fn repeated_set_does_not_notify() {
        let r = Mutex::default();
        let set = json!({ "state": "building", "agent": "claude", "session": "a" });
        assert_eq!(ask(&r, "agent_set", set.clone(), 1).1, 1);
        assert_eq!(ask(&r, "agent_set", set.clone(), 2).1, 0);
        let other = json!({ "state": "thinking", "agent": "claude", "session": "a" });
        assert_eq!(ask(&r, "agent_set", other, 3).1, 1);
    }

    #[test]
    fn defaults_for_agent_and_session() {
        let r = Mutex::default();
        let (reply, _) = ask(&r, "agent_set", json!({ "state": "thinking" }), 1);
        assert_eq!(reply["ok"]["sessions"][0]["agent"], "unknown");
        assert_eq!(reply["ok"]["sessions"][0]["session"], "default");
    }

    #[test]
    fn clear_notifies_only_when_something_was_removed() {
        let r = Mutex::default();
        ask(&r, "agent_set", json!({ "state": "building", "agent": "claude", "session": "a" }), 1);
        let (reply, sent) = ask(&r, "agent_clear", json!({ "agent": "claude", "session": "a" }), 2);
        assert_eq!((sent, reply["ok"]["state"].as_str()), (1, Some("idle")));
        assert_eq!(ask(&r, "agent_clear", json!({}), 3).1, 0);
    }

    #[test]
    fn bad_requests_are_errors_and_change_nothing() {
        let r = Mutex::default();
        for request in [
            json!({}),
            json!({ "state": "bailando" }),
            json!({ "state": 5 }),
            json!({ "state": "coding" }),
            json!({ "state": "building", "agent": "" }),
            json!({ "state": "building", "session": "x\ny" }),
            json!({ "state": "building", "activity": { "kind": "dancing", "target": "x" } }),
            json!({ "state": "building", "activity": { "target": "x" } }),
        ] {
            let (reply, sent) = ask(&r, "agent_set", request.clone(), 1);
            assert!(reply["error"].is_string(), "{request} debería fallar");
            assert_eq!(sent, 0);
        }
        assert_eq!(ask(&r, "agent", json!({}), 2).0["ok"]["sessions"], json!([]));
    }
}
