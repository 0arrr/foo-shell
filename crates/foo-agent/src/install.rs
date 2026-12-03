//! Instalar los hooks de foo en la configuración de Claude Code (`settings.json`).
//!
//! Solo la fusión: recibe el JSON de la configuración y devuelve el nuevo, sin tocar archivos
//! (de eso se ocupa `foo agent install-hooks`). Es idempotente: si un evento ya tiene un hook de
//! foo, no se agrega otro, y todo lo demás de la configuración queda como estaba.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use serde_json::{json, Map, Value};

use foo_i18n::t;

use crate::{Error, Result};

/// El comando de cada hook. El `|| true` es a propósito: Claude Code toma el código 2 como orden
/// de bloquear la acción, y un `foo` que no conozca `agent` saldría justo con 2 (ver docs/agents.md).
pub const COMMAND: &str = "foo agent hook claude || true";

/// Con esto se reconoce un hook de foo, sea cual sea el resto de la línea.
const MARK: &str = "foo agent hook claude";

/// Los eventos de Claude Code que se escuchan; el `bool` dice si llevan `"matcher": "*"` (los de
/// herramientas, que lo piden).
pub const EVENTS: [(&str, bool); 12] = [
    ("SessionStart", false),
    ("UserPromptSubmit", false),
    ("PreToolUse", true),
    ("PostToolUse", true),
    ("PostToolUseFailure", true),
    ("PermissionRequest", true),
    ("Notification", false),
    ("SubagentStart", false),
    ("SubagentStop", false),
    ("StopFailure", false),
    ("Stop", false),
    ("SessionEnd", false),
];

/// El resultado de fusionar.
#[derive(Debug, Clone, PartialEq)]
pub struct Merged {
    /// La configuración con los hooks de foo.
    pub settings: Value,
    /// Los eventos a los que se les agregó el hook (vacío si ya estaba todo).
    pub added: Vec<&'static str>,
}

/// Agrega a `settings` el hook de foo en cada evento que todavía no lo tenga.
pub fn merge_hooks(mut settings: Value) -> Result<Merged> {
    let root = settings.as_object_mut().ok_or_else(|| Error::Invalid(t!("agent-settings-not-an-object")))?;
    let hooks = root.entry("hooks").or_insert_with(|| Value::Object(Map::new()));
    let hooks = hooks.as_object_mut().ok_or_else(|| Error::Invalid(t!("agent-hooks-not-an-object")))?;

    let mut added = Vec::new();
    for (event, with_matcher) in EVENTS {
        let list = hooks.entry(event).or_insert_with(|| Value::Array(Vec::new()));
        let list = list
            .as_array_mut()
            .ok_or_else(|| Error::Invalid(t!("agent-hooks-event-not-a-list", event = event)))?;
        if list.iter().any(has_our_hook) {
            continue;
        }
        let inner = json!([{ "type": "command", "command": COMMAND }]);
        list.push(if with_matcher {
            json!({ "matcher": "*", "hooks": inner })
        } else {
            json!({ "hooks": inner })
        });
        added.push(event);
    }
    Ok(Merged { settings, added })
}

/// ¿Esta entrada de un evento ya trae un hook de foo?
fn has_our_hook(entry: &Value) -> bool {
    entry.get("hooks").and_then(Value::as_array).is_some_and(|hooks| {
        hooks.iter().any(|h| h.get("command").and_then(Value::as_str).is_some_and(|c| c.contains(MARK)))
    })
}

/// Lo que hizo `install_file`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Installed {
    pub path: PathBuf,
    pub added: Vec<&'static str>,
    pub dry_run: bool,
    /// La copia del archivo original, si se hizo en esta corrida.
    pub backup: Option<PathBuf>,
}

/// Agrega los hooks de foo a la configuración de Claude Code que está en `path`.
///
/// Es idempotente y no toca nada más. Si hay que cambiar el archivo, guarda antes una copia del
/// original (`settings.json.foo-backup`, solo la primera vez) y lo reescribe de forma atómica. El
/// archivo se vuelve a escribir con las claves ordenadas alfabéticamente. El error es un texto listo
/// para mostrar (sin la ruta).
pub fn install_file(path: &Path, dry_run: bool) -> std::result::Result<Installed, String> {
    let text = match fs::read_to_string(path) {
        Ok(text) => Some(text),
        Err(e) if e.kind() == io::ErrorKind::NotFound => None,
        Err(e) => return Err(e.to_string()),
    };
    let current: Value = match text.as_deref() {
        Some(t) if !t.trim().is_empty() => {
            serde_json::from_str(t).map_err(|e| t!("agent-settings-invalid-json", reason = e.to_string()))?
        }
        _ => json!({}),
    };
    let merged = merge_hooks(current).map_err(|e| e.to_string())?;

    let mut backup = None;
    if !merged.added.is_empty() && !dry_run {
        if let Some(dir) = path.parent() {
            fs::create_dir_all(dir).map_err(|e| e.to_string())?;
        }
        if text.is_some() {
            let name = path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
            let copy = path.with_file_name(format!("{name}.foo-backup"));
            if !copy.exists() {
                fs::copy(path, &copy).map_err(|e| e.to_string())?;
                backup = Some(copy);
            }
        }
        let mut out = serde_json::to_string_pretty(&merged.settings).map_err(|e| e.to_string())?;
        out.push('\n');
        let tmp = path.with_extension("json.foo-tmp");
        fs::write(&tmp, out).map_err(|e| e.to_string())?;
        fs::rename(&tmp, path).map_err(|e| e.to_string())?;
    }
    Ok(Installed { path: path.to_path_buf(), added: merged.added, dry_run, backup })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn names(m: &Merged) -> Vec<&str> {
        m.added.clone()
    }

    #[test]
    fn installs_every_event_in_an_empty_settings() {
        let merged = merge_hooks(json!({})).unwrap();
        assert_eq!(merged.added.len(), EVENTS.len());
        let hooks = &merged.settings["hooks"];
        for (event, with_matcher) in EVENTS {
            let entry = &hooks[event][0];
            assert_eq!(entry["hooks"][0]["type"], "command", "{event}");
            assert_eq!(entry["hooks"][0]["command"], COMMAND, "{event}");
            assert_eq!(entry.get("matcher").is_some(), with_matcher, "{event}");
        }
        assert_eq!(hooks["PreToolUse"][0]["matcher"], "*");
    }

    #[test]
    fn is_idempotent() {
        let once = merge_hooks(json!({})).unwrap();
        let twice = merge_hooks(once.settings.clone()).unwrap();
        assert!(twice.added.is_empty());
        assert_eq!(twice.settings, once.settings);
    }

    #[test]
    fn keeps_everything_else() {
        let settings = json!({
            "model": "opus",
            "permissions": { "allow": ["Bash(ls:*)"] },
            "hooks": {
                "PreToolUse": [{ "matcher": "Bash", "hooks": [{ "type": "command", "command": "mi-auditoria" }] }],
                "UserPromptSubmit": [{ "hooks": [{ "type": "command", "command": "otro-hook" }] }],
                "Elicitation": [{ "hooks": [{ "type": "command", "command": "x" }] }]
            }
        });
        let merged = merge_hooks(settings).unwrap();
        let s = &merged.settings;
        assert_eq!(s["model"], "opus");
        assert_eq!(s["permissions"]["allow"][0], "Bash(ls:*)");
        assert_eq!(s["hooks"]["Elicitation"][0]["hooks"][0]["command"], "x");
        // Los hooks de otros quedan y el de foo se suma después.
        let pre = s["hooks"]["PreToolUse"].as_array().unwrap();
        assert_eq!(pre.len(), 2);
        assert_eq!(pre[0]["hooks"][0]["command"], "mi-auditoria");
        assert_eq!(pre[1]["hooks"][0]["command"], COMMAND);
        let prompt = s["hooks"]["UserPromptSubmit"].as_array().unwrap();
        assert_eq!((prompt.len(), prompt[0]["hooks"][0]["command"].as_str()), (2, Some("otro-hook")));
    }

    #[test]
    fn recognizes_a_hook_written_by_hand() {
        // Quien los puso a mano (con o sin `|| true`) no recibe un segundo hook.
        let settings = json!({ "hooks": {
            "Stop": [{ "hooks": [{ "type": "command", "command": "foo agent hook claude" }] }],
            "SessionEnd": [{ "hooks": [{ "type": "command", "command": "/usr/bin/foo agent hook claude || true" }] }]
        }});
        let merged = merge_hooks(settings).unwrap();
        assert!(!names(&merged).contains(&"Stop"));
        assert!(!names(&merged).contains(&"SessionEnd"));
        assert_eq!(merged.added.len(), EVENTS.len() - 2);
        assert_eq!(merged.settings["hooks"]["Stop"].as_array().unwrap().len(), 1);
    }

    #[test]
    fn a_different_foo_command_does_not_count() {
        let settings = json!({ "hooks": { "Stop": [{ "hooks": [{ "type": "command", "command": "foo agent status" }] }] } });
        let merged = merge_hooks(settings).unwrap();
        assert!(names(&merged).contains(&"Stop"));
        assert_eq!(merged.settings["hooks"]["Stop"].as_array().unwrap().len(), 2);
    }

    #[test]
    fn rejects_unexpected_shapes_without_changing_anything() {
        for bad in [
            json!([]),
            json!("texto"),
            json!({ "hooks": [] }),
            json!({ "hooks": { "Stop": "no es una lista" } }),
        ] {
            assert!(merge_hooks(bad.clone()).is_err(), "{bad}");
        }
    }
}
