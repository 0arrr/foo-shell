//! La configuración de niri que deja foo (ADR 0005): tres archivos incluidos al final del `config.kdl`
//! de la persona, sin teclas repetidas.
//!
//! Lo usan `fooos setup` (sobre la config que ya hay) y `fooos install` (sobre la de niri por
//! defecto). Lo que se hace con `config.kdl`:
//! - se comentan los atajos cuyas teclas define `foo-binds.kdl` (niri no arranca con una tecla
//!   repetida), también los de varias líneas;
//! - se comenta `spawn-at-startup "waybar"` (foo trae su barra) y los `include` viejos de foo y de Fu;
//! - se agregan los `include` de foo al final (lo incluido después pisa lo de arriba).
//!
//! Nada se borra: las líneas quedan comentadas con `// foo:` y hay una copia del original. Correrlo
//! de nuevo no cambia nada.

use std::collections::BTreeSet;
use std::fs;
use std::io::Write;
use std::path::Path;

/// Los archivos de foo, en el orden en que se incluyen.
pub const FILES: [&str; 3] = ["foo-layout.kdl", "foo-rules.kdl", "foo-binds.kdl"];

/// Lo que se comenta en `config.kdl`: lo reemplaza foo.
const REPLACED_INCLUDES: [&str; 4] = ["foo.kdl", "foo-windows.kdl", "foo-power.kdl", "fu.kdl"];

const MARK: &str = "// foo: ";

/// La primera línea de la config que crea `food` cuando no hay una (ADR 0026; el mismo texto que
/// `foo_config::export::NIRI_CONFIG_MARK`, una prueba de `foo-config` los compara). Esa config no es de la
/// persona: se rehace desde la de niri por defecto, como si no hubiera ninguna.
const CREATED_BY_FOOD: &str = "// foo: created by food";

/// Una tecla normalizada: los modificadores en minúsculas y ordenados (`Ctrl+Mod+X` = `Mod+Ctrl+X`).
fn normalize(key: &str) -> String {
    let parts: Vec<&str> = key.split('+').collect();
    let (last, mods) = parts.split_last().unwrap_or((&"", &[]));
    let mut mods: Vec<String> = mods.iter().map(|m| m.to_lowercase()).collect();
    mods.sort();
    mods.push(last.to_lowercase());
    mods.join("+")
}

/// La tecla de una línea de un bloque `binds` (`Mod+Q repeat=false { close-window; }` → `Mod+Q`).
fn bind_key(line: &str) -> Option<&str> {
    let code = line.split("//").next()?.trim();
    let first = code.split_whitespace().next()?;
    let ok = code.contains('{') && first.chars().all(|c| c.is_ascii_alphanumeric() || c == '+' || c == '_');
    ok.then_some(first)
}

fn braces(line: &str) -> i32 {
    let code = line.split("//").next().unwrap_or("");
    code.matches('{').count() as i32 - code.matches('}').count() as i32
}

/// Las teclas que define un archivo con un bloque `binds`.
pub fn keys(binds_kdl: &str) -> BTreeSet<String> {
    let mut keys = BTreeSet::new();
    let mut depth = 0;
    let mut inside = false;
    for line in binds_kdl.lines() {
        let code = line.split("//").next().unwrap_or("").trim();
        if !inside && code.starts_with("binds") && code.ends_with('{') {
            inside = true;
            depth = 1;
            continue;
        }
        if inside {
            if depth == 1 {
                if let Some(key) = bind_key(line) {
                    keys.insert(normalize(key));
                }
            }
            depth += braces(line);
            if depth <= 0 {
                inside = false;
            }
        }
    }
    keys
}

/// El resultado de [`merge`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Merged {
    pub text: String,
    /// Las teclas comentadas, como estaban escritas.
    pub dropped: Vec<String>,
    /// Si cambió algo respecto de la config que llegó.
    pub changed: bool,
}

fn includes_line(file: &str) -> String {
    format!("include \"{file}\"")
}

fn is_active(line: &str) -> bool {
    !line.trim_start().starts_with("//")
}

/// Arma la config de niri: `config` sin lo que pisa foo, más los `include` de foo. `export_file` es
/// el archivo con los colores del tema (`~/.config/foo/export/niri.kdl`), si existe.
pub fn merge(config: &str, foo_binds: &str, export_file: Option<&str>) -> Merged {
    let ours = keys(foo_binds);
    let mut out: Vec<String> = Vec::new();
    let mut dropped = Vec::new();
    let mut changed = false;
    let mut in_binds = false;
    let mut depth = 0;
    // Un atajo de varias líneas que se está comentando: cuántas llaves faltan cerrar.
    let mut commenting = 0;

    for line in config.lines() {
        let code = line.split("//").next().unwrap_or("").trim();
        if commenting > 0 {
            commenting += braces(line);
            out.push(format!("{MARK}{}", line.trim_start()));
            depth += braces(line);
            continue;
        }
        if !in_binds && is_active(line) && code.starts_with("binds") && code.ends_with('{') {
            in_binds = true;
            depth = 1;
            out.push(line.to_string());
            continue;
        }
        if in_binds {
            if depth == 1 && is_active(line) {
                if let Some(key) = bind_key(line).filter(|k| ours.contains(&normalize(k))) {
                    dropped.push(key.to_string());
                    changed = true;
                    let open = braces(line);
                    out.push(format!("{MARK}{}", line.trim_start()));
                    if open > 0 {
                        commenting = open;
                        depth += open;
                    }
                    continue;
                }
            }
            depth += braces(line);
            if depth <= 0 {
                in_binds = false;
            }
            out.push(line.to_string());
            continue;
        }
        let replaced_include =
            code.strip_prefix("include \"").and_then(|r| r.strip_suffix('"')).is_some_and(|path| {
                let name = path.rsplit('/').next().unwrap_or(path);
                REPLACED_INCLUDES.contains(&name) || path.ends_with("/fu/export/niri.kdl")
            });
        let waybar = code.starts_with("spawn-at-startup") && code.contains("\"waybar\"");
        if is_active(line) && (replaced_include || waybar) {
            changed = true;
            out.push(format!("{MARK}{}", line.trim_start()));
            continue;
        }
        out.push(line.to_string());
    }

    let mut wanted: Vec<String> = FILES.iter().map(|f| includes_line(f)).collect();
    if let Some(export) = export_file {
        wanted.push(includes_line(export));
    }
    let present: Vec<&str> = out.iter().map(|l| l.trim()).filter(|l| is_active(l)).collect();
    let missing: Vec<&String> = wanted.iter().filter(|w| !present.contains(&w.as_str())).collect();
    let mut text = out.join("\n");
    if !missing.is_empty() {
        changed = true;
        // Lo que se escribe en los archivos de la persona va en inglés (no depende del idioma de fooos).
        text.push_str("\n\n// foo: layout, window rules and shortcuts, added by fooos (a previous config.kdl is kept as config.kdl.foo-backup).\n");
        for line in missing {
            text.push_str(line);
            text.push('\n');
        }
    } else {
        text.push('\n');
    }
    Merged { text, dropped, changed }
}

/// Deja la config de niri de foo en `niri_dir` (`~/.config/niri`): copia los tres archivos de
/// `share/compositors/niri/`, y escribe `config.kdl` (desde el que hay o, si no hay, desde
/// `default_config`) con copia del original. Devuelve las teclas comentadas.
pub fn apply(
    niri_dir: &Path,
    share: &Path,
    default_config: &Path,
    export_file: &Path,
    out: &mut dyn Write,
) -> std::io::Result<Vec<String>> {
    fs::create_dir_all(niri_dir)?;
    for file in FILES {
        fs::copy(share.join("compositors/niri").join(file), niri_dir.join(file))?;
    }
    let config = niri_dir.join("config.kdl");
    let (base, existed) = match fs::read_to_string(&config) {
        Ok(text) if !text.starts_with(CREATED_BY_FOOD) => (text, true),
        // La creó `food`: se guarda la copia igual y se arma desde la de niri por defecto.
        Ok(_) => {
            let backup = niri_dir.join("config.kdl.foo-backup");
            if !backup.exists() {
                fs::copy(&config, &backup)?;
            }
            (fs::read_to_string(default_config).unwrap_or_default(), false)
        }
        Err(_) => (fs::read_to_string(default_config).unwrap_or_default(), false),
    };
    let binds = fs::read_to_string(niri_dir.join("foo-binds.kdl"))?;
    let export = export_file.exists().then(|| export_file.display().to_string());
    let merged = merge(&base, &binds, export.as_deref());
    if existed && !merged.changed {
        writeln!(out, "  {}", t!("installer-niri-config-already", path = config.display().to_string()))?;
        return Ok(vec![]);
    }
    if existed {
        let backup = niri_dir.join("config.kdl.foo-backup");
        if !backup.exists() {
            fs::copy(&config, &backup)?;
        }
    }
    let tmp = niri_dir.join("config.kdl.foo-tmp");
    fs::write(&tmp, &merged.text)?;
    fs::rename(&tmp, &config)?;
    writeln!(out, "  {}", t!("installer-niri-config-done", path = config.display().to_string()))?;
    if !merged.dropped.is_empty() {
        writeln!(out, "  {}", t!("installer-niri-binds-dropped", keys = merged.dropped.join(", ")))?;
    }
    if export.is_none() {
        writeln!(out, "  {}", t!("installer-niri-config-no-theme"))?;
    }
    Ok(merged.dropped)
}

#[cfg(test)]
mod tests {
    use super::*;

    const BINDS: &str = "binds {\n    Mod+Q { close-window; }\n    Mod+T { toggle-window-floating; }\n    Ctrl+Mod+1 { move-column-to-workspace 1; }\n}\n";

    #[test]
    fn keys_are_normalized() {
        let k = keys(BINDS);
        assert!(k.contains("mod+q") && k.contains("ctrl+mod+1"), "{k:?}");
        assert_eq!(normalize("Mod+Ctrl+1"), normalize("Ctrl+Mod+1"));
    }

    #[test]
    fn conflicting_binds_waybar_and_old_includes_are_commented_and_ours_added() {
        let config = "spawn-at-startup \"waybar\"\nbinds {\n    Mod+Q { close-window; }\n    Mod+Ctrl+1 { move-column-to-workspace 1; }\n    Mod+T hotkey-overlay-title=\"x\" {\n        spawn \"alacritty\";\n    }\n    Mod+D { spawn \"fuzzel\"; }\n}\ninclude \"fu.kdl\"\ninclude \"/home/u/.config/fu/export/niri.kdl\"\n";
        let m = merge(config, BINDS, Some("/home/u/.config/foo/export/niri.kdl"));
        assert!(m.changed);
        assert_eq!(m.dropped, ["Mod+Q", "Mod+Ctrl+1", "Mod+T"]);
        assert!(m.text.contains("// foo: spawn-at-startup \"waybar\""), "{}", m.text);
        assert!(
            m.text.contains(
                "// foo: Mod+T hotkey-overlay-title=\"x\" {\n// foo: spawn \"alacritty\";\n// foo: }"
            ),
            "{}",
            m.text
        );
        assert!(m.text.contains("    Mod+D { spawn \"fuzzel\"; }"), "lo que no choca queda");
        assert!(
            m.text.contains("// foo: include \"fu.kdl\"")
                && m.text.contains("// foo: include \"/home/u/.config/fu/export/niri.kdl\"")
        );
        assert!(m.text.ends_with("include \"foo-layout.kdl\"\ninclude \"foo-rules.kdl\"\ninclude \"foo-binds.kdl\"\ninclude \"/home/u/.config/foo/export/niri.kdl\"\n"), "{}", m.text);
    }

    #[test]
    fn a_second_merge_changes_nothing() {
        let first = merge("binds {\n    Mod+Q { close-window; }\n}\n", BINDS, None);
        let second = merge(&first.text, BINDS, None);
        assert!(!second.changed, "{}", second.text);
        assert_eq!(second.text, first.text);
    }

    #[test]
    fn apply_writes_a_backup_and_is_idempotent() {
        foo_i18n::set_language("es");
        let root = std::env::temp_dir().join(format!("fooos-niri-apply-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        let share = root.join("share");
        fs::create_dir_all(share.join("compositors/niri")).unwrap();
        for f in FILES {
            fs::write(
                share.join("compositors/niri").join(f),
                if f == "foo-binds.kdl" { BINDS } else { "// x\n" },
            )
            .unwrap();
        }
        let niri = root.join("home/.config/niri");
        fs::create_dir_all(&niri).unwrap();
        let original = "binds {\n    Mod+Q { close-window; }\n}\n";
        fs::write(niri.join("config.kdl"), original).unwrap();
        let export = root.join("export/niri.kdl");
        let mut out = Vec::new();
        let dropped = apply(&niri, &share, &root.join("nope.kdl"), &export, &mut out).unwrap();
        assert_eq!(dropped, ["Mod+Q"]);
        assert_eq!(fs::read_to_string(niri.join("config.kdl.foo-backup")).unwrap(), original);
        assert!(niri.join("foo-binds.kdl").exists());
        let text = fs::read_to_string(niri.join("config.kdl")).unwrap();
        assert!(
            !text.contains("export/niri.kdl"),
            "sin el archivo del tema no se incluye (niri se quejaría)"
        );
        apply(&niri, &share, &root.join("nope.kdl"), &export, &mut out).unwrap();
        assert_eq!(fs::read_to_string(niri.join("config.kdl")).unwrap(), text);
        // Sin config.kdl, parte de la config por defecto de niri.
        fs::remove_file(niri.join("config.kdl")).unwrap();
        fs::write(root.join("default.kdl"), "binds {\n    Mod+T { spawn \"alacritty\"; }\n}\n").unwrap();
        apply(&niri, &share, &root.join("default.kdl"), &export, &mut out).unwrap();
        assert!(fs::read_to_string(niri.join("config.kdl"))
            .unwrap()
            .contains("// foo: Mod+T { spawn \"alacritty\"; }"));
        // La que creó food (ADR 0026) no es de la persona: se rehace desde la de niri por defecto.
        let by_food = format!(
            "{CREATED_BY_FOOD} because there was no niri config.\ninclude \"/usr/share/foo/compositors/niri/foo-layout.kdl\"\n"
        );
        fs::write(niri.join("config.kdl"), &by_food).unwrap();
        fs::remove_file(niri.join("config.kdl.foo-backup")).unwrap();
        apply(&niri, &share, &root.join("default.kdl"), &export, &mut out).unwrap();
        let text = fs::read_to_string(niri.join("config.kdl")).unwrap();
        assert!(text.contains("// foo: Mod+T { spawn \"alacritty\"; }"), "{text}");
        assert!(!text.contains("/usr/share/foo/compositors") && !text.contains(CREATED_BY_FOOD), "{text}");
        assert!(text.contains("include \"foo-binds.kdl\""), "{text}");
        assert_eq!(fs::read_to_string(niri.join("config.kdl.foo-backup")).unwrap(), by_food);
        let _ = fs::remove_dir_all(&root);
    }
}
