//! La pantalla de bloqueo: `food` no la dibuja (es de la shell, shell/lock/), solo la pide y recuerda
//! si está puesta.
//!
//! - `{"request":"lock"}` (`foo lock`) reenvía `{"event":"lock"}` a la UI.
//! - `{"request":"lock_state","locked":true|false}` lo manda la UI cuando el bloqueo quedó puesto o se
//!   sacó; sin `locked` solo pregunta (`foo lock status`).
//! - logind: la señal `Lock` de la sesión (`loginctl lock-session`, que usa `foo power lock`) bloquea, y
//!   antes de suspender (`lock.before_sleep`) se bloquea con un inhibidor «delay» que se suelta cuando la
//!   UI avisa que bloqueó (o a los 3 s).
//!
//! `FOO_NO_LOGIND=1` apaga lo de logind: para las pruebas en un niri anidado, que no tienen que tocar
//! la sesión real. Decisión: docs/adr/0018-dock-screenshots-lock.md.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::thread;
use std::time::{Duration, Instant};

use foo_i18n::t;
use foo_system::logind::{self, SessionEvent};
use serde_json::{json, Value};

/// Está puesta la pantalla de bloqueo (lo dice la UI).
static LOCKED: AtomicBool = AtomicBool::new(false);

/// Cuánto se espera a la UI antes de dejar suspender igual.
const SLEEP_WAIT: Duration = Duration::from_secs(3);

const LOCK_EVENT: &str = r#"{"event":"lock"}"#;

pub type Broadcast = Arc<dyn Fn(&str) + Send + Sync>;

pub fn handle(name: &str, request: &Value, broadcast: &dyn Fn(&str)) -> Value {
    match name {
        "lock" => {
            broadcast(LOCK_EVENT);
            json!({ "ok": "sent" })
        }
        _ => match request.get("locked") {
            None => json!({ "ok": { "locked": LOCKED.load(Ordering::SeqCst) } }),
            Some(Value::Bool(locked)) => {
                LOCKED.store(*locked, Ordering::SeqCst);
                json!({ "ok": { "locked": locked } })
            }
            Some(_) => json!({ "error": t!("food-lock-state-invalid") }),
        },
    }
}

/// Escucha a logind en dos hilos. Si no hay bus del sistema, no hace nada (y lo dice una vez).
pub fn start(broadcast: Broadcast) {
    if std::env::var("FOO_NO_LOGIND").is_ok_and(|v| v == "1") {
        return;
    }
    {
        let broadcast = Arc::clone(&broadcast);
        thread::spawn(move || {
            let result = logind::connect().and_then(|conn| {
                logind::watch_lock(&conn, &|_| {
                    if !LOCKED.load(Ordering::SeqCst) {
                        broadcast(LOCK_EVENT);
                    }
                })
            });
            if let Err(e) = result {
                eprintln!("food: {}", t!("food-logind-unavailable", reason = e.to_string()));
            }
        });
    }
    thread::spawn(move || {
        let Ok(conn) = logind::connect() else { return };
        let why = t!("food-lock-inhibit-reason");
        let inhibitor = std::sync::Mutex::new(logind::inhibit_sleep(&conn, &why).ok());
        let _ = logind::watch_sleep(&conn, &|event| match event {
            SessionEvent::PrepareForSleep(true) => {
                let wanted = foo_config::load().map(|c| c.lock.before_sleep).unwrap_or(true);
                if wanted && !LOCKED.load(Ordering::SeqCst) {
                    broadcast(LOCK_EVENT);
                    wait_until_locked(SLEEP_WAIT);
                }
                // Soltarlo deja que logind siga con la suspensión.
                if let Ok(mut slot) = inhibitor.lock() {
                    slot.take();
                }
            }
            SessionEvent::PrepareForSleep(false) => {
                if let Ok(mut slot) = inhibitor.lock() {
                    *slot = logind::inhibit_sleep(&conn, &why).ok();
                }
            }
            SessionEvent::Lock => {}
        });
    });
}

fn wait_until_locked(max: Duration) {
    let start = Instant::now();
    while !LOCKED.load(Ordering::SeqCst) && start.elapsed() < max {
        thread::sleep(Duration::from_millis(50));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Mutex;

    #[test]
    fn lock_is_forwarded_and_the_state_is_remembered() {
        let sent = Mutex::new(Vec::<String>::new());
        let broadcast = |line: &str| sent.lock().unwrap().push(line.to_string());
        assert_eq!(handle("lock", &json!({ "request": "lock" }), &broadcast), json!({ "ok": "sent" }));
        assert_eq!(sent.lock().unwrap().as_slice(), [LOCK_EVENT]);

        let set = |locked: Value| {
            handle("lock_state", &json!({ "request": "lock_state", "locked": locked }), &broadcast)
        };
        assert_eq!(set(json!(true)), json!({ "ok": { "locked": true } }));
        assert_eq!(handle("lock_state", &json!({}), &broadcast), json!({ "ok": { "locked": true } }));
        assert_eq!(set(json!(false)), json!({ "ok": { "locked": false } }));
        assert!(set(json!("sí")).get("error").is_some());
        // La espera termina sola aunque la UI no conteste.
        let start = Instant::now();
        wait_until_locked(Duration::from_millis(120));
        assert!(start.elapsed() >= Duration::from_millis(100));
    }
}
