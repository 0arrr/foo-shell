//! `foo theme`: los temas de colores.
//!
//! Lee y escribe la configuración (`theme.name`, `theme.accent`...): no necesita `food` ni un
//! compositor. La UI se entera sola porque `food` avisa cuando cambia el archivo. Decisiones:
//! docs/adr/0025-themes.md.

use foo_config::theme::{self, Resolved};
use foo_config::Error as ConfigError;
use foo_config::ThemeStyle;
use foo_i18n::t;
use serde_json::json;

use crate::{print_json, CliError};

/// Comandos `foo theme ...`. `None` si `words` no es uno de ellos.
pub fn command(words: &[&str], json: bool) -> Option<Result<(), CliError>> {
    let ["theme", rest @ ..] = words else { return None };
    Some(run(rest, json))
}

fn invalid(message: String) -> CliError {
    CliError::Config(ConfigError::Invalid(message))
}

fn run(args: &[&str], json: bool) -> Result<(), CliError> {
    match args {
        [] | ["get"] => show(json),
        ["list"] => list(json),
        ["set", name] => {
            // Que exista (de foo o propio) y se pueda leer, antes de guardarlo.
            theme::load(name)?;
            let name = name.to_string();
            foo_config::modify_in(&foo_config::path(), |c| c.theme.name = name)?;
            done(json)
        }
        ["color", key, value] => {
            if !theme::KEYS.contains(key) {
                let keys = theme::KEYS.join(", ");
                return Err(invalid(t!("cli-theme-color-invalid", key = *key, keys = keys)));
            }
            let value = if *value == "reset" { String::new() } else { value.to_string() };
            foo_config::set_in(&foo_config::path(), &format!("theme.{key}"), &json!(value).to_string())?;
            done(json)
        }
        ["auto"] => {
            let on = foo_config::load()?.theme.auto;
            if json {
                return print_json(&json!({ "auto": on }));
            }
            println!("{}", if on { "on" } else { "off" });
            Ok(())
        }
        ["auto", state @ ("on" | "off")] => {
            let on = *state == "on";
            let config = foo_config::modify_in(&foo_config::path(), |c| c.theme.auto = on)?;
            // Generar la paleta ahora (queda en el caché) para avisar de una vez si algo falla.
            if let (true, Some(error)) = (on, theme::resolve(&config).error) {
                eprintln!("foo: {}", t!("cli-auto-colors-failed", error = error.to_string()));
            }
            done(json)
        }
        ["mode", mode @ ("dark" | "light" | "auto")] => {
            foo_config::set_in(&foo_config::path(), "theme.mode", &json!(mode).to_string())?;
            done(json)
        }
        // El estilo visual de toda la UI (`theme.style`): material, glass o pixel. ADR 0044.
        ["style"] => {
            let style = foo_config::load()?.theme.style.id();
            if json {
                return print_json(&json!({ "style": style }));
            }
            println!("{style}");
            Ok(())
        }
        ["style", "list"] => {
            let current = foo_config::load()?.theme.style;
            let styles: Vec<&str> = ThemeStyle::ALL.iter().map(|s| s.id()).collect();
            if json {
                return print_json(&json!({ "styles": styles, "current": current.id() }));
            }
            for style in ThemeStyle::ALL {
                let mark = if style == current { "*" } else { " " };
                let description = match style {
                    ThemeStyle::Material => t!("cli-theme-style-material"),
                    ThemeStyle::Glass => t!("cli-theme-style-glass"),
                    ThemeStyle::Pixel => t!("cli-theme-style-pixel"),
                };
                println!("{mark} {:<10} {description}", style.id());
            }
            Ok(())
        }
        ["style", id] => {
            let id = if *id == "reset" { ThemeStyle::default().id() } else { id };
            let Some(style) = ThemeStyle::from_id(id) else {
                let styles = ThemeStyle::ALL.map(|s| s.id()).join(", ");
                return Err(invalid(t!("cli-theme-style-invalid", value = id, styles = styles)));
            };
            foo_config::modify_in(&foo_config::path(), |c| c.theme.style = style)?;
            done(json)
        }
        ["radius"] => {
            let radius = foo_config::load()?.theme.radius;
            if json {
                return print_json(&json!({ "radius": radius }));
            }
            println!("{radius}");
            Ok(())
        }
        ["radius", px] => {
            // El redondeo de las esquinas de las ventanas (0 a 32 px); se escribe de una vez para niri.
            foo_config::set_in(&foo_config::path(), "theme.radius", px)?;
            done(json)
        }
        ["font"] => {
            let font = foo_config::load()?.theme.font;
            if json {
                return print_json(&json!({ "font": font }));
            }
            println!("{font}");
            Ok(())
        }
        ["font", family @ ..] if !family.is_empty() => {
            // `foo theme font JetBrains Mono` (sin comillas) también vale; `reset` vuelve a la de siempre.
            let family = family.join(" ");
            let family = if family == "reset" { theme::DEFAULT_FONT.to_string() } else { family };
            foo_config::set_in(&foo_config::path(), "theme.font", &json!(family).to_string())?;
            done(json)
        }
        // La tipografía monoespaciada de las terminales y el código. Vacía: foo no opina (`reset`).
        ["mono-font"] => {
            let font = foo_config::load()?.theme.mono_font;
            if json {
                return print_json(&json!({ "mono_font": font }));
            }
            println!("{}", if font.is_empty() { t!("cli-theme-mono-font-unset") } else { font });
            Ok(())
        }
        // Las familias monoespaciadas que hay instaladas (las que ve `fc-list`), para elegir una.
        ["mono-font", "list"] => {
            let fonts = theme::installed_mono_fonts();
            if json {
                return print_json(&json!({ "fonts": fonts }));
            }
            for font in fonts {
                println!("{font}");
            }
            Ok(())
        }
        ["mono-font", family @ ..] if !family.is_empty() => {
            // `foo theme mono-font JetBrains Mono` (sin comillas) también vale; `reset` la deja sin elegir.
            let family = family.join(" ");
            let family = if family == "reset" { theme::DEFAULT_MONO_FONT.to_string() } else { family };
            foo_config::set_in(&foo_config::path(), "theme.mono_font", &json!(family).to_string())?;
            done(json)
        }
        ["reset"] => {
            foo_config::modify_in(&foo_config::path(), |c| c.theme = Default::default())?;
            done(json)
        }
        // Escribe ahora los colores para niri, Zen y las apps de `theme.targets` (también con `theme.apps`
        // apagado: se pidió a mano) y recarga kitty si cambió su archivo.
        ["export"] => {
            let now = resolved()?;
            let report = foo_config::export::export_now(&foo_config::load()?.theme, &now.colors);
            if json {
                return print_json(&report);
            }
            if report.written.is_empty() && report.errors.is_empty() {
                println!("{}", t!("cli-theme-export-unchanged"));
            }
            for file in &report.written {
                println!("{}", t!("cli-theme-export-written", file = file.to_string()));
            }
            for app in &report.reloaded {
                println!("{}", t!("cli-theme-export-reloaded", app = app.to_string()));
            }
            for error in &report.errors {
                eprintln!("foo: {}", t!("cli-theme-export-write-failed", error = error.to_string()));
            }
            if report.errors.is_empty() {
                Ok(())
            } else {
                let message = t!("cli-theme-export-some-failed");
                Err(CliError::Config(foo_config::Error::Io(std::io::Error::other(message))))
            }
        }
        // El esquema claro u oscuro de GNOME (gsettings), según el tema: solo cuando se pide.
        ["color-scheme"] => {
            let now = resolved()?;
            let scheme = foo_config::export::set_color_scheme(&now.colors).map_err(|e| {
                CliError::Config(foo_config::Error::Io(std::io::Error::other(t!(
                    "cli-theme-color-scheme-failed",
                    error = e.to_string()
                ))))
            })?;
            if json {
                return print_json(&json!({ "color_scheme": scheme }));
            }
            println!("{}", t!("cli-theme-color-scheme-set", scheme = scheme));
            Ok(())
        }
        ["set"] | ["color"] | ["color", _] | ["mode"] | ["mode", _] | ["auto", _] => {
            Err(CliError::Usage(t!("cli-theme-usage")))
        }
        _ => Err(CliError::Usage(t!("cli-theme-usage"))),
    }
}

fn resolved() -> Result<Resolved, CliError> {
    Ok(theme::resolve(&foo_config::load()?))
}

/// Después de un cambio: muestra el tema que quedó.
fn done(json: bool) -> Result<(), CliError> {
    let now = resolved()?;
    // Los mismos colores para niri, Zen, GTK, Qt y las terminales (solo escribe lo que cambió).
    if let Ok(config) = foo_config::load() {
        let _ = foo_config::export::apply(&config, &now);
    }
    if json {
        return print_json(&now);
    }
    Ok(())
}

fn show(json: bool) -> Result<(), CliError> {
    let now = resolved()?;
    if json {
        return print_json(&now);
    }
    match (&now.source[..], &now.image) {
        ("wallpaper", Some(image)) => {
            println!(
                "{}",
                t!("cli-theme-from-wallpaper", name = now.name.as_str(), image = image.to_string())
            )
        }
        _ => println!("{}", now.name),
    }
    let style = foo_config::load().map(|c| c.theme.style).unwrap_or_default();
    println!("  {}", t!("cli-theme-style", style = style.id()));
    println!(
        "  {}",
        t!("cli-theme-font", font = foo_config::load().map(|c| c.theme.font).unwrap_or_default())
    );
    let mono = foo_config::load().map(|c| c.theme.mono_font).unwrap_or_default();
    let mono = if mono.is_empty() { t!("cli-theme-mono-font-unset") } else { mono };
    println!("  {}", t!("cli-theme-mono-font", font = mono));
    for key in theme::KEYS {
        let mark = if now.overridden.iter().any(|k| k == key) {
            format!(" {}", t!("cli-theme-overridden"))
        } else {
            String::new()
        };
        println!("  {key:<8} {}{mark}", now.colors.get(key).unwrap_or_default());
    }
    if let Some(error) = &now.error {
        eprintln!("foo: {}", t!("cli-theme-fallback", error = error.to_string()));
    }
    Ok(())
}

fn list(json: bool) -> Result<(), CliError> {
    let all = theme::list();
    if json {
        return print_json(&all);
    }
    let current = resolved()?.name;
    for info in all {
        let mark = if info.name == current { "*" } else { " " };
        let origin = if info.builtin { String::new() } else { format!(" {}", t!("cli-theme-custom")) };
        println!("{mark} {:<18} {}{origin}", info.name, info.description);
    }
    Ok(())
}
