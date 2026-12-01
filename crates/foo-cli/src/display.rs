//! `foo display`: los monitores y la luz nocturna, para la página «Pantalla» de Ajustes.
//!
//! - `foo display` lista los monitores (con sus modos) y el estado de la luz nocturna.
//! - `foo display set <monitor> <ajuste> <valor>` cambia un ajuste en caliente y guarda cómo estaba
//!   todo antes en `$XDG_RUNTIME_DIR/foo/display-revert.json`.
//! - `foo display revert` vuelve a eso (lo que hace la UI si no se confirma en 15 s) y
//!   `foo display keep` lo descarta (se confirmó).
//!
//! Decisiones: docs/adr/0012-display-settings-and-night-light.md.

use std::fs;
use std::path::PathBuf;

use foo_compositor::display::{self, DisplayOutput};
use foo_compositor::{connect, connect_or_detached, Change, Error};
use foo_i18n::t;
use serde::{Deserialize, Serialize};
use serde_json::json;

use crate::{night, print_json, CliError};

/// Comandos `foo display ...`. `None` si `words` no es uno de ellos.
pub fn command(words: &[&str], json: bool) -> Option<Result<(), CliError>> {
    let ["display", rest @ ..] = words else { return None };
    Some(run(rest, json))
}

fn run(args: &[&str], json: bool) -> Result<(), CliError> {
    match args {
        [] => list(json),
        ["set", output, setting, values @ ..] if !values.is_empty() => set(output, setting, values, json),
        // Apagar o prender los monitores (la inactividad, `idle.off`).
        [state @ ("off" | "on")] => power(*state == "on", json),
        ["revert"] => revert(json),
        ["keep"] => keep(json),
        _ => Err(CliError::Usage(t!("cli-display-usage"))),
    }
}

/// `foo display off|on`: apaga o prende todos los monitores (DPMS) con el compositor.
fn power(on: bool, json: bool) -> Result<(), CliError> {
    connect()?.power_outputs(on)?;
    if json {
        return print_json(&json!({ "ok": true, "on": on }));
    }
    Ok(())
}

/// Lo que se guarda antes de un `set`.
#[derive(Debug, Serialize, Deserialize)]
struct Saved {
    compositor: String,
    outputs: Vec<DisplayOutput>,
}

fn saved_path() -> PathBuf {
    std::env::var_os("XDG_RUNTIME_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(std::env::temp_dir)
        .join("foo")
        .join("display-revert.json")
}

fn save(saved: &Saved) -> Result<(), CliError> {
    let path = saved_path();
    let io = |e: std::io::Error| CliError::Compositor(Error::Io(e));
    if let Some(dir) = path.parent() {
        fs::create_dir_all(dir).map_err(io)?;
    }
    let text = serde_json::to_string(saved).map_err(Error::from)?;
    let tmp = path.with_extension("json.tmp");
    fs::write(&tmp, text).map_err(io)?;
    fs::rename(&tmp, &path).map_err(io)
}

fn load_saved() -> Option<Saved> {
    serde_json::from_str(&fs::read_to_string(saved_path()).ok()?).ok()
}

fn list(json: bool) -> Result<(), CliError> {
    let compositor = connect_or_detached()?;
    let outputs = compositor.displays()?;
    let config = foo_config::load()?;
    let tool = night::tool();
    if json {
        return print_json(&json!({
            "compositor": compositor.name(),
            "outputs": outputs,
            "night": night::status(&config, tool),
        }));
    }
    if outputs.is_empty() {
        println!("{}", t!("cli-display-none"));
    }
    for o in &outputs {
        let mark = if o.focused { '*' } else { ' ' };
        let description = o.description.clone().unwrap_or_default();
        if !o.enabled {
            println!("{mark} {:<10} {}  {description}", o.name, t!("cli-display-off"));
            continue;
        }
        let mode = o.current_mode().map(|m| format!("{}x{}", m.width, m.height)).unwrap_or_default();
        let percent = (o.scale * 100.0).round();
        let line = t!(
            "cli-display-line",
            mode = mode,
            refresh = o.refresh,
            scale = percent,
            transform = o.transform.name(),
            // Como texto: una coordenada no lleva separador de miles.
            x = o.x.to_string(),
            y = o.y.to_string()
        );
        let primary = if o.primary { format!("  {}", t!("cli-display-primary")) } else { String::new() };
        println!("{mark} {:<10} {line}  {description}{primary}", o.name);
    }
    for line in night::lines(&config, tool) {
        println!("{line}");
    }
    Ok(())
}

fn set(name: &str, setting: &str, values: &[&str], json: bool) -> Result<(), CliError> {
    // Primero lo que no depende del compositor: un error de uso no necesita uno corriendo.
    let change = Change::parse(setting, values)?;
    let compositor = connect()?;
    let before = compositor.displays()?;
    let change = display::resolve(&before, name, change)?;
    let previous = before.iter().find(|o| o.name == name).map(|o| change.previous(o)).unwrap_or_default();
    compositor.configure_output(name, &change)?;
    save(&Saved { compositor: compositor.name().to_string(), outputs: before })?;
    if json {
        return print_json(&json!({
            "ok": true,
            "output": name,
            "setting": change.setting(),
            "value": change.value(),
            "previous": previous,
        }));
    }
    let (from, to) = (value_text(&previous), value_text(&change.value()));
    println!(
        "{}",
        t!("cli-display-changed", output = name, setting = change.setting(), from = from, to = to)
    );
    Ok(())
}

/// Un valor del JSON para personas: el texto sin comillas, la posición como `X,Y`.
fn value_text(value: &serde_json::Value) -> String {
    match value {
        serde_json::Value::String(text) => text.clone(),
        serde_json::Value::Object(o) => format!("{},{}", o["x"], o["y"]),
        other => other.to_string(),
    }
}

fn revert(json: bool) -> Result<(), CliError> {
    let nothing = || CliError::Compositor(Error::InvalidArgument(t!("cli-display-nothing-to-revert")));
    let saved = load_saved().ok_or_else(nothing)?;
    let compositor = connect()?;
    if saved.compositor != compositor.name() {
        let _ = fs::remove_file(saved_path());
        return Err(nothing());
    }
    let now = compositor.displays()?;
    let plan = display::revert_plan(&saved.outputs, &now);
    // Se aplica todo lo que se pueda; si algo falla, se avisa al final y lo guardado queda para
    // probar de nuevo.
    let mut first_error = None;
    let mut done = Vec::new();
    for (name, change) in &plan {
        match compositor.configure_output(name, change) {
            Ok(()) => {
                done.push(json!({ "output": name, "setting": change.setting(), "value": change.value() }))
            }
            Err(e) => {
                first_error.get_or_insert(e);
            }
        }
    }
    if let Some(e) = first_error {
        return Err(e.into());
    }
    let _ = fs::remove_file(saved_path());
    if json {
        return print_json(&json!({ "ok": true, "reverted": done }));
    }
    println!("{}", t!("cli-display-reverted", count = done.len()));
    Ok(())
}

fn keep(json: bool) -> Result<(), CliError> {
    let had = saved_path().exists();
    let _ = fs::remove_file(saved_path());
    if json {
        return print_json(&json!({ "ok": true, "discarded": had }));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn usage_errors_need_no_compositor() {
        foo_i18n::set_language("es");
        assert!(matches!(run(&["set", "DP-1", "scale"], true), Err(CliError::Usage(_))));
        assert!(matches!(run(&["rotate"], true), Err(CliError::Usage(_))));
        let err = run(&["set", "DP-1", "scale", "nine"], true).err().unwrap();
        assert_eq!((err.kind(), err.exit_code()), ("invalid_argument", 2));
    }

    #[test]
    fn values_for_people() {
        assert_eq!(value_text(&json!("1920x1080@60.000")), "1920x1080@60.000");
        assert_eq!(value_text(&json!({"x": 1920, "y": 0})), "1920,0");
        assert_eq!(value_text(&json!(1.25)), "1.25");
        assert_eq!(value_text(&json!(true)), "true");
    }
}
