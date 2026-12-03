//! `foo bar`: qué módulos van en la barra y en qué orden.
//!
//! Lee y escribe la configuración: no necesita `food` ni un compositor. Con la barra del diseño
//! (`modular` o `solid`, arriba) trabaja sobre `bar.modules`; con la de antes (`fill`, `notch` u otro
//! borde), sobre `bar.layout.*`: cada barra lee solo el suyo (ADR 0033). La UI se entera sola porque
//! `food` avisa cuando cambia el archivo. Es lo mismo que hace el editor de la ventana de ajustes al
//! arrastrar. Decisiones: docs/adr/0030-ajustes-y-orden-de-la-barra.md.

use foo_config::Error as ConfigError;
use foo_config::{Bar, BarLayout, BarModules, BarSection, BAR_MODULES, DESIGN_MODULES};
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
            let config = foo_config::modify_in(&foo_config::path(), |c| {
                if c.bar.uses_design() {
                    c.bar.modules = BarModules::default();
                } else {
                    c.bar.layout = BarLayout::default();
                }
            })?;
            show(&Places::of(&config.bar), json)
        }
        _ => Err(CliError::Usage(t!("cli-bar-usage"))),
    }
}

/// Dónde está cada módulo, de la barra que se está dibujando: la del diseño (`bar.modules`, con los
/// grupos aplanados) o la de antes (`bar.layout`).
struct Places {
    design: bool,
    start: Vec<String>,
    center: Vec<String>,
    end: Vec<String>,
    hidden: Vec<String>,
}

impl Places {
    fn of(bar: &Bar) -> Self {
        if bar.uses_design() {
            let flat = |groups: &[Vec<String>]| groups.iter().flatten().cloned().collect::<Vec<_>>();
            Places {
                design: true,
                start: flat(&bar.modules.left),
                center: flat(&bar.modules.center),
                end: flat(&bar.modules.right),
                hidden: bar.modules.hidden(),
            }
        } else {
            Places::from(&bar.layout)
        }
    }

    fn section_of(&self, id: &str) -> BarSection {
        let has = |list: &Vec<String>| list.iter().any(|m| m == id);
        if has(&self.start) {
            BarSection::Start
        } else if has(&self.center) {
            BarSection::Center
        } else if has(&self.end) {
            BarSection::End
        } else {
            BarSection::Hidden
        }
    }
}

impl From<&BarLayout> for Places {
    fn from(layout: &BarLayout) -> Self {
        Places {
            design: false,
            start: layout.start.clone(),
            center: layout.center.clone(),
            end: layout.end.clone(),
            hidden: layout.hidden(),
        }
    }
}

fn layout_json(places: &Places) -> serde_json::Value {
    // `design` (nuevo) dice de cuál de las dos barras son las listas.
    json!({
        "start": places.start,
        "center": places.center,
        "end": places.end,
        "hidden": places.hidden,
        "design": places.design,
    })
}

fn show(places: &Places, json: bool) -> Result<(), CliError> {
    if json {
        return print_json(&layout_json(places));
    }
    for (name, list) in [
        (t!("cli-bar-section-start"), places.start.clone()),
        (t!("cli-bar-section-center"), places.center.clone()),
        (t!("cli-bar-section-end"), places.end.clone()),
        (t!("cli-bar-section-hidden"), places.hidden.clone()),
    ] {
        println!("{name:<8} {}", if list.is_empty() { "-".to_string() } else { list.join(" ") });
    }
    Ok(())
}

fn layout(json: bool) -> Result<(), CliError> {
    show(&Places::of(&foo_config::load()?.bar), json)
}

fn modules(json: bool) -> Result<(), CliError> {
    let bar = foo_config::load()?.bar;
    let places = Places::of(&bar);
    let ids: Vec<&str> = if places.design {
        DESIGN_MODULES.to_vec()
    } else {
        BAR_MODULES.iter().map(|(id, _)| *id).collect()
    };
    // La descripción siempre fue texto para personas: va traducida, como antes iba en español.
    let description = |id: &str| -> String {
        if places.design {
            foo_i18n::tr(&format!("settings-bar-mod-{id}"), &[])
        } else {
            foo_config::bar_module_description(id).unwrap_or_default()
        }
    };
    if json {
        let list: Vec<_> = ids
            .iter()
            .map(|id| {
                json!({ "id": id, "description": description(id), "section": places.section_of(id).name() })
            })
            .collect();
        return print_json(&json!({ "modules": list }));
    }
    for id in ids {
        println!("{id:<14} {:<8} {}", places.section_of(id).name(), description(id));
    }
    Ok(())
}

fn move_module(id: &str, section: &str, index: Option<usize>, json: bool) -> Result<(), CliError> {
    let to = BarSection::from_name(section)
        .ok_or_else(|| invalid(t!("cli-bar-section-invalid", section = section)))?;
    // Se prueba primero en una copia: un movimiento que no vale no reescribe el archivo.
    let mut probe = foo_config::load()?.bar;
    if probe.uses_design() {
        probe.modules.move_module(id, to, index)?;
    } else {
        probe.layout.move_module(id, to, index)?;
    }
    // Lo que cambia es la lista que lee la barra que se dibuja: `bar.modules` o `bar.layout`.
    let config = foo_config::modify_in(&foo_config::path(), |c| {
        if c.bar.uses_design() {
            let _ = c.bar.modules.move_module(id, to, index);
        } else {
            let _ = c.bar.layout.move_module(id, to, index);
        }
    })?;
    show(&Places::of(&config.bar), json)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_layout_json_lists_the_four_places() {
        let mut layout = BarLayout::default();
        layout.move_module("cpu", BarSection::Hidden, None).unwrap();
        let value = layout_json(&Places::from(&layout));
        assert_eq!(value["hidden"], json!(["cpu"]));
        assert_eq!(value["design"], json!(false));
        assert_eq!(value["center"], json!(["clock"]));
        assert!(value["start"].as_array().unwrap().iter().any(|m| m == "launcher"));
    }

    #[test]
    fn the_design_bar_flattens_its_groups_and_says_so() {
        let bar = Bar::default();
        let value = layout_json(&Places::of(&bar));
        assert_eq!(value["design"], json!(true));
        assert_eq!(value["center"], json!(["clock", "weather"]));
        assert_eq!(value["hidden"], json!([]));
        assert!(value["start"].as_array().unwrap().iter().any(|m| m == "launcher"));
    }
}
