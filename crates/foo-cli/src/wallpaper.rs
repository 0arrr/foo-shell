//! `foo wallpaper`: el fondo de pantalla que dibuja foo.
//!
//! Lee y escribe la configuración (`wallpaper.*`): no necesita `food` ni un compositor. La UI se
//! entera sola porque `food` avisa cuando cambia el archivo. Si los colores salen del fondo
//! (`theme.auto`), se generan acá para avisar enseguida si falla. Decisiones:
//! docs/adr/0026-fondo-y-colores-automaticos.md y docs/adr/0033-fondos-por-monitor-y-animados.md.

use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use foo_config::wallpaper as images;
use foo_config::Error as ConfigError;
use foo_config::WallpaperOrder;
use foo_i18n::t;
use serde_json::json;

use crate::{print_json, CliError};

/// Comandos `foo wallpaper ...`. `None` si `words` no es uno de ellos.
pub fn command(words: &[&str], json: bool) -> Option<Result<(), CliError>> {
    let ["wallpaper", rest @ ..] = words else { return None };
    Some(run(rest, json))
}

fn invalid(message: String) -> CliError {
    CliError::Config(ConfigError::Invalid(message))
}

/// `~` al principio vale por la carpeta del usuario.
fn expand(raw: &str) -> PathBuf {
    match (raw.strip_prefix("~/"), std::env::var_os("HOME")) {
        (Some(rest), Some(home)) => PathBuf::from(home).join(rest),
        _ => PathBuf::from(raw),
    }
}

/// Saca `--flag VALOR` de los argumentos (en cualquier lugar): devuelve el resto y el valor.
fn take_flag<'a>(args: &[&'a str], flag: &str) -> Result<(Vec<&'a str>, Option<&'a str>), CliError> {
    let mut rest = Vec::new();
    let mut value = None;
    let mut iter = args.iter();
    while let Some(arg) = iter.next() {
        if *arg == flag {
            match iter.next() {
                Some(v) => value = Some(*v),
                None => return Err(CliError::Usage(t!("cli-option-missing-value", option = flag))),
            }
        } else {
            rest.push(*arg);
        }
    }
    Ok((rest, value))
}

fn run(args: &[&str], json: bool) -> Result<(), CliError> {
    let (rest, monitor) = take_flag(args, "--monitor")?;
    let (rest, order) = take_flag(&rest, "--order")?;
    if let Some(name) = monitor {
        if name.trim().is_empty() || name.len() > 64 {
            return Err(CliError::Usage(t!("cli-wallpaper-monitor-invalid")));
        }
    }
    match rest.as_slice() {
        [] | ["get"] => show(json),
        ["on"] => change(json, |c| c.wallpaper.enabled = true),
        ["off"] => change(json, |c| c.wallpaper.enabled = false),
        ["set", target] => set(target, monitor, json),
        ["next"] => step(1, monitor, json),
        ["previous"] | ["prev"] => step(-1, monitor, json),
        ["random"] => random(monitor, json),
        ["unset"] => unset(monitor, json),
        ["auto", "off"] => change(json, |c| c.wallpaper.interval = 0),
        ["auto", minutes] => auto(minutes, order, json),
        ["list"] => list(json, false),
        ["list", "--colors"] => list(json, true),
        ["favorite", target] => favorite(target, true, json),
        ["unfavorite", target] => favorite(target, false, json),
        ["favorites"] => favorites(json),
        ["picker"] => picker("toggle", json),
        ["picker", action @ ("open" | "close" | "toggle")] => picker(action, json),
        _ => Err(CliError::Usage(t!("cli-wallpaper-usage"))),
    }
}

/// Aplica un cambio, avisa si los colores automáticos no se pudieron generar y muestra el resultado.
fn change(json: bool, apply: impl FnOnce(&mut foo_config::Config)) -> Result<(), CliError> {
    let config = foo_config::modify_in(&foo_config::path(), apply)?;
    if config.theme.auto {
        // Genera (y guarda en el caché) la paleta del fondo nuevo; si falla, se avisa y se sigue.
        let resolved = foo_config::theme::resolve(&config);
        if let Some(error) = &resolved.error {
            eprintln!("foo: {}", t!("cli-auto-colors-failed", error = error.to_string()));
        }
        // Niri y Zen con los colores del fondo nuevo.
        let _ = foo_config::export::apply(&config, &resolved);
    }
    if json {
        return print_json(&status(&config));
    }
    Ok(())
}

/// El error de un archivo o carpeta que no se pudo abrir.
fn open_failed(target: &str, error: &std::io::Error) -> CliError {
    invalid(t!("cli-wallpaper-open-failed", path = target, error = error.to_string()))
}

/// El error de un archivo que no es una imagen ni un video que se pueda usar de fondo.
fn not_usable(path: &Path) -> CliError {
    let (path, formats) = (path.display().to_string(), images::accepted().to_string());
    invalid(t!("cli-wallpaper-not-usable", path = path, formats = formats))
}

/// Pone `image` de fondo: de un monitor (`Some`) o el de todos los demás (`None`).
fn put(config: &mut foo_config::Config, image: &Path, monitor: Option<&str>) {
    let image = image.display().to_string();
    match monitor {
        Some(name) => {
            config.wallpaper.monitors.insert(name.to_string(), image);
        }
        None => config.wallpaper.image = image,
    }
    config.wallpaper.enabled = true;
}

fn set(target: &str, monitor: Option<&str>, json: bool) -> Result<(), CliError> {
    let path = std::fs::canonicalize(expand(target)).map_err(|e| open_failed(target, &e))?;
    let (image, dir) = if path.is_dir() {
        let first = images::images_in(&path).into_iter().next().ok_or_else(|| {
            let (shown, formats) = (path.display().to_string(), images::accepted().to_string());
            invalid(t!("cli-wallpaper-folder-empty", path = shown, formats = formats))
        })?;
        (first, path)
    } else if images::is_image(&path) {
        let dir = path.parent().map(Path::to_path_buf).unwrap_or_default();
        (path, dir)
    } else {
        return Err(not_usable(&path));
    };
    change(json, |c| {
        put(c, &image, monitor);
        c.wallpaper.dir = dir.display().to_string();
    })
}

/// Marca o desmarca un fondo como favorito (la ruta completa; al desmarcar, no hace falta que el
/// archivo siga existiendo).
fn favorite(target: &str, on: bool, json: bool) -> Result<(), CliError> {
    let path = match std::fs::canonicalize(expand(target)) {
        Ok(p) => p,
        Err(_) if !on => expand(target),
        Err(e) => return Err(open_failed(target, &e)),
    };
    if on && !images::is_image(&path) {
        return Err(not_usable(&path));
    }
    let text = path.display().to_string();
    let config = foo_config::modify_in(&foo_config::path(), |c| {
        c.wallpaper.favorites.retain(|f| *f != text);
        if on {
            c.wallpaper.favorites.push(text.clone());
        }
    })?;
    if json {
        return print_json(&json!({ "favorites": config.wallpaper.favorites }));
    }
    Ok(())
}

/// Los favoritos que todavía existen.
fn favorites(json: bool) -> Result<(), CliError> {
    let config = foo_config::load()?;
    let alive: Vec<&String> = config.wallpaper.favorites.iter().filter(|f| Path::new(f).is_file()).collect();
    if json {
        return print_json(&json!({ "favorites": alive }));
    }
    if alive.is_empty() {
        println!("{}", t!("cli-wallpaper-no-favorites"));
    }
    for f in alive {
        println!("{f}");
    }
    Ok(())
}

/// Vuelve a un monitor al fondo de todos.
fn unset(monitor: Option<&str>, json: bool) -> Result<(), CliError> {
    let name = monitor.ok_or_else(|| CliError::Usage(t!("cli-wallpaper-unset-needs-monitor")))?;
    if !foo_config::load()?.wallpaper.monitors.contains_key(name) {
        return Err(invalid(t!("cli-wallpaper-monitor-has-none", monitor = name)));
    }
    change(json, |c| {
        c.wallpaper.monitors.remove(name);
    })
}

/// La carpeta de donde salen las imágenes: la elegida o, si no, la de la imagen actual.
fn folder(config: &foo_config::Config) -> Result<PathBuf, CliError> {
    let dir = if config.wallpaper.dir.is_empty() {
        Path::new(&config.wallpaper.image).parent().map(Path::to_path_buf).unwrap_or_default()
    } else {
        PathBuf::from(&config.wallpaper.dir)
    };
    if dir.as_os_str().is_empty() {
        return Err(invalid(t!("cli-wallpaper-no-folder")));
    }
    Ok(dir)
}

/// El fondo actual de un monitor (el propio, o el de todos).
fn current_of<'a>(config: &'a foo_config::Config, monitor: Option<&str>) -> &'a str {
    monitor
        .and_then(|m| config.wallpaper.monitors.get(m))
        .map_or(config.wallpaper.image.as_str(), String::as_str)
}

fn step(delta: i32, monitor: Option<&str>, json: bool) -> Result<(), CliError> {
    let config = foo_config::load()?;
    let dir = folder(&config)?;
    let next = images::step(&dir, Path::new(current_of(&config, monitor)), delta)
        .ok_or_else(|| invalid(t!("cli-wallpaper-no-images", path = dir.display().to_string())))?;
    change(json, |c| put(c, &next, monitor))
}

fn random(monitor: Option<&str>, json: bool) -> Result<(), CliError> {
    let config = foo_config::load()?;
    let dir = folder(&config)?;
    let seed = SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_nanos() as u64);
    let pick = images::random(&dir, Path::new(current_of(&config, monitor)), seed)
        .ok_or_else(|| invalid(t!("cli-wallpaper-no-images", path = dir.display().to_string())))?;
    change(json, |c| put(c, &pick, monitor))
}

/// Que el fondo cambie solo cada tanto (lo hace `food`).
fn auto(minutes: &str, order: Option<&str>, json: bool) -> Result<(), CliError> {
    let minutes = minutes
        .parse::<u32>()
        .ok()
        .filter(|m| (1..=1440).contains(m))
        .ok_or_else(|| invalid(t!("cli-wallpaper-minutes-invalid", value = minutes)))?;
    let order = match order {
        None => None,
        Some("sequential") | Some("secuencial") => Some(WallpaperOrder::Sequential),
        Some("random") | Some("azar") => Some(WallpaperOrder::Random),
        Some(other) => return Err(invalid(t!("cli-wallpaper-order-invalid", value = other))),
    };
    change(json, |c| {
        c.wallpaper.interval = minutes;
        if let Some(order) = order {
            c.wallpaper.order = order;
        }
    })
}

/// Los fondos de la carpeta, con cuál es el actual y de qué tipo es cada uno: lo que muestra el
/// visor. De los videos trae también la ruta de una portada (un cuadro, si hay `ffmpeg`).
fn list(json: bool, colors: bool) -> Result<(), CliError> {
    let config = foo_config::load()?;
    let dir = if config.wallpaper.dir.is_empty() {
        Path::new(&config.wallpaper.image).parent().map(Path::to_path_buf).unwrap_or_default()
    } else {
        PathBuf::from(&config.wallpaper.dir)
    };
    let found = if dir.as_os_str().is_empty() { Vec::new() } else { images::images_in(&dir) };
    let current = config.wallpaper.image.as_str();
    let name_of = |p: &Path| p.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
    if json {
        let env = foo_config::theme::Env::system();
        let items: Vec<_> = found
            .iter()
            .map(|p| {
                let kind = images::kind_of(p);
                // La portada de un video; si no se puede sacar (sin ffmpeg), queda vacía.
                let thumb =
                    (kind == Some(images::Kind::Video)).then(|| images::poster(&env, p).ok()).flatten();
                json!({
                    "name": name_of(p),
                    "path": p,
                    "kind": kind,
                    "thumb": thumb,
                    "current": p.to_string_lossy() == current,
                    "favorite": config.wallpaper.favorites.iter().any(|f| Path::new(f) == p.as_path()),
                    // Solo con --colors: corre ffmpeg la primera vez de cada imagen.
                    "tint": colors.then(|| images::tint(&env, p)).flatten(),
                })
            })
            .collect();
        return print_json(&json!({
            "dir": dir,
            "current": current,
            "monitors": config.wallpaper.monitors,
            "favorites": config.wallpaper.favorites,
            "images": items,
        }));
    }
    if found.is_empty() {
        if dir.as_os_str().is_empty() {
            println!("{}", t!("cli-wallpaper-list-empty-no-folder"));
        } else {
            println!("{}", t!("cli-wallpaper-list-empty", path = dir.display().to_string()));
        }
    }
    for p in &found {
        let mark = if p.to_string_lossy() == current { "*" } else { " " };
        let kind = match images::kind_of(p) {
            Some(images::Kind::Animated) => format!(" {}", t!("cli-wallpaper-kind-animated")),
            Some(images::Kind::Video) => format!(" {}", t!("cli-wallpaper-kind-video")),
            _ => String::new(),
        };
        println!("{mark} {}{kind}", name_of(p));
    }
    Ok(())
}

/// Abre, cierra o alterna el visor de fondos: `food` lo reenvía a la UI.
fn picker(action: &str, json: bool) -> Result<(), CliError> {
    crate::food_request(&json!({ "request": "wallpaper_picker", "action": action })).map(|_| {
        if json {
            println!("{}", json!({ "ok": true }));
        }
    })
}

fn status(config: &foo_config::Config) -> serde_json::Value {
    json!({
        "enabled": config.wallpaper.enabled,
        "image": config.wallpaper.image,
        "dir": config.wallpaper.dir,
        "fit": config.wallpaper.fit,
        "monitors": config.wallpaper.monitors,
        "interval": config.wallpaper.interval,
        "order": config.wallpaper.order,
        "favorites": config.wallpaper.favorites,
        "video_on_battery": config.wallpaper.video_on_battery,
        "theme_auto": config.theme.auto,
    })
}

fn show(json: bool) -> Result<(), CliError> {
    let config = foo_config::load()?;
    if json {
        return print_json(&status(&config));
    }
    let w = &config.wallpaper;
    println!("{}", if w.enabled { t!("cli-wallpaper-enabled") } else { t!("cli-wallpaper-disabled") });
    // Etiqueta y valor: la etiqueta se alinea acá, en cualquier idioma.
    let row = |label: String, value: &str| println!("  {label:<8} {value}");
    let none = t!("cli-wallpaper-none");
    row(t!("cli-wallpaper-label-image"), if w.image.is_empty() { &none } else { &w.image });
    for (monitor, image) in &w.monitors {
        println!("  {monitor:<8} {image}");
    }
    row(t!("cli-wallpaper-label-folder"), if w.dir.is_empty() { &none } else { &w.dir });
    let fit =
        serde_json::to_value(w.fit).ok().and_then(|v| v.as_str().map(str::to_string)).unwrap_or_default();
    row(t!("cli-wallpaper-label-fit"), &fit);
    let changes = if w.interval > 0 {
        let order = if w.order == WallpaperOrder::Random { "random" } else { "sequential" };
        t!("cli-wallpaper-interval", minutes = w.interval.to_string(), order = order)
    } else {
        t!("cli-wallpaper-interval-manual")
    };
    row(t!("cli-wallpaper-label-changes"), &changes);
    let colors =
        if config.theme.auto { t!("cli-wallpaper-colors-auto") } else { t!("cli-wallpaper-colors-theme") };
    row(t!("cli-wallpaper-label-colors"), &colors);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tilde_means_the_home_folder() {
        let home = std::env::var_os("HOME").map(PathBuf::from).unwrap_or_default();
        assert_eq!(expand("~/Imágenes/a.png"), home.join("Imágenes/a.png"));
        assert_eq!(expand("/x/a.png"), PathBuf::from("/x/a.png"));
        assert_eq!(expand("~a.png"), PathBuf::from("~a.png"));
    }

    #[test]
    fn flags_can_go_anywhere_and_need_a_value() {
        fn ok<'a>(args: &[&'a str], flag: &str) -> Option<(Vec<&'a str>, Option<&'a str>)> {
            take_flag(args, flag).ok()
        }
        assert_eq!(
            ok(&["set", "a.png", "--monitor", "DP-4"], "--monitor"),
            Some((vec!["set", "a.png"], Some("DP-4")))
        );
        assert_eq!(ok(&["--monitor", "eDP-1", "next"], "--monitor"), Some((vec!["next"], Some("eDP-1"))));
        assert_eq!(ok(&["next"], "--monitor"), Some((vec!["next"], None)));
        assert!(take_flag(&["next", "--monitor"], "--monitor").is_err());
    }

    #[test]
    fn a_monitor_has_its_own_wallpaper_and_the_rest_keep_the_default() {
        let mut config = foo_config::Config::default();
        put(&mut config, Path::new("/x/todos.png"), None);
        put(&mut config, Path::new("/x/solo-dp4.png"), Some("DP-4"));
        assert_eq!(config.wallpaper.image, "/x/todos.png");
        assert!(config.wallpaper.enabled);
        assert_eq!(current_of(&config, Some("DP-4")), "/x/solo-dp4.png");
        assert_eq!(current_of(&config, Some("HDMI-A-1")), "/x/todos.png", "sin fondo propio: el de todos");
        assert_eq!(current_of(&config, None), "/x/todos.png");
    }
}
