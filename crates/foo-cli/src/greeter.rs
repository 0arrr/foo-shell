//! `foo greeter`: el inicio de sesión de foo en SDDM (el tema de `sddm/foo`; ver docs/sddm.md).
//!
//! - `foo greeter` dice si el tema está instalado, si SDDM lo usa y si SDDM está corriendo. Solo lee.
//! - `foo greeter test` abre el greeter de SDDM en modo de prueba con el tema de foo (una ventana; no
//!   toca la sesión ni la configuración).
//! - `foo greeter sync` copia los colores del tema de foo, la tipografía y el fondo de pantalla al tema
//!   de SDDM (`theme.conf.user`, que SDDM lee encima de `theme.conf`). SDDM corre como otro usuario y no
//!   lee `~/.config/foo`; la carpeta del tema es de root, así que se escribe con `pkexec` (una sola vez).
//!
//! `FOO_SDDM_ROOT` cambia la raíz (como en `foo-sddm`): sirve para ensayar sin tocar el sistema, y con
//! ella `sync` escribe directo, sin `pkexec`.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use foo_config::theme;
use foo_i18n::t;
use foo_system::Error as SystemError;
use serde::Serialize;
use serde_json::json;

use crate::{print_json, CliError};

/// Comandos `foo greeter ...`. `None` si `words` no es uno de ellos.
pub fn command(words: &[&str], json: bool) -> Option<Result<(), CliError>> {
    let ["greeter", rest @ ..] = words else { return None };
    Some(match rest {
        [] => show(json),
        ["test"] => test(json),
        ["sync"] => sync(json),
        _ => Err(CliError::Usage(t!("cli-greeter-usage"))),
    })
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Greeter {
    /// El tema está en `/usr/share/sddm/themes/foo`.
    pub installed: bool,
    /// La configuración de SDDM elige el tema `foo`.
    pub active: bool,
    /// Hay un proceso `sddm`.
    pub sddm_running: bool,
    /// El tema que elige la configuración de SDDM (`null`: ninguno, el de por defecto).
    pub current: Option<String>,
}

/// Dónde están las cosas (con `FOO_SDDM_ROOT` delante, si se pidió).
struct Paths {
    root: Option<PathBuf>,
}

impl Paths {
    fn from_env() -> Paths {
        Paths {
            root: std::env::var_os("FOO_SDDM_ROOT").map(PathBuf::from).filter(|p| !p.as_os_str().is_empty()),
        }
    }

    fn at(&self, path: &str) -> PathBuf {
        match &self.root {
            Some(root) => root.join(path.trim_start_matches('/')),
            None => PathBuf::from(path),
        }
    }

    fn theme(&self) -> PathBuf {
        self.at("/usr/share/sddm/themes/foo")
    }

    /// Los archivos de configuración de SDDM en el orden en que los lee (el último gana).
    fn configs(&self) -> Vec<PathBuf> {
        let mut out = Vec::new();
        for dir in ["/usr/lib/sddm/sddm.conf.d", "/etc/sddm.conf.d"] {
            let mut files: Vec<PathBuf> = fs::read_dir(self.at(dir))
                .into_iter()
                .flatten()
                .flatten()
                .map(|e| e.path())
                .filter(|p| p.extension().is_some_and(|e| e == "conf"))
                .collect();
            files.sort();
            out.extend(files);
        }
        out.push(self.at("/etc/sddm.conf"));
        out
    }
}

/// El `Current=` de la sección `[Theme]` de un archivo de SDDM.
fn current_in(text: &str) -> Option<Option<String>> {
    let mut section = String::new();
    let mut found = None;
    for line in text.lines().map(str::trim) {
        if let Some(name) = line.strip_prefix('[').and_then(|l| l.strip_suffix(']')) {
            section = name.trim().to_string();
        } else if section == "Theme" {
            if let Some((key, value)) = line.split_once('=') {
                if key.trim() == "Current" {
                    let value = value.trim();
                    found = Some((!value.is_empty()).then(|| value.to_string()));
                }
            }
        }
    }
    found
}

fn status(paths: &Paths, proc_dir: &Path) -> Greeter {
    let current = paths
        .configs()
        .iter()
        .filter_map(|f| fs::read_to_string(f).ok())
        .filter_map(|t| current_in(&t))
        .next_back()
        .flatten();
    Greeter {
        installed: paths.theme().join("Main.qml").is_file(),
        active: current.as_deref() == Some("foo"),
        sddm_running: process_running(proc_dir, "sddm"),
        current,
    }
}

/// ¿Hay un proceso que se llame `name`? (`/proc/<pid>/comm`, sin lanzar nada).
fn process_running(proc_dir: &Path, name: &str) -> bool {
    fs::read_dir(proc_dir).into_iter().flatten().flatten().any(|e| {
        e.file_name().to_str().is_some_and(|n| n.bytes().all(|b| b.is_ascii_digit()))
            && fs::read_to_string(e.path().join("comm")).is_ok_and(|c| c.trim() == name)
    })
}

fn show(json: bool) -> Result<(), CliError> {
    let state = status(&Paths::from_env(), Path::new("/proc"));
    if json {
        return print_json(&state);
    }
    let yes_no = |b: bool| if b { t!("cli-greeter-yes") } else { t!("cli-greeter-no") };
    println!("{}", t!("cli-greeter-installed", value = yes_no(state.installed)));
    println!("{}", t!("cli-greeter-current", value = state.current.clone().unwrap_or_else(|| "-".into())));
    println!("{}", t!("cli-greeter-running", value = yes_no(state.sddm_running)));
    Ok(())
}

// ---------------------------------------------------------------- test

/// La carpeta del tema para probar: la instalada, la del paquete o la del repositorio.
fn theme_source(paths: &Paths) -> Option<PathBuf> {
    let repo = std::env::current_dir()
        .ok()
        .and_then(|cwd| cwd.ancestors().map(|d| d.join("sddm/foo")).find(|d| d.join("Main.qml").is_file()));
    [Some(paths.theme()), Some(paths.at("/usr/share/foo/sddm")), repo]
        .into_iter()
        .flatten()
        .find(|d| d.join("Main.qml").is_file())
}

/// `sddm-greeter-qt6 --test-mode --theme <carpeta>` (o `sddm-greeter`, el nombre viejo).
fn test_argv(theme: &Path, path: &[PathBuf]) -> Vec<String> {
    let greeter = ["sddm-greeter-qt6", "sddm-greeter"]
        .into_iter()
        .find(|g| path.iter().any(|d| d.join(g).is_file()))
        .unwrap_or("sddm-greeter-qt6");
    vec![greeter.into(), "--test-mode".into(), "--theme".into(), theme.display().to_string()]
}

fn test(json: bool) -> Result<(), CliError> {
    let paths = Paths::from_env();
    let theme = theme_source(&paths)
        .ok_or_else(|| CliError::System(SystemError::Unavailable(t!("cli-greeter-no-theme"))))?;
    let argv = test_argv(&theme, &foo_apps::Sources::from_env().path);
    let status = Command::new(&argv[0]).args(&argv[1..]).status().map_err(|e| {
        let message = t!("cli-greeter-run-failed", program = argv[0].as_str(), error = e.to_string());
        CliError::System(SystemError::Unavailable(message))
    })?;
    if json {
        return print_json(&json!({ "ok": status.success(), "theme": theme }));
    }
    Ok(())
}

// ---------------------------------------------------------------- sync

/// Lo que se copia: el `theme.conf.user` y, si hay, el fondo (y con qué nombre queda en el tema).
#[derive(Debug, PartialEq)]
struct Sync {
    conf: String,
    background: Option<(PathBuf, String)>,
}

/// Arma el `theme.conf.user` con los colores del tema resuelto (los seis y los roles de M3), la
/// tipografía y el fondo (una imagen quieta: SDDM no reproduce video). Los valores se limpian de saltos
/// de línea; un color que no es `#rrggbb` (un rol vacío) no se escribe y queda el de `theme.conf`.
fn sync_plan(colors: &[(&str, String)], font: &str, wallpaper: Option<&Path>) -> Sync {
    let clean = |v: &str| v.chars().filter(|c| !c.is_control()).collect::<String>();
    let mut conf = String::from("[General]\n");
    for (key, value) in colors {
        if theme::parse_color(value).is_some() {
            conf.push_str(&format!("{key}={}\n", clean(value)));
        }
    }
    if !font.trim().is_empty() {
        conf.push_str(&format!("font={}\n", clean(font.trim())));
    }
    let background = wallpaper
        .filter(|p| p.is_file())
        .filter(|p| foo_config::wallpaper::kind_of(p) == Some(foo_config::wallpaper::Kind::Image))
        .and_then(|p| {
            let ext = p.extension()?.to_str()?.to_ascii_lowercase();
            Some((p.to_path_buf(), format!("background.{ext}")))
        });
    if let Some((_, name)) = &background {
        conf.push_str(&format!("background={name}\n"));
    }
    Sync { conf, background }
}

/// El comando que copia todo de una vez con `pkexec` (una sola contraseña). Las rutas van como
/// argumentos de `sh`, nunca dentro del texto del script.
fn sync_argv(conf_tmp: &Path, theme_dir: &Path, background: Option<&(PathBuf, String)>) -> Vec<String> {
    let script = r#"set -e; install -m 644 "$1" "$2/theme.conf.user"; if [ -n "$3" ]; then rm -f "$2"/background.*; install -m 644 "$3" "$2/$4"; fi"#;
    let (image, name) = match background {
        Some((image, name)) => (image.display().to_string(), name.clone()),
        None => (String::new(), String::new()),
    };
    vec![
        "pkexec".into(),
        "/bin/sh".into(),
        "-c".into(),
        script.into(),
        "sh".into(),
        conf_tmp.display().to_string(),
        theme_dir.display().to_string(),
        image,
        name,
    ]
}

fn sync(json: bool) -> Result<(), CliError> {
    let paths = Paths::from_env();
    let theme_dir = paths.theme();
    if !theme_dir.join("Main.qml").is_file() {
        return Err(CliError::System(SystemError::Unavailable(t!("cli-greeter-not-installed"))));
    }
    let config = foo_config::load()?;
    let resolved = theme::resolve(&config);
    // Los seis colores y los roles de Material 3: el tema de SDDM pinta con los dos (ADR 0019).
    let colors: Vec<(&str, String)> = theme::KEYS
        .iter()
        .chain(theme::ROLES.iter())
        .map(|k| (*k, resolved.colors.get(k).unwrap_or_default().to_string()))
        .collect();
    let wallpaper = config.wallpaper.enabled.then(|| PathBuf::from(&config.wallpaper.image));
    let plan = sync_plan(&colors, &config.theme.font, wallpaper.as_deref());

    if paths.root.is_some() {
        // Un ensayo: se escribe directo en la raíz de mentira.
        fs::write(theme_dir.join("theme.conf.user"), &plan.conf).map_err(foo_config::Error::from)?;
        if let Some((image, name)) = &plan.background {
            fs::copy(image, theme_dir.join(name)).map_err(foo_config::Error::from)?;
        }
    } else {
        let tmp = std::env::temp_dir().join(format!("foo-greeter-{}.conf", std::process::id()));
        fs::write(&tmp, &plan.conf).map_err(foo_config::Error::from)?;
        let argv = sync_argv(&tmp, &theme_dir, plan.background.as_ref());
        let status = Command::new(&argv[0]).args(&argv[1..]).status();
        let _ = fs::remove_file(&tmp);
        let ok = status.as_ref().is_ok_and(|s| s.success());
        if !ok {
            let error = match status {
                Ok(s) => s.code().map(|c| c.to_string()).unwrap_or_default(),
                Err(e) => e.to_string(),
            };
            return Err(CliError::System(SystemError::Failed(t!("cli-greeter-sync-failed", error = error))));
        }
    }
    if json {
        return print_json(&json!({ "ok": true, "background": plan.background.is_some() }));
    }
    println!("{}", t!("cli-greeter-synced"));
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("foo-greeter-{}-{name}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn put(path: &Path, text: &str) {
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, text).unwrap();
    }

    #[test]
    fn the_command_parses_its_words_and_rejects_the_rest() {
        assert!(command(&["power"], false).is_none());
        assert!(matches!(command(&["greeter", "enable"], false), Some(Err(CliError::Usage(_)))));
        assert!(matches!(command(&["greeter", "test", "ya"], false), Some(Err(CliError::Usage(_)))));
    }

    #[test]
    fn the_theme_comes_from_the_theme_section_and_the_last_file_wins() {
        assert_eq!(current_in("[Theme]\nCurrent=breeze\n"), Some(Some("breeze".into())));
        assert_eq!(current_in("[General]\nCurrent=foo\n"), None, "otra sección");
        assert_eq!(current_in("[Theme]\nCurrent=\n"), Some(None));
        assert_eq!(current_in("[Users]\nMaximumUid=60000\n"), None);

        let root = temp("status");
        let paths = Paths { root: Some(root.clone()) };
        let none = status(&paths, &root.join("proc"));
        assert_eq!(none, Greeter { installed: false, active: false, sddm_running: false, current: None });

        put(&root.join("usr/lib/sddm/sddm.conf.d/default.conf"), "[Theme]\nCurrent=\n");
        put(&root.join("etc/sddm.conf.d/10-foo.conf"), "[Theme]\nCurrent=foo\n");
        put(&root.join("usr/share/sddm/themes/foo/Main.qml"), "// tema\n");
        put(&root.join("proc/412/comm"), "sddm\n");
        put(&root.join("proc/self/comm"), "sddm\n");
        let on = status(&paths, &root.join("proc"));
        assert_eq!(
            on,
            Greeter { installed: true, active: true, sddm_running: true, current: Some("foo".into()) }
        );

        // El archivo principal gana sobre conf.d.
        put(&root.join("etc/sddm.conf"), "[Theme]\nCurrent=breeze\n");
        let main = status(&paths, &root.join("proc"));
        assert!(!main.active);
        assert_eq!(main.current.as_deref(), Some("breeze"));
        let _ = fs::remove_dir_all(root);
    }

    #[test]
    fn the_test_mode_command_is_built_but_never_run() {
        let bin = temp("bin");
        let theme = Path::new("/usr/share/sddm/themes/foo");
        assert_eq!(
            test_argv(theme, std::slice::from_ref(&bin)),
            ["sddm-greeter-qt6", "--test-mode", "--theme", "/usr/share/sddm/themes/foo"]
        );
        put(&bin.join("sddm-greeter"), "");
        assert_eq!(test_argv(theme, std::slice::from_ref(&bin))[0], "sddm-greeter");
        put(&bin.join("sddm-greeter-qt6"), "");
        assert_eq!(test_argv(theme, std::slice::from_ref(&bin))[0], "sddm-greeter-qt6");
        let _ = fs::remove_dir_all(bin);
    }

    #[test]
    fn sync_writes_the_colors_the_font_and_a_still_wallpaper() {
        let dir = temp("sync");
        let image = dir.join("Fondo.JPG");
        put(&image, "jpg");
        let video = dir.join("fondo.mp4");
        put(&video, "mp4");
        let colors = vec![
            ("base", "#141218".to_string()),
            ("accent", "#d0bcff".to_string()),
            ("text", "no es un color\n[Otra]".to_string()),
            ("primary_container", "#4f378b".to_string()),
            ("on_error", String::new()),
        ];
        let plan = sync_plan(&colors, "Roboto Flex", Some(&image));
        assert_eq!(
            plan.conf,
            "[General]\nbase=#141218\naccent=#d0bcff\nprimary_container=#4f378b\nfont=Roboto Flex\nbackground=background.jpg\n"
        );
        assert_eq!(plan.background, Some((image.clone(), "background.jpg".into())));
        assert_eq!(sync_plan(&colors, "", Some(&video)).background, None, "un video no");
        assert_eq!(sync_plan(&colors, "", Some(&dir.join("no-existe.png"))).background, None);
        assert!(!sync_plan(&colors, "Inter\n[x]", None).conf.contains("\n[x]"));

        let argv = sync_argv(
            Path::new("/tmp/c.conf"),
            Path::new("/usr/share/sddm/themes/foo"),
            plan.background.as_ref(),
        );
        assert_eq!(&argv[..3], ["pkexec", "/bin/sh", "-c"]);
        assert!(!argv[3].contains("/usr/share"), "las rutas no van dentro del script");
        assert_eq!(
            argv[5..],
            [
                "/tmp/c.conf".to_string(),
                "/usr/share/sddm/themes/foo".into(),
                image.display().to_string(),
                "background.jpg".into()
            ]
        );
        let without = sync_argv(Path::new("/tmp/c.conf"), Path::new("/t"), None);
        assert_eq!(without[7..], [String::new(), String::new()]);
        let _ = fs::remove_dir_all(dir);
    }
}
