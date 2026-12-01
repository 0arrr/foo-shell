//! `foo night`: la luz nocturna. Solo lee y cambia la configuración (`night.*`); la herramienta que
//! pinta la pantalla (wlsunset, gammastep o hyprsunset) la mantiene corriendo `food`, que se entera
//! del cambio solo. Decisiones: docs/adr/0012-display-settings-and-night-light.md.

use foo_compositor::Kind;
use foo_config::night::{self, MAX_TEMPERATURE, MIN_TEMPERATURE};
use foo_config::{Config, Error as ConfigError};
use foo_i18n::t;
use foo_system::night::{detect, Tool};
use serde_json::{json, Value};

use crate::{print_json, CliError};

/// Comandos `foo night ...`. `None` si `words` no es uno de ellos.
pub fn command(words: &[&str], json: bool) -> Option<Result<(), CliError>> {
    let ["night", rest @ ..] = words else { return None };
    Some(run(rest, json))
}

fn run(args: &[&str], json: bool) -> Result<(), CliError> {
    match args {
        [] | ["status"] => show(&foo_config::load()?, json),
        ["on"] => change(json, |c| c.night.enabled = true),
        ["off"] => change(json, |c| c.night.enabled = false),
        ["toggle"] => change(json, |c| c.night.enabled = !c.night.enabled),
        ["temp" | "temperature", value] => {
            let kelvin = value
                .trim_end_matches(['K', 'k'])
                .parse::<u32>()
                .ok()
                .filter(|k| (MIN_TEMPERATURE..=MAX_TEMPERATURE).contains(k))
                .ok_or_else(|| {
                    CliError::Config(ConfigError::Invalid(t!(
                        "cli-night-temperature-invalid",
                        min = MIN_TEMPERATURE,
                        max = MAX_TEMPERATURE,
                        value = *value
                    )))
                })?;
            change(json, |c| c.night.temperature = kelvin)
        }
        ["auto", "on"] => change(json, |c| c.night.auto = true),
        ["auto", "off"] => change(json, |c| c.night.auto = false),
        _ => Err(CliError::Usage(t!("cli-night-usage"))),
    }
}

fn change(json: bool, edit: impl FnOnce(&mut Config)) -> Result<(), CliError> {
    let config = foo_config::modify_in(&foo_config::path(), edit)?;
    show(&config, json)
}

/// La herramienta instalada para esta sesión (hyprsunset solo cuenta en Hyprland).
pub fn tool() -> Option<Tool> {
    let hyprland = foo_compositor::detect() == Some(Kind::Hyprland);
    detect(std::env::var_os("PATH").as_deref(), hyprland)
}

/// El estado de la luz nocturna, con la forma de `night` en `foo display --json` y `foo night --json`.
pub fn status(config: &Config, tool: Option<Tool>) -> Value {
    let location = night::location(config);
    json!({
        "available": tool.is_some(),
        "tool": tool.map(Tool::name),
        "enabled": config.night.enabled,
        "temperature": config.night.temperature,
        "auto": config.night.auto,
        "latitude": location.map(|l| l.0),
        "longitude": location.map(|l| l.1),
        "location_source": location.map(|l| l.2.name()),
    })
}

fn show(config: &Config, json: bool) -> Result<(), CliError> {
    let tool = tool();
    if json {
        return print_json(&status(config, tool));
    }
    for line in lines(config, tool) {
        println!("{line}");
    }
    Ok(())
}

/// El estado para personas, una línea por dato (lo usa también `foo display`).
pub fn lines(config: &Config, tool: Option<Tool>) -> Vec<String> {
    let n = &config.night;
    let mut out = vec![if n.enabled {
        t!("cli-night-on", temperature = n.temperature)
    } else {
        t!("cli-night-off", temperature = n.temperature)
    }];
    if n.auto {
        out.push(match night::location(config) {
            // Como texto: `-34.6`, sin la coma decimal del idioma (se confundiría con la que separa).
            Some((latitude, longitude, source)) => t!(
                "cli-night-auto-location",
                latitude = latitude.to_string(),
                longitude = longitude.to_string(),
                source = source.name()
            ),
            None => t!("cli-night-auto-fixed"),
        });
    }
    out.push(match tool {
        Some(tool) => t!("cli-night-tool", tool = tool.name()),
        None => t!("cli-night-no-tool"),
    });
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn status_has_the_contract_fields() {
        let mut config = Config::default();
        let off = status(&config, None);
        assert_eq!(
            off,
            json!({
                "available": false, "tool": null, "enabled": false, "temperature": 4500, "auto": false,
                "latitude": null, "longitude": null, "location_source": null
            })
        );
        config.night.enabled = true;
        config.night.auto = true;
        config.night.latitude = Some(-34.6);
        config.night.longitude = Some(-58.4);
        let on = status(&config, Some(Tool::Wlsunset));
        assert_eq!(on["tool"], json!("wlsunset"));
        assert_eq!((on["available"].clone(), on["enabled"].clone()), (json!(true), json!(true)));
        assert_eq!((on["latitude"].clone(), on["location_source"].clone()), (json!(-34.6), json!("night")));
    }

    #[test]
    fn rejects_bad_temperatures_before_writing() {
        foo_i18n::set_language("es");
        for bad in ["2499", "7000", "warm", "-1"] {
            let err = run(&["temp", bad], true).expect_err("tiene que fallar");
            assert_eq!(err.kind(), "invalid_config", "{bad}");
        }
        assert!(matches!(run(&["auto", "maybe"], true), Err(CliError::Usage(_))));
        assert!(matches!(run(&["dim"], true), Err(CliError::Usage(_))));
    }
}
