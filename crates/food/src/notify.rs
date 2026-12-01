//! El servidor de notificaciones dentro de `food`.
//!
//! Reserva `org.freedesktop.Notifications` en el bus de la sesión ([`foo_notify::Service`]) y atiende
//! los pedidos `notifications`, `notify`, `notify_dismiss`, `notify_clear`, `notify_dnd`,
//! `notify_action` y `notify_apps`. Cuando algo cambia avisa con `{"event":"notifications_changed"}` (sin contenido:
//! la UI pide el estado con `{"request":"notifications"}`, igual que con `agent_changed`).
//! Protocolo: docs/protocolo-food.md. Decisiones: docs/adr/0019-servidor-de-notifications.md.
//!
//! Si otro programa ya es el servidor de notificaciones (otra shell, `dunst`...), `food` no pelea
//! por el nombre: sigue andando sin notificaciones y los pedidos dicen por qué.
//!
//! Solo «no molestar» se guarda en disco. El historial vive en memoria: lo que dicen las
//! notificaciones (mensajes, códigos) no tiene por qué quedar escrito.

use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, OnceLock};
use std::thread;
use std::time::Duration;

use foo_i18n::t;
use foo_notify::{Action, NewNotification, Service, Settings, Store, Urgency};
use serde_json::{json, Value};

/// El aviso que reciben los suscriptores cuando cambia algo de las notificaciones.
pub const CHANGED: &str = r#"{"event":"notifications_changed"}"#;

/// Cada cuánto se revisa qué tarjetas vencieron.
const TICK: Duration = Duration::from_millis(250);

enum Backend {
    Running(Service),
    /// No se pudo arrancar (otro servidor ocupa el nombre, no hay bus...): el motivo.
    Unavailable(String),
}

fn backend() -> &'static OnceLock<Backend> {
    static BACKEND: OnceLock<Backend> = OnceLock::new();
    &BACKEND
}

/// Dónde se guarda «no molestar».
fn state_file() -> PathBuf {
    let history = foo_apps::history::path();
    history.parent().unwrap_or(Path::new(".")).join("notifications.json")
}

/// Dónde se dejan los PNG de las imágenes: en el directorio de ejecución del usuario (memoria,
/// se vacía al cerrar la sesión).
fn image_dir() -> PathBuf {
    let runtime = std::env::var_os("XDG_RUNTIME_DIR").map(PathBuf::from).unwrap_or_else(std::env::temp_dir);
    runtime.join("foo").join("notifications")
}

fn load_dnd(file: &Path) -> bool {
    std::fs::read_to_string(file)
        .ok()
        .and_then(|text| serde_json::from_str::<Value>(&text).ok())
        .and_then(|v| v.get("dnd").and_then(Value::as_bool))
        .unwrap_or(false)
}

fn save_dnd(file: &Path, on: bool) {
    if let Some(dir) = file.parent() {
        let _ = std::fs::create_dir_all(dir);
    }
    // Atómico: un archivo a medio escribir no puede dejar «no molestar» en un estado raro.
    let tmp = file.with_extension("json.tmp");
    if std::fs::write(&tmp, json!({ "dnd": on }).to_string()).is_ok() {
        let _ = std::fs::rename(&tmp, file);
    }
}

/// Los límites de tiempo y tamaño, de la configuración (`notifications.*`). Se lee en cada
/// notificación: es un archivo chico y así un cambio vale desde la siguiente.
fn settings() -> Settings {
    let n = foo_config::load().map(|c| c.notifications).unwrap_or_default();
    Settings {
        timeout_ms: u64::from(n.timeout) * 1000,
        // Las de urgencia baja duran algo menos.
        low_timeout_ms: u64::from(n.timeout) * 600,
        history_max: n.history as usize,
        max_popups: n.max_visible as usize,
        sound: n.sound,
        sound_volume: n.sound_volume.min(100) as u8,
        default_sound: foo_notify::sound::clean_name(&n.default_sound),
        critical_in_dnd: n.critical_in_dnd,
        muted_apps: n.muted_apps,
        position: n.position.as_str().to_string(),
    }
}

/// Arranca el servidor. `broadcast` manda una línea a todos los suscriptores. No devuelve error:
/// si no se puede, `food` sigue sin notificaciones.
pub fn start(broadcast: Arc<dyn Fn(&str) + Send + Sync>) {
    let file = state_file();
    let mut store = Store::new(Some(image_dir()));
    store.set_dnd(load_dnd(&file));
    let store = Arc::new(Mutex::new(store));

    let on_change: Arc<dyn Fn() + Send + Sync> = Arc::new(move || broadcast(CHANGED));
    let started = Service::start(None, store, Arc::new(settings), on_change, &image_dir());
    let chosen = match started {
        Ok(service) => Backend::Running(service),
        Err(e) => {
            eprintln!("food: {}", t!("food-notifications-error", reason = e.to_string()));
            Backend::Unavailable(e.to_string())
        }
    };
    let running = matches!(chosen, Backend::Running(_));
    let _ = backend().set(chosen);
    if running {
        eprintln!("food: {}", t!("food-notifications-running"));
        thread::spawn(|| loop {
            thread::sleep(TICK);
            if let Some(Backend::Running(service)) = backend().get() {
                service.tick();
            }
        });
    }
}

fn service() -> Result<&'static Service, String> {
    match backend().get() {
        Some(Backend::Running(service)) => Ok(service),
        Some(Backend::Unavailable(reason)) => Err(t!("food-notifications-inactive", reason = reason)),
        None => Err(t!("food-notifications-not-started")),
    }
}

/// Interpreta el pedido `notify` (lo que manda `foo notify send`).
fn parse_send(request: &Value) -> Result<NewNotification, String> {
    let text = |key: &str| request.get(key).and_then(Value::as_str).unwrap_or("");
    let summary = text("summary");
    if summary.trim().is_empty() {
        return Err(t!("food-field-missing", field = "summary"));
    }
    let urgency = match request.get("urgency").and_then(Value::as_str) {
        Some(u) => u.parse::<Urgency>()?,
        None => Urgency::Normal,
    };
    let expire_timeout = match request.get("timeout") {
        None | Some(Value::Null) => -1,
        Some(v) => v
            .as_i64()
            .and_then(|ms| i32::try_from(ms).ok())
            .ok_or_else(|| t!("food-notify-timeout-invalid"))?,
    };
    let mut actions = Vec::new();
    if let Some(list) = request.get("actions") {
        for item in list.as_array().ok_or_else(|| t!("food-notify-actions-not-a-list"))? {
            let key = item.get("key").and_then(Value::as_str).filter(|k| !k.is_empty());
            let label = item.get("label").and_then(Value::as_str);
            let (Some(key), Some(label)) = (key, label) else {
                return Err(t!("food-notify-action-incomplete"));
            };
            actions.push(Action { key: key.to_string(), label: label.to_string() });
        }
    }
    let flag = |key: &str| request.get(key).and_then(Value::as_bool).unwrap_or(false);
    let progress = match request.get("progress") {
        None | Some(Value::Null) => None,
        Some(v) => {
            Some(v.as_u64().filter(|p| *p <= 100).ok_or_else(|| t!("food-notify-progress-invalid"))? as u8)
        }
    };
    let replaces_id = match request.get("replaces_id") {
        None | Some(Value::Null) => 0,
        Some(v) => v
            .as_u64()
            .and_then(|n| u32::try_from(n).ok())
            .ok_or_else(|| t!("food-notify-replaces-id-invalid"))?,
    };
    let sound = match request.get("sound") {
        None | Some(Value::Null) => None,
        Some(v) => Some(
            v.as_str()
                .and_then(foo_notify::sound::clean_name)
                .ok_or_else(|| t!("food-notify-sound-invalid"))?,
        ),
    };
    Ok(NewNotification {
        replaces_id,
        progress,
        action_icons: flag("action_icons"),
        sound,
        app: if text("app").is_empty() { "foo".to_string() } else { text("app").to_string() },
        icon: text("icon").to_string(),
        summary: summary.to_string(),
        body: text("body").to_string(),
        actions,
        urgency,
        expire_timeout,
        transient: flag("transient"),
        resident: flag("resident"),
        ..Default::default()
    })
}

/// Atiende un pedido de notificaciones.
pub fn handle(name: &str, request: &Value) -> Value {
    let id = || {
        request
            .get("id")
            .and_then(Value::as_u64)
            .and_then(|n| u32::try_from(n).ok())
            .ok_or_else(|| json!({ "error": t!("food-field-missing-number", field = "id") }))
    };
    // Sin servidor, el estado igual se puede pedir: dice que no está disponible y por qué.
    if name == "notifications" {
        return match backend().get() {
            Some(Backend::Running(service)) => json!({ "ok": service.snapshot() }),
            Some(Backend::Unavailable(reason)) => {
                let position = settings().position;
                json!({ "ok": { "available": false, "reason": reason, "dnd": false, "items": [], "position": position } })
            }
            None => json!({ "error": t!("food-notifications-not-started") }),
        };
    }
    let service = match service() {
        Ok(service) => service,
        Err(e) => return json!({ "error": e }),
    };
    match name {
        "notify" => match parse_send(request) {
            Ok(new) => json!({ "ok": { "id": service.send(new) } }),
            Err(e) => json!({ "error": e }),
        },
        "notify_hold" => match id() {
            Ok(id) => {
                let hold = request.get("hold").and_then(Value::as_bool).unwrap_or(true);
                json!({ "ok": { "found": service.hold(id, hold) } })
            }
            Err(e) => e,
        },
        "notify_dismiss" => match id() {
            Ok(id) => json!({ "ok": { "dismissed": service.dismiss(id) } }),
            Err(e) => e,
        },
        "notify_clear" => json!({ "ok": { "cleared": service.clear() } }),
        // Las aplicaciones que notificaron y las silenciadas (`foo notify apps`).
        "notify_apps" => json!({ "ok": service.apps() }),
        "notify_dnd" => {
            let wanted = match request.get("enabled") {
                None | Some(Value::Null) => None,
                Some(Value::Bool(b)) => Some(*b),
                Some(Value::String(s)) if s == "toggle" => Some(!service.dnd()),
                Some(_) => return json!({ "error": t!("food-notify-enabled-invalid") }),
            };
            if let Some(on) = wanted {
                if service.set_dnd(on) {
                    save_dnd(&state_file(), on);
                }
            }
            json!({ "ok": { "dnd": service.dnd() } })
        }
        "notify_action" => {
            let Some(key) = request.get("key").and_then(Value::as_str) else {
                return json!({ "error": t!("food-field-missing", field = "key") });
            };
            match id() {
                Ok(id) => match service.invoke(id, key) {
                    Ok(()) => json!({ "ok": "invoked" }),
                    Err(e) => json!({ "error": e.to_string() }),
                },
                Err(e) => e,
            }
        }
        other => json!({ "error": t!("food-request-unknown", request = other) }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_a_send_request() {
        let new = parse_send(&json!({
            "summary": "Hola", "body": "<b>cuerpo</b>", "app": "mi-app", "icon": "mail", "urgency": "critical",
            "timeout": 3000, "transient": true,
            "actions": [{ "key": "default", "label": "Abrir" }]
        }))
        .unwrap();
        assert_eq!((new.summary.as_str(), new.app.as_str(), new.icon.as_str()), ("Hola", "mi-app", "mail"));
        assert_eq!(
            (new.urgency, new.expire_timeout, new.transient, new.resident),
            (Urgency::Critical, 3000, true, false)
        );
        assert_eq!(new.actions, [Action { key: "default".into(), label: "Abrir".into() }]);
        // Lo mínimo: solo el resumen. La aplicación es «foo» y el tiempo lo decide el servidor.
        let minimal = parse_send(&json!({ "summary": "x" })).unwrap();
        assert_eq!(
            (minimal.app.as_str(), minimal.urgency, minimal.expire_timeout),
            ("foo", Urgency::Normal, -1)
        );
    }

    #[test]
    fn parses_progress_replace_icons_and_sound() {
        let new = parse_send(&json!({
            "summary": "Copiando", "progress": 40, "replaces_id": 7, "action_icons": true, "sound": "message-new-instant"
        }))
        .unwrap();
        assert_eq!((new.progress, new.replaces_id, new.action_icons), (Some(40), 7, true));
        assert_eq!(new.sound, Some(foo_notify::Sound::Name("message-new-instant".into())));
        let plain = parse_send(&json!({ "summary": "x" })).unwrap();
        assert_eq!(
            (plain.progress, plain.replaces_id, plain.action_icons, plain.sound),
            (None, 0, false, None)
        );
        for (request, expected) in [
            (json!({ "summary": "x", "progress": 101 }), "progress"),
            (json!({ "summary": "x", "progress": -1 }), "progress"),
            (json!({ "summary": "x", "progress": "mitad" }), "progress"),
            (json!({ "summary": "x", "replaces_id": "a" }), "replaces_id"),
            (json!({ "summary": "x", "sound": "../x" }), "sound"),
            (json!({ "summary": "x", "sound": 5 }), "sound"),
        ] {
            let error = parse_send(&request).unwrap_err();
            assert!(error.contains(expected), "{request}: {error}");
        }
    }

    #[test]
    fn rejects_bad_send_requests_with_a_clear_message() {
        foo_i18n::set_language("es");
        for (request, expected) in [
            (json!({}), "summary"),
            (json!({ "summary": "   " }), "summary"),
            (json!({ "summary": "x", "urgency": "urgente" }), "urgencia desconocida"),
            (json!({ "summary": "x", "timeout": "mucho" }), "timeout"),
            (json!({ "summary": "x", "timeout": 99_999_999_999i64 }), "timeout"),
            (json!({ "summary": "x", "actions": "no" }), "actions"),
            (json!({ "summary": "x", "actions": [{ "key": "", "label": "A" }] }), "key"),
            (json!({ "summary": "x", "actions": [{ "key": "k" }] }), "label"),
        ] {
            let error = parse_send(&request).unwrap_err();
            assert!(error.contains(expected), "{request}: {error}");
        }
    }

    #[test]
    fn do_not_disturb_survives_a_restart_and_a_broken_file_means_off() {
        let dir = std::env::temp_dir().join(format!("food-notify-test-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let file = dir.join("notifications.json");
        assert!(!load_dnd(&file), "sin archivo está apagado");
        save_dnd(&file, true);
        assert!(load_dnd(&file));
        save_dnd(&file, false);
        assert!(!load_dnd(&file));
        std::fs::write(&file, "esto no es json").unwrap();
        assert!(!load_dnd(&file));
        assert!(!dir.join("notifications.json.tmp").exists(), "no queda el temporal");
        let _ = std::fs::remove_dir_all(&dir);
    }
}
