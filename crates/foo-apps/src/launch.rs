//! Lanzamiento de aplicaciones, desacoplado de quien las lanza.

use std::os::unix::process::CommandExt;
use std::path::PathBuf;
use std::process::{Command, Stdio};

use foo_i18n::t;

use crate::desktop::App;
use crate::exec;
use crate::{Error, Result};

/// Terminales que se buscan, en orden, para las aplicaciones con `Terminal=true`.
const TERMINALS: &[&str] =
    &["foot", "kitty", "alacritty", "wezterm", "ghostty", "gnome-terminal", "konsole", "xterm"];

/// Lanza `app` y devuelve el pid. Si la aplicación pide terminal se usa `terminal` (el valor
/// de la configuración; ver [`terminal_command`]), y si es `None`, `$TERMINAL` o la primera de
/// [`TERMINALS`] que haya instalada.
///
/// El proceso queda en su propio grupo, sin entrada ni salida, así que sigue vivo cuando termina
/// quien lo lanzó y no recibe sus señales. No se espera a que termine.
pub fn spawn(app: &App, terminal: Option<&str>, path: &[PathBuf]) -> Result<u32> {
    let mut argv = exec::command(app)
        .ok_or_else(|| Error::Launch(t!("apps-launch-no-command", app = app.name.as_str())))?;
    if app.terminal {
        let mut prefix = terminal_command(terminal, path)
            .ok_or_else(|| Error::Launch(t!("apps-launch-app-needs-terminal", app = app.name.as_str())))?;
        prefix.extend(argv);
        argv = prefix;
    }

    let workdir = app.working_dir.as_ref().map(PathBuf::from).filter(|p| p.is_dir());
    spawn_argv(&argv, workdir)
}

/// Lanza un comando escrito a mano, tal como lo pasaría `sh -c`: con tuberías, variables,
/// comillas... Con `in_terminal` se corre dentro de un terminal (ver [`terminal_command`]).
/// Queda desacoplado igual que [`spawn`].
pub fn run_shell(command: &str, in_terminal: bool, terminal: Option<&str>, path: &[PathBuf]) -> Result<u32> {
    if command.trim().is_empty() {
        return Err(Error::Invalid(t!("apps-launch-missing-command")));
    }
    let mut argv = vec!["sh".to_string(), "-c".to_string(), command.to_string()];
    if in_terminal {
        let mut prefix = terminal_command(terminal, path)
            .ok_or_else(|| Error::Launch(t!("apps-launch-needs-terminal")))?;
        prefix.extend(argv);
        argv = prefix;
    }
    spawn_argv(&argv, None)
}

/// El navegador por defecto: el id de su `.desktop` según `xdg-settings get default-web-browser` o,
/// si eso no dice nada, la aplicación que abre los enlaces `https` (`xdg-mime`). `None` si no hay.
pub fn default_browser() -> Option<String> {
    let ask = |program: &str, args: &[&str]| -> Option<String> {
        let out =
            Command::new(program).args(args).stdin(Stdio::null()).stderr(Stdio::null()).output().ok()?;
        let id = String::from_utf8_lossy(&out.stdout).trim().to_string();
        (out.status.success() && id.ends_with(".desktop")).then_some(id)
    };
    ask("xdg-settings", &["get", "default-web-browser"])
        .or_else(|| ask("xdg-mime", &["query", "default", "x-scheme-handler/https"]))
}

/// Abre un archivo o una carpeta con la aplicación que corresponda (`xdg-open`).
pub fn open(target: &str) -> Result<u32> {
    if !std::path::Path::new(target).exists() {
        return Err(Error::NotFound(t!("apps-launch-path-not-found", path = target)));
    }
    spawn_argv(&["xdg-open".to_string(), target.to_string()], None)
}

/// Lanza `argv` separado de este proceso: en su propio grupo, sin entrada ni salida y, por
/// defecto, parado en la carpeta del usuario.
fn spawn_argv(argv: &[String], workdir: Option<PathBuf>) -> Result<u32> {
    let workdir = workdir.or_else(|| std::env::var_os("HOME").map(PathBuf::from));
    let mut command = Command::new(&argv[0]);
    command
        .args(&argv[1..])
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .process_group(0);
    if let Some(dir) = workdir {
        command.current_dir(dir);
    }
    let child = command.spawn().map_err(|e| {
        Error::Launch(t!("apps-launch-spawn-failed", program = argv[0].as_str(), error = e.to_string()))
    })?;
    Ok(child.id())
}

/// Abre un terminal vacío (el de la configuración, `$TERMINAL` o el primero que haya) y devuelve su pid.
pub fn spawn_terminal(preferred: Option<&str>, path: &[PathBuf]) -> Result<u32> {
    spawn_terminal_running(preferred, path, false, &[])
}

/// Abre un terminal y devuelve su pid. Con `tmux`, un terminal vacío se adjunta a la sesión `main`
/// (la crea si no existe); con `program` (`["claude"]`), ese programa corre en una sesión nueva.
/// Si tmux no está instalado, el terminal se abre igual, sin tmux.
pub fn spawn_terminal_running(
    preferred: Option<&str>,
    path: &[PathBuf],
    tmux: bool,
    program: &[String],
) -> Result<u32> {
    spawn_argv(&terminal_argv(preferred, path, tmux, program)?, None)
}

/// La línea de comando de [`spawn_terminal_running`], sin lanzarla.
pub fn terminal_argv(
    preferred: Option<&str>,
    path: &[PathBuf],
    tmux: bool,
    program: &[String],
) -> Result<Vec<String>> {
    if let Some(name) = program.first() {
        if !in_path(name, path) {
            return Err(Error::NotFound(t!("apps-launch-program-not-found", program = name.as_str())));
        }
    }
    let mut inside: Vec<String> = Vec::new();
    if tmux && in_path("tmux", path) {
        inside.extend(["tmux".to_string(), "new-session".to_string()]);
        // Un terminal vacío siempre cae en la misma sesión (`-A`: si ya existe, se adjunta). Un
        // programa (un agente, por ejemplo) sigue yendo a una sesión nueva, para no pisar la shell.
        if program.is_empty() {
            inside.extend(["-A".to_string(), "-s".to_string(), "main".to_string()]);
        }
    }
    inside.extend(program.iter().cloned());
    if inside.is_empty() {
        return terminal_words(preferred, path).ok_or_else(|| Error::Launch(t!("apps-launch-no-terminal")));
    }
    let mut argv =
        terminal_command(preferred, path).ok_or_else(|| Error::Launch(t!("apps-launch-no-terminal")))?;
    argv.extend(inside);
    Ok(argv)
}

/// El terminal elegido, sin la opción para correr un comando: el programa y lo que le puso quien lo
/// configuró (`foot -a foo`). Mismo orden que [`terminal_command`].
fn terminal_words(preferred: Option<&str>, path: &[PathBuf]) -> Option<Vec<String>> {
    let from_env = std::env::var("TERMINAL").ok();
    let candidates = preferred
        .into_iter()
        .chain(from_env.as_deref())
        .map(str::to_string)
        .chain(TERMINALS.iter().map(|t| t.to_string()));
    for candidate in candidates {
        let words: Vec<String> = candidate.split_whitespace().map(str::to_string).collect();
        let Some(program) = words.first() else { continue };
        if in_path(program, path) {
            return Some(words);
        }
    }
    None
}

/// El comando que abre un terminal para correr otro programa adentro (por ejemplo `foot -e`).
///
/// Si `preferred` tiene varias palabras se usa tal cual, como prefijo. Si es un solo programa se
/// le agrega la opción para ejecutar un comando (`-e`; `--` en gnome-terminal; `start --` en
/// wezterm). Si no hay `preferred` se prueba `$TERMINAL` y después la lista de [`TERMINALS`].
pub fn terminal_command(preferred: Option<&str>, path: &[PathBuf]) -> Option<Vec<String>> {
    let from_env = std::env::var("TERMINAL").ok();
    let candidates = preferred
        .into_iter()
        .chain(from_env.as_deref())
        .map(str::to_string)
        .chain(TERMINALS.iter().map(|t| t.to_string()));
    for candidate in candidates {
        let words: Vec<String> = candidate.split_whitespace().map(str::to_string).collect();
        let Some(program) = words.first() else { continue };
        if !in_path(program, path) {
            continue;
        }
        if words.len() > 1 {
            return Some(words);
        }
        let flag: &[&str] = match program.rsplit('/').next().unwrap_or(program) {
            "gnome-terminal" | "kgx" => &["--"],
            "wezterm" => &["start", "--"],
            _ => &["-e"],
        };
        let mut command = words;
        command.extend(flag.iter().map(|f| f.to_string()));
        return Some(command);
    }
    None
}

/// Un terminal de los que conoce foo, para elegirlo en Ajustes (`foo launcher terminals`).
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct Terminal {
    /// El programa (`foot`): es lo que se guarda en `launcher.terminal`.
    pub id: String,
    /// El nombre del programa como lo escribe su autor (`WezTerm`). Es una marca: no se traduce.
    pub name: String,
    /// Está en el `PATH`.
    pub installed: bool,
}

/// Los terminales de [`TERMINALS`], en el mismo orden, y si están instalados.
pub fn terminals(path: &[PathBuf]) -> Vec<Terminal> {
    TERMINALS
        .iter()
        .map(|id| {
            let name = match *id {
                "foot" => "Foot",
                "kitty" => "kitty",
                "alacritty" => "Alacritty",
                "wezterm" => "WezTerm",
                "ghostty" => "Ghostty",
                "gnome-terminal" => "GNOME Terminal",
                "konsole" => "Konsole",
                "xterm" => "XTerm",
                other => other,
            };
            Terminal { id: id.to_string(), name: name.to_string(), installed: in_path(id, path) }
        })
        .collect()
}

fn in_path(program: &str, path: &[PathBuf]) -> bool {
    use std::os::unix::fs::PermissionsExt;
    let ok = |p: &std::path::Path| {
        std::fs::metadata(p).is_ok_and(|m| m.is_file() && m.permissions().mode() & 0o111 != 0)
    };
    if program.contains('/') {
        ok(std::path::Path::new(program))
    } else {
        path.iter().any(|dir| ok(&dir.join(program)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{Duration, Instant};

    fn path() -> Vec<PathBuf> {
        vec![PathBuf::from("/usr/bin"), PathBuf::from("/bin")]
    }

    fn wait_for(file: &std::path::Path) -> bool {
        let deadline = Instant::now() + Duration::from_secs(5);
        while Instant::now() < deadline {
            if file.exists() {
                return true;
            }
            std::thread::sleep(Duration::from_millis(20));
        }
        false
    }

    #[test]
    fn launches_a_detached_process() {
        let dir = std::env::temp_dir().join(format!("foo-launch-test-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let marker = dir.join("marca");
        let app = App {
            name: "Prueba".into(),
            exec: format!("sh -c \"echo $PWD > {}\" %U", marker.display()),
            working_dir: Some(dir.display().to_string()),
            ..App::default()
        };
        let pid = spawn(&app, None, &path()).unwrap();
        assert!(pid > 0);
        assert!(wait_for(&marker), "el proceso no corrió");
        // Corrió en la carpeta pedida.
        assert_eq!(std::fs::read_to_string(&marker).unwrap().trim(), dir.display().to_string());
    }

    #[test]
    fn runs_a_shell_command_with_pipes_and_variables() {
        let dir = std::env::temp_dir().join(format!("foo-run-test-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let marker = dir.join("salida");
        let command =
            format!("echo uno dos | tr a-z A-Z > {} && echo $HOME >> {}", marker.display(), marker.display());
        run_shell(&command, false, None, &path()).unwrap();
        assert!(wait_for(&marker));
        std::thread::sleep(Duration::from_millis(300));
        let out = std::fs::read_to_string(&marker).unwrap();
        assert!(out.starts_with("UNO DOS\n"), "{out}");
        assert!(matches!(run_shell("   ", false, None, &path()), Err(Error::Invalid(_))));
        // Un terminal que no existe no se inventa.
        let none = [PathBuf::from("/no/hay/nada")];
        assert!(matches!(
            run_shell("true", true, Some("no-existe-este-terminal"), &none),
            Err(Error::Launch(_))
        ));
    }

    /// Una carpeta con programas de mentira (ejecutables vacíos) para armar un `PATH`.
    fn fake_bin(name: &str, programs: &[&str]) -> Vec<PathBuf> {
        let dir = std::env::temp_dir().join(format!("foo-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        for program in programs {
            let file = dir.join(program);
            std::fs::write(&file, "#!/bin/sh\n").unwrap();
            std::fs::set_permissions(&file, std::os::unix::fs::PermissionsExt::from_mode(0o755)).unwrap();
        }
        vec![dir]
    }

    #[test]
    fn the_terminal_runs_tmux_and_a_program_inside() {
        let words = |v: &[&str]| v.iter().map(|s| s.to_string()).collect::<Vec<_>>();
        let path = fake_bin("terminal-argv", &["kitty", "tmux", "claude"]);
        let kitty = Some("kitty");
        assert_eq!(terminal_argv(kitty, &path, false, &[]).unwrap(), words(&["kitty"]));
        assert_eq!(
            terminal_argv(kitty, &path, true, &[]).unwrap(),
            words(&["kitty", "-e", "tmux", "new-session", "-A", "-s", "main"])
        );
        assert_eq!(
            terminal_argv(kitty, &path, false, &words(&["claude"])).unwrap(),
            words(&["kitty", "-e", "claude"])
        );
        assert_eq!(
            terminal_argv(kitty, &path, true, &words(&["claude", "--continue"])).unwrap(),
            words(&["kitty", "-e", "tmux", "new-session", "claude", "--continue"])
        );
        // Un programa que no está no abre un terminal que se cierra al toque.
        assert!(matches!(terminal_argv(kitty, &path, false, &words(&["opencode"])), Err(Error::NotFound(_))));
        // Sin tmux instalado, el terminal se abre igual.
        let no_tmux = fake_bin("terminal-argv-no-tmux", &["kitty"]);
        assert_eq!(terminal_argv(kitty, &no_tmux, true, &[]).unwrap(), words(&["kitty"]));
    }

    #[test]
    fn open_needs_something_that_exists() {
        assert!(matches!(open("/no/existe/de/verdad.txt"), Err(Error::NotFound(_))));
    }

    #[test]
    fn the_known_terminals_are_listed_with_whether_they_are_installed() {
        let dir = std::env::temp_dir().join(format!("foo-terminals-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let kitty = dir.join("kitty");
        std::fs::write(&kitty, "#!/bin/sh\n").unwrap();
        std::fs::set_permissions(&kitty, std::os::unix::fs::PermissionsExt::from_mode(0o755)).unwrap();
        let list = terminals(std::slice::from_ref(&dir));
        assert_eq!(list.len(), TERMINALS.len());
        assert_eq!(list[0], Terminal { id: "foot".into(), name: "Foot".into(), installed: false });
        assert!(list.iter().any(|t| t.id == "kitty" && t.installed));
        assert!(list.iter().filter(|t| t.id != "kitty").all(|t| !t.installed));
        assert!(list.iter().all(|t| !t.name.is_empty()));
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn failures_are_reported() {
        let missing = App { name: "Nada".into(), exec: "/no/existe/de/verdad".into(), ..App::default() };
        assert!(matches!(spawn(&missing, None, &path()), Err(Error::Launch(_))));
        let empty = App { name: "Vacía".into(), exec: "%u".into(), ..App::default() };
        assert!(matches!(spawn(&empty, None, &path()), Err(Error::Launch(_))));
    }

    #[test]
    fn an_empty_terminal_is_the_preferred_one_without_the_run_flag_or_the_first_that_exists() {
        // Con uno elegido y presente: ese, tal cual (sin `-e`) y con lo que se le haya puesto.
        let p = [PathBuf::from("/bin"), PathBuf::from("/usr/bin")];
        assert_eq!(terminal_words(Some("sh -x"), &p).unwrap(), ["sh", "-x"]);
        assert_eq!(terminal_words(Some("sh"), &p).unwrap(), ["sh"]);
        // Uno que no existe no se inventa (cae a `$TERMINAL` o a la lista; sin nada en el PATH, a ninguno).
        let none = [PathBuf::from("/no/hay/nada")];
        assert!(terminal_words(Some("no-existe-este-terminal"), &none).is_none());
        assert!(spawn_terminal(Some("no-existe-este-terminal"), &none).is_err());
    }

    #[test]
    fn terminal_needs_one_and_uses_the_right_flag() {
        let p = path();
        // Un solo programa: se le agrega -e.
        assert_eq!(terminal_command(Some("sh"), &p).unwrap(), ["sh", "-e"]);
        // Con argumentos propios se usa tal cual.
        assert_eq!(terminal_command(Some("sh -c"), &p).unwrap(), ["sh", "-c"]);
        // Uno que no existe se salta (y sigue con los demás, si hay).
        let none = terminal_command(Some("no-existe-este-terminal"), &[PathBuf::from("/no/hay/nada")]);
        assert!(none.is_none());
        // Dentro de un terminal.
        let app = App { name: "TUI".into(), exec: "htop".into(), terminal: true, ..App::default() };
        assert!(matches!(
            spawn(&app, Some("no-existe-este-terminal"), &[PathBuf::from("/no/hay/nada")]),
            Err(Error::Launch(_))
        ));
    }
}
