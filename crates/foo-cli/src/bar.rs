//! `foo bar`: qué módulos van en la barra y en qué orden.
//!
//! Lee y escribe la configuración (`bar.layout.*`): no necesita `food` ni un compositor. La UI se
//! entera sola porque `food` avisa cuando cambia el archivo. Es lo mismo que hace el editor de la
//! ventana de ajustes al arrastrar. Decisiones: docs/adr/0030-ajustes-y-orden-de-la-barra.md.

use foo_config::Error as ConfigError;
use foo_config::{BarLayout, BarSection, BAR_MODULES};
use foo_i18n::t;
use serde_json::json;

use crate::{print_json, CliError};

/// Comandos `foo bar ...`. `None` si `words` no es uno de ellos.
pub fn command(words: &[&str], json: bool) -> Option<Result<(), CliError>> {
    let ["bar", rest @ ..] = words else { return None };
    Some(run(rest, json))
}

fn invalid(message: String) -> CliError {
    CliError::Config(ConfigError::Invalid(message))
}

fn run(args: &[&str], json: bool) -> Result<(), CliError> {
    match args {
        [] | ["layout"] => layout(json),
        ["modules"] => modules(json),
        ["move", id, section] => move_module(id, section, None, json),
        ["move", id, section, position] => {
            // La posición se cuenta desde 1, como la ve una persona.
            let n = position
                .parse::<usize>()
                .ok()
                .filter(|n| *n >= 1)
                .ok_or_else(|| invalid(t!("cli-bar-position-invalid", value = *position)))?;
            move_module(id, section, Some(n - 1), json)
        }
        ["reset"] => {
            let config = foo_config::modify_in(&foo_config::path(), |c| c.bar.layout = BarLayout::default())?;
            show(&config.bar.layout, json)
        }
        _ => Err(CliError::Usage(t!("cli-bar-usage"))),
    }
}

fn layout_json(layout: &BarLayout) -> serde_json::Value {
    json!({
        "start": layout.start,
        "center": layout.center,
        "end": layout.end,
        "hidden": layout.hidden(),
    })
}

fn show(layout: &BarLayout, json: bool) -> Result<(), CliError> {
    if json {
        return print_json(&layout_json(layout));
    }
    for (name, list) in [
        (t!("cli-bar-section-start"), layout.start.clone()),
        (t!("cli-bar-section-center"), layout.center.clone()),
        (t!("cli-bar-section-end"), layout.end.clone()),
        (t!("cli-bar-section-hidden"), layout.hidden()),
    ] {
        println!("{name:<8} {}", if list.is_empty() { "-".to_string() } else { list.join(" ") });
    }
    Ok(())
}

fn layout(json: bool) -> Result<(), CliError> {
    show(&foo_config::load()?.bar.layout, json)
}

fn modules(json: bool) -> Result<(), CliError> {
    let layout = foo_config::load()?.bar.layout;
    if json {
        let list: Vec<_> = BAR_MODULES
            .iter()
            .map(|(id, _)| {
                // La descripción siempre fue texto para personas: va traducida, como antes iba en español.
                let description = foo_config::bar_module_description(id).unwrap_or_default();
                json!({ "id": id, "description": description, "section": layout.section_of(id).name() })
            })
            .collect();
        return print_json(&json!({ "modules": list }));
    }
    for (id, _) in BAR_MODULES {
        let description = foo_config::bar_module_description(id).unwrap_or_default();
        println!("{id:<14} {:<8} {description}", layout.section_of(id).name());
    }
    Ok(())
}

fn move_module(id: &str, section: &str, index: Option<usize>, json: bool) -> Result<(), CliError> {
    let to = BarSection::from_name(section)
        .ok_or_else(|| invalid(t!("cli-bar-section-invalid", section = section)))?;
    // Se prueba primero en una copia: un movimiento que no vale no reescribe el archivo.
    foo_config::load()?.bar.layout.move_module(id, to, index)?;
    let config = foo_config::modify_in(&foo_config::path(), |c| {
        let _ = c.bar.layout.move_module(id, to, index);
    })?;
    show(&config.bar.layout, json)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_layout_json_lists_the_four_places() {
        let mut layout = BarLayout::default();
        layout.move_module("cpu", BarSection::Hidden, None).unwrap();
        let value = layout_json(&layout);
        assert_eq!(value["hidden"], json!(["cpu"]));
        assert_eq!(value["center"], json!(["clock"]));
        assert!(value["start"].as_array().unwrap().iter().any(|m| m == "launcher"));
    }
}
