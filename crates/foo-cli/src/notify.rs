//! `foo notify`: las notificaciones (lo que muestra la UI).
//!
//! Todo pasa por `food`, que es el servidor de notificaciones. Decisiones y protocolo:
//! docs/adr/0019-servidor-de-notifications.md.

use foo_i18n::t;
use serde_json::{json, Value};

use crate::{fud_request, CliError};

/// Comandos `foo notify ...`. `None` si `words` no es uno de ellos.
pub fn command(words: &[&str], json: bool) -> Option<Result<(), CliError>> {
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
    let state = ok(fud_request(&json!({ "request": "notifications" }))?);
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
    let reply = ok(fud_request(&request)?);
    if json {
        return print_json(&reply);
    }
    println!("{}", reply.get("id").and_then(Value::as_u64).unwrap_or(0));
    Ok(())
}

/// Detiene (`hold`) o retoma (`release`) el vencimiento de una tarjeta: es lo que hace la UI al
/// pasar el mouse por encima.
fn hold(id: &str, on: bool, json: bool) -> Result<(), CliError> {
    let reply = ok(fud_request(&json!({ "request": "notify_hold", "id": parse_id(id)?, "hold": on }))?);
    if json {
        return print_json(&reply);
    }
    Ok(())
}

fn dismiss(id: &str, json: bool) -> Result<(), CliError> {
    let reply = ok(fud_request(&json!({ "request": "notify_dismiss", "id": parse_id(id)? }))?);
    if json {
        return print_json(&reply);
    }
    Ok(())
}

fn clear(json: bool) -> Result<(), CliError> {
    let reply = ok(fud_request(&json!({ "request": "notify_clear" }))?);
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
    let reply = ok(fud_request(&request)?);
    if json {
        return print_json(&reply);
    }
    let on = reply.get("dnd").and_then(Value::as_bool).unwrap_or(false);
    println!("{}", if on { "on" } else { "off" });
    Ok(())
}

fn action(id: &str, key: &str, json: bool) -> Result<(), CliError> {
    let reply = fud_request(&json!({ "request": "notify_action", "id": parse_id(id)?, "key": key }))?;
    if json {
        return print_json(&ok(reply));
    }
    Ok(())
}
