//! `foo screenshot`: la barra de capturas del diseño («Dock, capturas y bloqueo») y la captura en sí
//! (docs/screenshots.md).
//!
//! - `foo screenshot [toggle|open|close|tool|menu]` abre o cierra la barra (la dibuja la UI; `food` solo
//!   le reenvía el pedido). `foo screenshot folder` dice dónde se guardan.
//! - `foo screenshot region|window|screen [--delay <s>] [--copy-only] [--dir <carpeta>]` captura: espera
//!   `--delay` segundos, captura con lo del compositor (niri) o con `grim`/`slurp`, copia la imagen al
//!   portapapeles y, salvo `--copy-only`, la guarda en `--dir` (por defecto `~/Imágenes/Capturas`, la
//!   carpeta de imágenes de `xdg-user-dirs` y «Capturas» en el idioma de la interfaz).

use std::path::{Path, PathBuf};
use std::thread;
use std::time::{Duration, Instant};

use foo_compositor::screenshot::{self, Delivery, Target};
use foo_compositor::{connect_or_detached, Error};
use foo_i18n::t;
use serde_json::json;

use crate::{food_request, print_json, CliError};

/// Lo más que se puede esperar antes de capturar.
const MAX_DELAY: u64 = 60;

/// Comandos `foo screenshot ...`. `None` si `words` no es uno de ellos.
pub fn command(words: &[&str], json: bool) -> Option<Result<(), CliError>> {
    let ["screenshot", rest @ ..] = words else { return None };
    Some(run(rest, json))
}

/// Lo que se pidió capturar.
#[derive(Debug, PartialEq, Eq)]
struct Request {
    target: Target,
    delay: u64,
    copy_only: bool,
    dir: Option<PathBuf>,
}

fn run(args: &[&str], json: bool) -> Result<(), CliError> {
    match args {
        [] | ["tool" | "menu" | "toggle"] => tool("toggle", json),
        [a @ ("open" | "close")] => tool(a, json),
        ["folder"] => folder(json),
        _ => capture(&parse(args)?, json),
    }
}

fn parse(args: &[&str]) -> Result<Request, CliError> {
    let usage = || CliError::Usage(t!("cli-screenshot-usage"));
    let (first, rest) = args.split_first().ok_or_else(usage)?;
    let target = Target::from_name(first).ok_or_else(usage)?;
    let mut request = Request { target, delay: 0, copy_only: false, dir: None };
    let mut rest = rest.iter();
    while let Some(arg) = rest.next() {
        match *arg {
            "--copy-only" => request.copy_only = true,
            "--delay" => {
                request.delay =
                    rest.next().and_then(|n| n.parse::<u64>().ok()).filter(|n| *n <= MAX_DELAY).ok_or_else(
                        || CliError::Usage(t!("cli-screenshot-delay-invalid", max = MAX_DELAY)),
                    )?;
            }
            "--dir" => request.dir = Some(PathBuf::from(rest.next().ok_or_else(usage)?)),
            _ => return Err(usage()),
        }
    }
    Ok(request)
}

/// `foo screenshot folder`: dónde se guardan (la barra de capturas lo muestra, con `~`).
fn folder(json: bool) -> Result<(), CliError> {
    let dir = default_dir();
    let home = std::env::var_os("HOME").map(PathBuf::from).unwrap_or_default();
    let short = tilde(&dir, &home);
    if json {
        return print_json(&json!({ "path": dir.display().to_string(), "display": short }));
    }
    println!("{short}");
    Ok(())
}

/// `/home/ana/Imágenes` → `~/Imágenes`.
fn tilde(path: &Path, home: &Path) -> String {
    match path.strip_prefix(home) {
        Ok(rest) if !home.as_os_str().is_empty() => format!("~/{}", rest.display()),
        _ => path.display().to_string(),
    }
}

fn tool(action: &str, json: bool) -> Result<(), CliError> {
    food_request(&json!({ "request": "screenshot_tool", "action": action })).map(|_| {
        if json {
            println!("{}", json!({ "ok": true }));
        }
    })
}

/// La carpeta de imágenes de `xdg-user-dirs` (`XDG_PICTURES_DIR`), o `~/Pictures`.
fn pictures_dir(home: &Path, user_dirs: Option<&str>) -> PathBuf {
    let from_file = user_dirs.and_then(|text| {
        text.lines().find_map(|line| {
            let value = line.trim().strip_prefix("XDG_PICTURES_DIR=")?.trim().trim_matches('"');
            let value = value.replace("$HOME", &home.display().to_string());
            let value = value.trim_end_matches('/');
            (!value.is_empty() && value != home.display().to_string()).then(|| PathBuf::from(value))
        })
    });
    from_file.unwrap_or_else(|| home.join("Pictures"))
}

fn default_dir() -> PathBuf {
    let home = std::env::var_os("HOME").map(PathBuf::from).unwrap_or_default();
    let config = std::env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or_else(|| home.join(".config"));
    let user_dirs = std::fs::read_to_string(config.join("user-dirs.dirs")).ok();
    pictures_dir(&home, user_dirs.as_deref()).join(t!("cli-screenshot-folder"))
}

/// `screenshot-2026-11-30_21-05-33.png` con la hora local; si ya existe, `…-2.png` y así.
fn file_name(dir: &Path, local_secs: i64) -> PathBuf {
    let (y, mo, d) = foo_system::dates::civil_from_days(local_secs.div_euclid(86_400));
    let s = local_secs.rem_euclid(86_400);
    let stem = format!("screenshot-{y:04}-{mo:02}-{d:02}_{:02}-{:02}-{:02}", s / 3600, s % 3600 / 60, s % 60);
    let mut path = dir.join(format!("{stem}.png"));
    let mut n = 2;
    while path.exists() {
        path = dir.join(format!("{stem}-{n}.png"));
        n += 1;
    }
    path
}

fn local_now() -> i64 {
    let utc =
        std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs() as i64);
    utc + foo_system::dates::utc_offset_minutes() * 60
}

/// Espera a que el compositor termine de escribir `file`: que exista y que su tamaño no cambie entre
/// dos miradas. `false` si pasó `max` (por ejemplo, se canceló la región con Esc).
fn wait_for_file(file: &Path, max: Duration) -> bool {
    let start = Instant::now();
    let mut last = None;
    while start.elapsed() < max {
        let size = std::fs::metadata(file).ok().map(|m| m.len()).filter(|n| *n > 0);
        if size.is_some() && size == last {
            return true;
        }
        last = size;
        thread::sleep(Duration::from_millis(120));
    }
    false
}

fn io_error(e: std::io::Error) -> CliError {
    CliError::Compositor(Error::Io(e))
}

fn capture(request: &Request, json: bool) -> Result<(), CliError> {
    if request.delay > 0 {
        thread::sleep(Duration::from_secs(request.delay));
    }
    let file = if request.copy_only {
        let runtime =
            std::env::var_os("XDG_RUNTIME_DIR").map(PathBuf::from).unwrap_or_else(std::env::temp_dir);
        let dir = runtime.join("foo");
        std::fs::create_dir_all(&dir).map_err(io_error)?;
        dir.join(format!("screenshot-{}.png", std::process::id()))
    } else {
        let dir = request.dir.clone().unwrap_or_else(default_dir);
        std::fs::create_dir_all(&dir).map_err(io_error)?;
        file_name(&dir, local_now())
    };
    // Una ruta relativa no le sirve a niri (la escribe otro proceso).
    let file = if file.is_absolute() { file } else { std::env::current_dir().map_err(io_error)?.join(file) };

    let compositor = connect_or_detached()?;
    let taken = compositor.screenshot(request.target, &file).and_then(|delivery| match delivery {
        Delivery::Written => screenshot::copy_png(&file),
        Delivery::Pending => {
            // La región espera a que se elija; lo demás tarda un cuadro.
            let max = if request.target == Target::Region { 300 } else { 10 };
            if wait_for_file(&file, Duration::from_secs(max)) {
                Ok(())
            } else {
                Err(Error::Protocol(t!("compositor-screenshot-cancelled")))
            }
        }
    });
    // Cancelar (Esc al elegir la región) no es un error: se avisa y sale bien.
    if let Err(e) = taken {
        if e.to_string() != t!("compositor-screenshot-cancelled") {
            return Err(e.into());
        }
        let _ = std::fs::remove_file(&file);
        if json {
            return print_json(&json!({ "ok": false, "cancelled": true, "target": request.target }));
        }
        println!("{e}");
        return Ok(());
    }
    let saved = if request.copy_only {
        let _ = std::fs::remove_file(&file);
        None
    } else {
        Some(file.display().to_string())
    };
    if json {
        return print_json(&json!({ "ok": true, "target": request.target, "path": saved, "copied": true }));
    }
    match saved {
        Some(path) => println!("{}", t!("cli-screenshot-saved", path = path)),
        None => println!("{}", t!("cli-screenshot-copied")),
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_targets_and_options() {
        assert_eq!(
            parse(&["region", "--delay", "3", "--copy-only"]).ok(),
            Some(Request { target: Target::Region, delay: 3, copy_only: true, dir: None })
        );
        assert_eq!(
            parse(&["screen", "--dir", "/tmp/x"]).ok(),
            Some(Request { target: Target::Screen, delay: 0, copy_only: false, dir: Some("/tmp/x".into()) })
        );
        assert!(matches!(parse(&["window", "--delay", "61"]), Err(CliError::Usage(_))));
        assert!(matches!(parse(&["window", "--delay"]), Err(CliError::Usage(_))));
        assert!(matches!(parse(&["todo"]), Err(CliError::Usage(_))));
        assert!(matches!(parse(&["screen", "--ya"]), Err(CliError::Usage(_))));
        assert!(command(&["screen"], false).is_none());
    }

    #[test]
    fn the_pictures_folder_comes_from_user_dirs() {
        let home = Path::new("/home/ana");
        let dirs =
            "# comentario\nXDG_DESKTOP_DIR=\"$HOME/Escritorio\"\nXDG_PICTURES_DIR=\"$HOME/Imágenes\"\n";
        assert_eq!(pictures_dir(home, Some(dirs)), Path::new("/home/ana/Imágenes"));
        assert_eq!(pictures_dir(home, Some("XDG_PICTURES_DIR=\"$HOME/\"")), Path::new("/home/ana/Pictures"));
        assert_eq!(pictures_dir(home, None), Path::new("/home/ana/Pictures"));
        assert_eq!(tilde(Path::new("/home/ana/Imágenes/Capturas"), home), "~/Imágenes/Capturas");
        assert_eq!(tilde(Path::new("/srv/x"), home), "/srv/x");
    }

    #[test]
    fn file_names_have_the_local_time_and_do_not_overwrite() {
        let dir = std::env::temp_dir().join(format!("foo-shot-test-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        // 2026-11-30 21:05:33
        let secs = foo_system::dates::days_from_civil(2026, 11, 30) * 86_400 + 21 * 3600 + 5 * 60 + 33;
        let first = file_name(&dir, secs);
        assert_eq!(first.file_name().unwrap(), "screenshot-2026-11-30_21-05-33.png");
        std::fs::write(&first, b"x").unwrap();
        assert_eq!(file_name(&dir, secs).file_name().unwrap(), "screenshot-2026-11-30_21-05-33-2.png");
        assert!(!wait_for_file(&dir.join("nada.png"), Duration::from_millis(200)));
        assert!(wait_for_file(&first, Duration::from_secs(2)));
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
