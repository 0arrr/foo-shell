//! `foo notify`: las notificaciones (lo que muestra la UI).
//!
//! Todo pasa por `food`, que es el servidor de notificaciones. Decisiones y protocolo:
//! docs/adr/0019-servidor-de-notifications.md.

use foo_i18n::t;
use serde_json::{json, Value};

use crate::{food_request, CliError};

/// Comandos `foo notify ...`. `None` si `words` no es uno de ellos.
pub fn command(words: &[&str], json: bool) -> Option<Result<(), CliError>> {
    if let ["osd", rest @ ..] = words {
        return Some(osd(rest, json));
    }
    let ["notify", rest @ ..] = words else { return None };
    Some(match rest {
        ["list"] => list(json),
        ["send", args @ ..] => send(args, json),
        ["dismiss", id] => dismiss(id, json),
        ["clear"] => clear(json),
        ["dnd"] => dnd(None, json),
        ["dnd", mode] => dnd(Some(mode), json),
        ["action", id, key] => action(id, key, json),
        ["hold", id] => hold(id, true, json),
        ["release", id] => hold(id, false, json),
        ["apps"] => apps(json),
        ["mute", app] => mute(app, true, json),
        ["unmute", app] => mute(app, false, json),
        ["center"] => center("toggle", json),
        ["center", action @ ("open" | "close" | "toggle")] => center(action, json),
        _ => Err(CliError::Usage(t!("cli-notify-usage"))),
    })
}

/// El contenido de `ok` de una respuesta de `food`.
fn ok(reply: Value) -> Value {
    reply.get("ok").cloned().unwrap_or(Value::Null)
}

fn parse_id(text: &str) -> Result<u32, CliError> {
    text.parse::<u32>().map_err(|_| CliError::Usage(t!("cli-notify-id-invalid", value = text)))
}

fn print_json(value: &Value) -> Result<(), CliError> {
    let text = serde_json::to_string_pretty(value)
        .map_err(|e| CliError::Food(t!("cli-food-bad-reply", error = e.to_string())))?;
    println!("{text}");
    Ok(())
}

fn list(json: bool) -> Result<(), CliError> {
    let state = ok(food_request(&json!({ "request": "notifications" }))?);
    if json {
        return print_json(&state);
    }
    if state.get("available") == Some(&Value::Bool(false)) {
        let reason = state.get("reason").and_then(Value::as_str).unwrap_or("");
        eprintln!("{}", t!("cli-notify-inactive", reason = reason));
        return Ok(());
    }
    let dnd = state.get("dnd").and_then(Value::as_bool).unwrap_or(false);
    let items = state.get("items").and_then(Value::as_array).cloned().unwrap_or_default();
    if dnd {
        println!("{}", t!("cli-notify-dnd-on"));
    }
    for item in &items {
        let text = |key: &str| item.get(key).and_then(Value::as_str).unwrap_or("");
        let urgency = match text("urgency") {
            "critical" => format!(" {}", t!("cli-notify-urgency-critical")),
            "low" => format!(" {}", t!("cli-notify-urgency-low")),
            _ => String::new(),
        };
        let shown = if item.get("popup").and_then(Value::as_bool).unwrap_or(false) {
            format!(" {}", t!("cli-notify-on-screen"))
        } else {
            String::new()
        };
        let progress =
            item.get("progress").and_then(Value::as_u64).map(|p| format!(" [{p}%]")).unwrap_or_default();
        println!(
            "#{}{urgency}{shown}{progress}  {}: {}",
            item.get("id").and_then(Value::as_u64).unwrap_or(0),
            text("app"),
            text("summary")
        );
        if !text("body").is_empty() {
            println!("    {}", text("body").replace('\n', " "));
        }
    }
    if items.is_empty() && !dnd {
        println!("{}", t!("cli-notify-empty"));
    }
    Ok(())
}

fn send(args: &[&str], json: bool) -> Result<(), CliError> {
    let mut positional: Vec<&str> = Vec::new();
    let mut request = json!({ "request": "notify" });
    let mut actions: Vec<Value> = Vec::new();
    let mut iter = args.iter();
    while let Some(arg) = iter.next() {
        let mut value = |name: &str| {
            iter.next().copied().ok_or_else(|| CliError::Usage(t!("cli-option-missing-value", option = name)))
        };
        match *arg {
            "--app" => request["app"] = json!(value("--app")?),
            "--icon" => request["icon"] = json!(value("--icon")?),
            "--urgency" => request["urgency"] = json!(value("--urgency")?),
            "--timeout" => {
                let ms = value("--timeout")?;
                let ms: i64 =
                    ms.parse().map_err(|_| CliError::Usage(t!("cli-notify-timeout-invalid", value = ms)))?;
                request["timeout"] = json!(ms);
            }
            "--action" => {
                let raw = value("--action")?;
                let Some((key, label)) = raw.split_once('=').filter(|(k, _)| !k.is_empty()) else {
                    return Err(CliError::Usage(t!("cli-notify-action-invalid", value = raw)));
                };
                actions.push(json!({ "key": key, "label": label }));
            }
            "--progress" => {
                let value = value("--progress")?;
                let percent = value
                    .parse::<u8>()
                    .ok()
                    .filter(|p| *p <= 100)
                    .ok_or_else(|| CliError::Usage(t!("cli-notify-progress-invalid", value = value)))?;
                request["progress"] = json!(percent);
            }
            "--replace" => {
                let id = parse_id(value("--replace")?)?;
                request["replaces_id"] = json!(id);
            }
            "--sound" => request["sound"] = json!(value("--sound")?),
            "--action-icons" => request["action_icons"] = json!(true),
            "--transient" => request["transient"] = json!(true),
            "--resident" => request["resident"] = json!(true),
            flag if flag.starts_with("--") => {
                return Err(CliError::Usage(t!("cli-unknown-option", option = flag)))
            }
            word => positional.push(word),
        }
    }
    let [summary, rest @ ..] = positional.as_slice() else {
        return Err(CliError::Usage(t!("cli-notify-missing-summary")));
    };
    if rest.len() > 1 {
        return Err(CliError::Usage(t!("cli-notify-too-many-words")));
    }
    request["summary"] = json!(summary);
    if let Some(body) = rest.first() {
        request["body"] = json!(body);
    }
    if !actions.is_empty() {
        request["actions"] = json!(actions);
    }
    let reply = ok(food_request(&request)?);
    if json {
        return print_json(&reply);
    }
    println!("{}", reply.get("id").and_then(Value::as_u64).unwrap_or(0));
    Ok(())
}

/// Detiene (`hold`) o retoma (`release`) el vencimiento de una tarjeta: es lo que hace la UI al
/// pasar el mouse por encima.
fn hold(id: &str, on: bool, json: bool) -> Result<(), CliError> {
    let reply = ok(food_request(&json!({ "request": "notify_hold", "id": parse_id(id)?, "hold": on }))?);
    if json {
        return print_json(&reply);
    }
    Ok(())
}

fn dismiss(id: &str, json: bool) -> Result<(), CliError> {
    let reply = ok(food_request(&json!({ "request": "notify_dismiss", "id": parse_id(id)? }))?);
    if json {
        return print_json(&reply);
    }
    Ok(())
}

fn clear(json: bool) -> Result<(), CliError> {
    let reply = ok(food_request(&json!({ "request": "notify_clear" }))?);
    if json {
        return print_json(&reply);
    }
    Ok(())
}

fn dnd(mode: Option<&str>, json: bool) -> Result<(), CliError> {
    let mut request = json!({ "request": "notify_dnd" });
    match mode {
        None => {}
        Some("on") => request["enabled"] = json!(true),
        Some("off") => request["enabled"] = json!(false),
        Some("toggle") => request["enabled"] = json!("toggle"),
        Some(other) => return Err(CliError::Usage(t!("cli-notify-dnd-invalid", value = other))),
    }
    let reply = ok(food_request(&request)?);
    if json {
        return print_json(&reply);
    }
    let on = reply.get("dnd").and_then(Value::as_bool).unwrap_or(false);
    println!("{}", if on { "on" } else { "off" });
    Ok(())
}

fn action(id: &str, key: &str, json: bool) -> Result<(), CliError> {
    let reply = food_request(&json!({ "request": "notify_action", "id": parse_id(id)?, "key": key }))?;
    if json {
        return print_json(&ok(reply));
    }
    Ok(())
}

/// Las aplicaciones que notificaron (del historial de `food`) y las silenciadas.
fn apps(json: bool) -> Result<(), CliError> {
    let list = ok(food_request(&json!({ "request": "notify_apps" }))?);
    if json {
        return print_json(&list);
    }
    for app in list.as_array().into_iter().flatten() {
        let name = app.get("app").and_then(Value::as_str).unwrap_or("");
        let count = app.get("count").and_then(Value::as_u64).unwrap_or(0);
        let muted = if app.get("muted").and_then(Value::as_bool) == Some(true) {
            format!(" {}", t!("cli-notify-app-muted"))
        } else {
            String::new()
        };
        println!("{count:>4}  {name}{muted}");
    }
    Ok(())
}

/// Abre, cierra o alterna el centro de notificaciones de la barra: `food` solo se lo reenvía a la UI.
fn center(action: &str, json: bool) -> Result<(), CliError> {
    food_request(&json!({ "request": "notify_center", "action": action }))?;
    if json {
        return print_json(&json!({ "sent": action }));
    }
    Ok(())
}

/// El pedido de `foo osd show <tipo> [valor]`, o un error de uso. Solo dibuja el cartel: no cambia
/// el volumen, el brillo ni nada del sistema (para atajos que el compositor maneja solo, como Bloq
/// Mayús, y para probar la UI).
fn osd_request(rest: &[&str]) -> Result<Value, CliError> {
    let usage = || CliError::Usage(t!("cli-osd-usage"));
    let percent = |text: &str| text.parse::<u32>().ok().filter(|n| *n <= 150).ok_or_else(usage);
    let (kind, value, on) = match rest {
        ["show", kind @ ("volume" | "brightness" | "mic"), value] => (*kind, Some(percent(value)?), None),
        ["show", kind @ ("volume" | "brightness" | "mic")] => (*kind, None, None),
        ["show", "layout"] => ("layout", None, None),
        ["show", "caps", state @ ("on" | "off")] => ("caps", None, Some(*state == "on")),
        ["show", "caps"] => ("caps", None, None),
        _ => return Err(usage()),
    };
    Ok(json!({ "request": "osd", "kind": kind, "value": value, "on": on }))
}

fn osd(rest: &[&str], json: bool) -> Result<(), CliError> {
    let request = osd_request(rest)?;
    food_request(&request)?;
    if json {
        return print_json(&json!({ "sent": request["kind"] }));
    }
    Ok(())
}

/// Agrega o quita `app` de `notifications.muted_apps` en la configuración. Vale desde la próxima
/// notificación: `food` la lee en cada una. No necesita que `food` esté andando.
fn mute(app: &str, on: bool, json: bool) -> Result<(), CliError> {
    let app = app.trim();
    if app.is_empty() {
        return Err(CliError::Usage(t!("cli-notify-usage")));
    }
    foo_config::modify_in(&foo_config::path(), |c| set_muted(&mut c.notifications.muted_apps, app, on))?;
    if json {
        return print_json(&json!({ "app": app, "muted": on }));
    }
    Ok(())
}

/// Agrega `app` a la lista (si no estaba, sin distinguir mayúsculas) o la quita.
fn set_muted(list: &mut Vec<String>, app: &str, on: bool) {
    let same = |m: &String| m.trim().eq_ignore_ascii_case(app);
    if on {
        if !list.iter().any(same) {
            list.push(app.to_string());
        }
    } else {
        list.retain(|m| !same(m));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn osd_requests_are_checked_before_asking_food() {
        let req = osd_request(&["show", "volume", "45"]).ok().unwrap();
        assert_eq!((req["kind"].as_str(), req["value"].as_u64()), (Some("volume"), Some(45)));
        let req = osd_request(&["show", "caps", "on"]).ok().unwrap();
        assert_eq!((req["kind"].as_str(), req["on"].as_bool()), (Some("caps"), Some(true)));
        assert!(osd_request(&["show", "layout"]).ok().unwrap()["value"].is_null());
        for bad in
            [&["show"][..], &["show", "volume", "200"], &["show", "nada"], &["show", "caps", "tal vez"], &[]]
        {
            assert!(matches!(osd_request(bad), Err(CliError::Usage(_))), "{bad:?}");
        }
    }

    #[test]
    fn muting_adds_once_and_unmuting_removes_ignoring_case() {
        let mut list = vec!["Telegram".to_string()];
        set_muted(&mut list, "telegram", true);
        assert_eq!(list, ["Telegram"]);
        set_muted(&mut list, "Discord", true);
        assert_eq!(list, ["Telegram", "Discord"]);
        set_muted(&mut list, "TELEGRAM", false);
        assert_eq!(list, ["Discord"]);
        set_muted(&mut list, "nadie", false);
        assert_eq!(list, ["Discord"]);
    }

    #[test]
    fn mute_and_unmute_write_the_config() {
        let dir = std::env::temp_dir().join(format!("foo-cli-notify-mute-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let file = dir.join("config.json");
        let change = |app: &str, on: bool| {
            foo_config::modify_in(&file, |c| set_muted(&mut c.notifications.muted_apps, app, on)).unwrap()
        };
        assert_eq!(change("Telegram", true).notifications.muted_apps, ["Telegram"]);
        assert!(change("telegram", false).notifications.muted_apps.is_empty());
        let _ = std::fs::remove_dir_all(&dir);
    }
}
