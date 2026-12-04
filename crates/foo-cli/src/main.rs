//! `foo`: el CLI de foo. Todo lo que puede hacer la UI se puede hacer desde acá,
//! y con `--json` la salida es estable para scripts y agentes.
//!
//! Códigos de salida: 0 ok, 1 error, 2 uso incorrecto, 3 no hay compositor soportado.

mod agent;
mod bar;
mod calendar;
mod clipboard;
mod connectivity;
mod display;
mod dock;
mod greeter;
mod keys;
mod lock;
mod machine;
mod media;
mod night;
mod notify;
mod power;
mod profile;
mod rgb;
mod screenshot;
mod skills;
mod sound;
mod terminals;
mod theme;
mod wallpaper;
mod weather;
mod welcome;
mod window;

use std::fmt;
use std::io::Write;
use std::process::ExitCode;

use foo_apps::Error as AppsError;
use foo_compositor::{connect, Compositor, Error, Event, WorkspaceRef};
use foo_config::Error as ConfigError;
use foo_i18n::t;
use foo_system::Error as SystemError;
use serde::Serialize;
use serde_json::json;

/// La ayuda de `foo help`. Cada comando es un mensaje: la primera línea es cómo se escribe y las
/// demás, qué hace (se alinean acá, así quien traduce no cuenta espacios).
fn help() -> String {
    let commands = [
        t!("cli-help-status"),
        t!("cli-help-outputs"),
        t!("cli-help-workspaces"),
        t!("cli-help-windows"),
        t!("cli-help-snapshot"),
        t!("cli-help-events"),
        t!("cli-help-focus-workspace"),
        t!("cli-help-focus-window"),
        t!("cli-help-keyboard"),
        t!("cli-help-keyboard-next"),
        t!("cli-help-keys"),
        t!("cli-help-display"),
        t!("cli-help-display-set"),
        t!("cli-help-display-revert"),
        t!("cli-help-display-keep"),
        t!("cli-help-display-power"),
        t!("cli-help-night"),
        t!("cli-help-night-switch"),
        t!("cli-help-night-temp"),
        t!("cli-help-night-auto"),
        t!("cli-help-config"),
        t!("cli-help-config-get"),
        t!("cli-help-config-set"),
        t!("cli-help-config-path"),
        t!("cli-help-agent-set"),
        t!("cli-help-agent-clear"),
        t!("cli-help-agent-status"),
        t!("cli-help-agent-hook"),
        t!("cli-help-agent-install-hooks"),
        t!("cli-help-notify-list"),
        t!("cli-help-notify-send"),
        t!("cli-help-notify-dismiss"),
        t!("cli-help-notify-clear"),
        t!("cli-help-notify-dnd"),
        t!("cli-help-notify-action"),
        t!("cli-help-notify-hold"),
        t!("cli-help-notify-apps"),
        t!("cli-help-notify-mute"),
        t!("cli-help-notify-center"),
        t!("cli-help-osd"),
        t!("cli-help-system"),
        t!("cli-help-system-info"),
        t!("cli-help-weather"),
        t!("cli-help-weather-search"),
        t!("cli-help-weather-set-city"),
        t!("cli-help-battery"),
        t!("cli-help-apps"),
        t!("cli-help-launch"),
        t!("cli-help-launch-beside"),
        t!("cli-help-browser"),
        t!("cli-help-window-cycle"),
        t!("cli-help-edit"),
        t!("cli-help-settings"),
        t!("cli-help-launcher"),
        t!("cli-help-launcher-beside"),
        t!("cli-help-launcher-terminals"),
        t!("cli-help-launcher-search"),
        t!("cli-help-emoji-search"),
        t!("cli-help-emoji-copy"),
        t!("cli-help-emoji-paste"),
        t!("cli-help-package-search"),
        t!("cli-help-package-install"),
        t!("cli-help-package-info"),
        t!("cli-help-package-remove"),
        t!("cli-help-package-status"),
        t!("cli-help-clipboard-list"),
        t!("cli-help-clipboard-copy"),
        t!("cli-help-clipboard-delete"),
        t!("cli-help-open"),
        t!("cli-help-terminal"),
        t!("cli-help-files"),
        t!("cli-help-run"),
        t!("cli-help-volume"),
        t!("cli-help-volume-set"),
        t!("cli-help-volume-step"),
        t!("cli-help-volume-mute"),
        t!("cli-help-brightness"),
        t!("cli-help-brightness-set"),
        t!("cli-help-brightness-step"),
        t!("cli-help-brightness-displays"),
        t!("cli-help-brightness-display"),
        t!("cli-help-rgb"),
        t!("cli-help-rgb-set"),
        t!("cli-help-rgb-apply"),
        t!("cli-help-mic"),
        t!("cli-help-mic-set"),
        t!("cli-help-mic-step"),
        t!("cli-help-mic-mute"),
        t!("cli-help-audio"),
        t!("cli-help-audio-default"),
        t!("cli-help-audio-app-volume"),
        t!("cli-help-audio-app-mute"),
        t!("cli-help-skills"),
        t!("cli-help-skills-sync"),
        t!("cli-help-power"),
        t!("cli-help-power-menu"),
        t!("cli-help-power-now"),
        t!("cli-help-power-info"),
        t!("cli-help-dock"),
        t!("cli-help-screenshot"),
        t!("cli-help-screenshot-take"),
        t!("cli-help-lock"),
        t!("cli-help-power-profile"),
        t!("cli-help-power-profile-set"),
        t!("cli-help-greeter"),
        t!("cli-help-greeter-test"),
        t!("cli-help-greeter-sync"),
        t!("cli-help-welcome"),
        t!("cli-help-welcome-check"),
        t!("cli-help-theme"),
        t!("cli-help-theme-list"),
        t!("cli-help-theme-set"),
        t!("cli-help-theme-color"),
        t!("cli-help-theme-auto"),
        t!("cli-help-theme-mode"),
        t!("cli-help-theme-font"),
        t!("cli-help-theme-mono-font"),
        t!("cli-help-theme-reset"),
        t!("cli-help-theme-radius"),
        t!("cli-help-theme-export"),
        t!("cli-help-theme-color-scheme"),
        t!("cli-help-bar"),
        t!("cli-help-bar-modules"),
        t!("cli-help-bar-move"),
        t!("cli-help-bar-reset"),
        t!("cli-help-calendar"),
        t!("cli-help-calendar-events"),
        t!("cli-help-calendar-add"),
        t!("cli-help-calendar-edit"),
        t!("cli-help-calendar-remove"),
        t!("cli-help-stats"),
        t!("cli-help-wallpaper"),
        t!("cli-help-wallpaper-set"),
        t!("cli-help-wallpaper-step"),
        t!("cli-help-wallpaper-monitor"),
        t!("cli-help-wallpaper-auto"),
        t!("cli-help-wallpaper-toggle"),
        t!("cli-help-wallpaper-list"),
        t!("cli-help-wallpaper-picker"),
        t!("cli-help-media"),
        t!("cli-help-media-control"),
        t!("cli-help-media-seek"),
        t!("cli-help-media-position"),
        t!("cli-help-media-modes"),
        t!("cli-help-media-volume"),
        t!("cli-help-media-raise"),
        t!("cli-help-network"),
        t!("cli-help-network-wifi-toggle"),
        t!("cli-help-network-wifi-list"),
        t!("cli-help-network-wifi-scan"),
        t!("cli-help-network-wifi-connect"),
        t!("cli-help-network-wifi-disconnect"),
        t!("cli-help-network-airplane"),
        t!("cli-help-network-saved"),
        t!("cli-help-network-forget"),
        t!("cli-help-bluetooth"),
        t!("cli-help-bluetooth-toggle"),
        t!("cli-help-bluetooth-devices"),
        t!("cli-help-bluetooth-connect"),
        t!("cli-help-bluetooth-scan"),
        t!("cli-help-bluetooth-pair"),
        t!("cli-help-bluetooth-forget"),
        t!("cli-help-bluetooth-discoverable"),
        t!("cli-help-version"),
        t!("cli-help-help"),
    ];
    let (title, usage_title, usage) =
        (t!("cli-help-title"), t!("cli-help-usage-title"), t!("cli-help-usage"));
    let mut out = format!("{title}\n\n{usage_title}\n    {usage}\n\n{}\n", t!("cli-help-commands-title"));
    for entry in &commands {
        help_entry(&mut out, entry);
    }
    out.push_str(&format!("\n{}\n", t!("cli-help-options-title")));
    help_entry(&mut out, &t!("cli-help-option-json"));
    out.push_str(&format!("\n{}\n", t!("cli-help-variables-title")));
    help_entry(&mut out, &t!("cli-help-variable-compositor"));
    out.push_str(&format!("\n{}\n    {}\n", t!("cli-help-exit-codes-title"), t!("cli-help-exit-codes")));
    out
}

/// Escribe una entrada de la ayuda: la sintaxis en la columna 4 y la descripción en la 28 (en la
/// misma línea si la sintaxis entra, si no abajo).
fn help_entry(out: &mut String, entry: &str) {
    const COLUMN: usize = 24;
    let mut lines = entry.lines().map(str::trim);
    let syntax = lines.next().unwrap_or_default();
    let mut description = lines.peekable();
    match description.peek() {
        Some(first) if syntax.chars().count() < COLUMN => {
            out.push_str(&format!("    {syntax:<COLUMN$}{first}\n"));
            description.next();
        }
        _ => out.push_str(&format!("    {syntax}\n")),
    }
    for line in description {
        out.push_str(&format!("    {:COLUMN$}{line}\n", ""));
    }
}

enum CliError {
    Usage(String),
    Compositor(Error),
    Config(ConfigError),
    System(SystemError),
    Apps(AppsError),
    /// `food` no está corriendo o no respondió.
    Food(String),
}

impl From<AppsError> for CliError {
    fn from(e: AppsError) -> Self {
        CliError::Apps(e)
    }
}

impl From<SystemError> for CliError {
    fn from(e: SystemError) -> Self {
        CliError::System(e)
    }
}

impl From<ConfigError> for CliError {
    fn from(e: ConfigError) -> Self {
        CliError::Config(e)
    }
}

impl From<Error> for CliError {
    fn from(e: Error) -> Self {
        CliError::Compositor(e)
    }
}

impl fmt::Display for CliError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            CliError::Usage(msg) => write!(f, "{msg}"),
            CliError::Compositor(e) => write!(f, "{e}"),
            CliError::Config(e) => write!(f, "{e}"),
            CliError::System(e) => write!(f, "{e}"),
            CliError::Apps(e) => write!(f, "{e}"),
            CliError::Food(msg) => write!(f, "{msg}"),
        }
    }
}

impl CliError {
    fn kind(&self) -> &'static str {
        match self {
            CliError::Usage(_) => "usage",
            CliError::Compositor(e) => e.kind(),
            CliError::Config(ConfigError::Invalid(_)) => "invalid_config",
            CliError::Config(ConfigError::Io(_)) => "io",
            CliError::System(SystemError::Invalid(_)) => "invalid_argument",
            CliError::System(SystemError::Unavailable(_)) => "unavailable",
            CliError::System(SystemError::Failed(_)) => "failed",
            CliError::System(SystemError::PinRequired(_)) => "pin_required",
            CliError::Apps(AppsError::NotFound(_)) => "not_found",
            CliError::Apps(AppsError::Invalid(_)) => "invalid_argument",
            CliError::Apps(AppsError::Launch(_)) => "launch_failed",
            CliError::Food(_) => "food_unavailable",
        }
    }

    fn exit_code(&self) -> u8 {
        match self {
            CliError::Usage(_)
            | CliError::Compositor(Error::InvalidArgument(_))
            | CliError::Config(ConfigError::Invalid(_))
            | CliError::System(SystemError::Invalid(_))
            | CliError::Apps(AppsError::Invalid(_)) => 2,
            CliError::Config(ConfigError::Io(_))
            | CliError::System(
                SystemError::Unavailable(_) | SystemError::Failed(_) | SystemError::PinRequired(_),
            )
            | CliError::Apps(AppsError::NotFound(_) | AppsError::Launch(_))
            | CliError::Food(_) => 1,
            CliError::Compositor(Error::NoCompositor | Error::Unsupported(_)) => 3,
            CliError::Compositor(_) => 1,
        }
    }
}

fn main() -> ExitCode {
    // Rust ignora SIGPIPE y `println!` entra en pánico si la salida se cierra (por ejemplo
    // `foo windows | head`). Un CLI tiene que terminar en silencio, como cualquier otro.
    // SAFETY: restablecer la acción por defecto de una señal es seguro y se hace antes de todo.
    unsafe {
        libc::signal(libc::SIGPIPE, libc::SIG_DFL);
    }

    // El idioma, antes de escribir nada. Si la configuración no se puede leer, sigue al sistema.
    let language =
        foo_config::load().map(|c| c.language.as_str().to_string()).unwrap_or_else(|_| "auto".into());
    foo_i18n::set_language(&language);

    let mut json = std::env::var("FOO_JSON").is_ok_and(|v| v == "1");
    let mut words = Vec::new();
    for arg in std::env::args().skip(1) {
        match arg.as_str() {
            "-j" | "--json" => json = true,
            _ => words.push(arg),
        }
    }
    let words: Vec<&str> = words.iter().map(String::as_str).collect();

    match words.as_slice() {
        [] | ["help"] | ["-h"] | ["--help"] => {
            print!("{}", help());
            return ExitCode::SUCCESS;
        }
        ["version"] | ["--version"] | ["-V"] => {
            if json {
                println!("{}", json!({ "version": env!("CARGO_PKG_VERSION") }));
            } else {
                println!("foo {}", env!("CARGO_PKG_VERSION"));
            }
            return ExitCode::SUCCESS;
        }
        _ => {}
    }

    match run(&words, json) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            if json {
                eprintln!("{}", json!({ "error": { "kind": e.kind(), "message": e.to_string() } }));
            } else {
                eprintln!("foo: {e}");
                if matches!(e, CliError::Usage(_)) {
                    eprintln!("{}", t!("cli-try-help"));
                }
            }
            ExitCode::from(e.exit_code())
        }
    }
}

fn run(words: &[&str], json: bool) -> Result<(), CliError> {
    // Lo que muestra Ajustes: el clima, este equipo, el perfil de energía, los atajos, los terminales y
    // el inicio de sesión. Van primero porque comparten comienzo con otros (`system`, `power`, `launcher`).
    type Handler = fn(&[&str], bool) -> Option<Result<(), CliError>>;
    let settings_data: [Handler; 6] = [
        weather::command,
        machine::command,
        profile::command,
        keys::command,
        terminals::command,
        greeter::command,
    ];
    if let Some(result) = settings_data.iter().find_map(|command| command(words, json)) {
        return result;
    }

    // Los atajos de ventanas y de edición (`window cycle`, `browser`, `edit`, `launch … --beside`). Va
    // antes que las aplicaciones, que dan error de uso para cualquier otro `launch …`.
    if let Some(result) = window::command(words, json) {
        return result;
    }

    // El estado de los agentes de código (los foodies) pasa por food.
    if let Some(result) = agent::command(words, json) {
        return result;
    }
    // El portapapeles y los trabajos de paquetes del lanzador (`package remove|status`).
    if let Some(result) = clipboard::command(words, json) {
        return result;
    }

    // El orden de los módulos de la barra: lee y escribe la configuración.
    // Los monitores (modo, escala, rotación) y la luz nocturna: la página «Pantalla» de Ajustes.
    if let Some(result) = display::command(words, json) {
        return result;
    }
    if let Some(result) = night::command(words, json) {
        return result;
    }
    // Las luces RGB (OpenRGB y los LEDs del kernel): la página «RGB» de Ajustes.
    if let Some(result) = rgb::command(words, json) {
        return result;
    }

    if let Some(result) = bar::command(words, json) {
        return result;
    }

    // El calendario y las estadísticas de CPU y memoria: leen la fecha, la configuración y /proc.
    if let Some(result) = calendar::command(words, json) {
        return result;
    }

    // El fondo de pantalla también: lee y escribe la configuración.
    if let Some(result) = wallpaper::command(words, json) {
        return result;
    }

    // El dock, las capturas y la pantalla de bloqueo (docs/adr/0018-dock-screenshots-lock.md).
    type Ui = fn(&[&str], bool) -> Option<Result<(), CliError>>;
    let dock_shot_lock: [Ui; 3] = [dock::command, screenshot::command, lock::command];
    if let Some(result) = dock_shot_lock.iter().find_map(|command| command(words, json)) {
        return result;
    }

    // Apagar, reiniciar, suspender y cerrar sesión: `systemctl` y `loginctl`, sin compositor.
    if let Some(result) = power::command(words, json) {
        return result;
    }

    // Las skills de los agentes: archivos y enlaces, sin compositor.
    if let Some(result) = skills::command(words, json) {
        return result;
    }

    // La bienvenida: la marca de «ya se vio» es un archivo, y abrirla le pide a food que avise a la UI.
    if let Some(result) = welcome::command(words, json) {
        return result;
    }

    // Los temas de colores no necesitan compositor: leen y escriben la configuración.
    if let Some(result) = theme::command(words, json) {
        return result;
    }

    // Los reproductores de música (MPRIS): hablan directo con el bus de la sesión.
    if let Some(result) = media::command(words, json) {
        return result;
    }

    // Las notificaciones también: las guarda `food`, que es el servidor.
    if let Some(result) = notify::command(words, json) {
        return result;
    }

    // Las aplicaciones y el lanzador tampoco.
    if let Some(result) = apps_command(words, json) {
        return result;
    }

    // El modo avión, las redes guardadas, la visibilidad del Bluetooth y el mezclador tampoco. Van
    // antes que `system_command`, que da error de uso para cualquier otro `network ...`.
    if let Some(result) = connectivity::command(words, json).or_else(|| sound::command(words, json)) {
        return result;
    }

    // El sistema (audio, red, Bluetooth) tampoco.
    if let Some(result) = system_command(words, json) {
        return result;
    }

    // La configuración no necesita compositor.
    if let ["config", rest @ ..] = words {
        return config_command(rest, json);
    }

    // Validamos el comando antes de conectarnos, así un error de uso no depende
    // de que haya un compositor corriendo.
    let command = match words {
        ["status"] => Command::Status,
        ["outputs"] => Command::Outputs,
        ["workspaces"] => Command::Workspaces,
        ["windows"] => Command::Windows,
        ["snapshot"] => Command::Snapshot,
        ["events"] => Command::Events,
        ["focus", "workspace", target] => Command::FocusWorkspace(target.parse()?),
        ["focus", "workspace"] => return Err(CliError::Usage(t!("cli-focus-missing-workspace"))),
        ["focus", "window", id] => match id.parse::<u64>() {
            Ok(id) => Command::FocusWindow(id),
            Err(_) => return Err(CliError::Usage(t!("cli-focus-window-id-invalid", value = *id))),
        },
        ["focus", "window"] => return Err(CliError::Usage(t!("cli-focus-missing-window"))),
        ["keyboard"] => Command::Keyboard,
        ["keyboard", "next"] => Command::KeyboardNext,
        ["keyboard", ..] => return Err(CliError::Usage(t!("cli-keyboard-usage"))),
        _ => return Err(CliError::Usage(t!("cli-unknown-command", command = words.join(" ")))),
    };

    let compositor = connect()?;
    command.execute(&*compositor, json)
}

enum Command {
    Status,
    Outputs,
    Workspaces,
    Windows,
    Snapshot,
    Events,
    FocusWorkspace(WorkspaceRef),
    FocusWindow(u64),
    Keyboard,
    KeyboardNext,
}

impl Command {
    fn execute(self, c: &dyn Compositor, json: bool) -> Result<(), CliError> {
        match self {
            Command::Status => status(c, json),
            Command::Outputs => {
                let outputs = c.outputs()?;
                if json {
                    return print_json(&outputs);
                }
                for o in outputs {
                    println!(
                        "{} {:<10} {}",
                        mark(o.focused, false),
                        o.name,
                        o.description.unwrap_or_default()
                    );
                }
                Ok(())
            }
            Command::Workspaces => {
                let snapshot = c.snapshot()?;
                if json {
                    return print_json(&snapshot.workspaces);
                }
                for w in snapshot.workspaces {
                    let label = w.name.unwrap_or_else(|| w.idx.to_string());
                    println!(
                        "{} {:>2}  {:<12} {:<10} {}",
                        mark(w.focused, w.active),
                        w.idx,
                        label,
                        w.output.unwrap_or_default(),
                        t!("cli-workspaces-windows", count = w.windows)
                    );
                }
                Ok(())
            }
            Command::Windows => {
                let windows = c.windows()?;
                if json {
                    return print_json(&windows);
                }
                for w in windows {
                    println!(
                        "{} {:<16} ws {:<5} {:<20} {}",
                        mark(w.focused, false),
                        w.id,
                        w.workspace_id.map(|id| id.to_string()).unwrap_or_default(),
                        w.app_id.unwrap_or_default(),
                        w.title.unwrap_or_default()
                    );
                }
                Ok(())
            }
            Command::Snapshot => print_json(&c.snapshot()?),
            Command::Events => {
                c.subscribe(&mut |event: Event| print_line(&event))?;
                Ok(())
            }
            Command::FocusWorkspace(target) => {
                c.focus_workspace(&target)?;
                if json {
                    println!("{}", json!({ "ok": true }));
                }
                Ok(())
            }
            Command::FocusWindow(id) => {
                c.focus_window(id)?;
                if json {
                    println!("{}", json!({ "ok": true }));
                }
                Ok(())
            }
            Command::Keyboard => {
                let keyboard = c.keyboard()?;
                if json {
                    return print_json(&keyboard);
                }
                if keyboard.layouts.is_empty() {
                    println!("{}", t!("cli-keyboard-none"));
                }
                for (i, layout) in keyboard.layouts.iter().enumerate() {
                    let current = i == keyboard.current as usize;
                    let short = if current { keyboard.short.as_str() } else { "" };
                    println!("{} {short:<3} {layout}", mark(current, false));
                }
                Ok(())
            }
            Command::KeyboardNext => {
                c.next_keyboard_layout()?;
                if json {
                    println!("{}", json!({ "ok": true }));
                }
                Ok(())
            }
        }
    }
}

fn config_command(args: &[&str], json: bool) -> Result<(), CliError> {
    match args {
        [] => {
            let config = foo_config::load()?;
            if json {
                return print_json(&config);
            }
            let value = serde_json::to_value(&config).map_err(Error::from)?;
            print_flat("", &value);
            Ok(())
        }
        ["path"] => {
            let path = foo_config::path();
            if json {
                return print_json(&json!({ "path": path }));
            }
            println!("{}", path.display());
            Ok(())
        }
        ["get", key] => {
            let value = foo_config::load()?.get(key).ok_or_else(|| {
                CliError::Config(ConfigError::Invalid(t!("cli-config-unknown-key", key = *key)))
            })?;
            if json {
                return print_json(&json!({ "key": key, "value": value }));
            }
            match value.as_str() {
                Some(text) => println!("{text}"),
                None => println!("{value}"),
            }
            Ok(())
        }
        ["set", key, value] => {
            let config = foo_config::set_in(&foo_config::path(), key, value)?;
            if json {
                return print_json(&config);
            }
            Ok(())
        }
        ["get"] | ["set"] | ["set", _] => Err(CliError::Usage(t!("cli-config-usage"))),
        _ => Err(CliError::Usage(t!("cli-unknown-command", command = format!("config {}", args.join(" "))))),
    }
}

/// Comandos de aplicaciones y del lanzador. `None` si `words` no es uno de ellos.
fn apps_command(words: &[&str], json: bool) -> Option<Result<(), CliError>> {
    use foo_apps::{desktop, history, launch, search, Sources};

    Some(match words {
        ["apps", rest @ ..] => {
            let mut limit = 25usize;
            let mut query = Vec::new();
            let mut args = rest.iter();
            while let Some(arg) = args.next() {
                if *arg == "--limit" {
                    match args.next().and_then(|n| n.parse::<usize>().ok()).filter(|n| *n > 0) {
                        Some(n) => limit = n,
                        None => return Some(Err(CliError::Usage(t!("cli-limit-invalid")))),
                    }
                } else {
                    query.push(*arg);
                }
            }
            let apps = desktop::load(&Sources::from_env());
            let found =
                search::search(&apps, &query.join(" "), &foo_apps::History::load(), history::now(), limit);
            if json {
                return Some(print_json(&found));
            }
            for app in found {
                println!("{:<30} {}", app.name, app.id.strip_suffix(".desktop").unwrap_or(&app.id));
            }
            Ok(())
        }
        ["launch", target] => {
            let sources = Sources::from_env();
            let apps = desktop::load(&sources);
            let app = match foo_apps::find(&apps, target) {
                Ok(app) => app,
                Err(e) => return Some(Err(e.into())),
            };
            // Si la configuración no se puede leer se lanza igual, con el terminal por defecto.
            let terminal = foo_config::load().ok().map(|c| c.launcher.terminal).filter(|t| !t.is_empty());
            let pid = match launch::spawn(app, terminal.as_deref(), &sources.path) {
                Ok(pid) => pid,
                Err(e) => return Some(Err(e.into())),
            };
            // El historial es una comodidad: si no se puede guardar, no es un error.
            let _ = history::record_launch(&app.id);
            if json {
                println!("{}", json!({ "ok": true, "id": app.id, "pid": pid }));
            }
            Ok(())
        }
        ["launch", ..] => Err(CliError::Usage(t!("cli-launch-usage"))),
        ["settings", rest @ ..] if rest.len() <= 2 => {
            // foo settings [open|close|toggle] [pestaña]  (o solo la pestaña, que abre la ventana ahí)
            // Las páginas del diseño y, con `settings.extra_pages`, foodies, animaciones, sistema y RGB.
            const TABS: [&str; 18] = [
                "bar",
                "display",
                "theme",
                "wallpaper",
                "dock",
                "network",
                "bluetooth",
                "sound",
                "notifications",
                "launcher",
                "power",
                "lock",
                "keys",
                "about",
                "foodies",
                "animations",
                "system",
                "rgb",
            ];
            let (action, tab) = match rest {
                [] => ("open", None),
                [a @ ("open" | "close" | "toggle")] => (*a, None),
                [a @ ("open" | "close" | "toggle"), t] => (*a, Some(*t)),
                [t] => ("open", Some(*t)),
                _ => return Some(Err(CliError::Usage(t!("cli-settings-usage")))),
            };
            if let Some(t) = tab {
                if !TABS.contains(&t) {
                    let tabs = TABS.join(", ");
                    return Some(Err(CliError::Usage(t!("cli-settings-unknown-tab", tab = t, tabs = tabs))));
                }
            }
            food_request(&json!({ "request": "settings", "action": action, "tab": tab.unwrap_or("") })).map(
                |_| {
                    if json {
                        println!("{}", json!({ "ok": true }));
                    }
                },
            )
        }
        ["settings", ..] => Err(CliError::Usage(t!("cli-settings-usage"))),
        // `--beside`: la aplicación que se elija se abre al lado de la ventana con foco (`Ctrl+Mod+Space`).
        ["launcher", action @ ("toggle" | "open"), "--beside"] => {
            food_request(&json!({ "request": "launcher", "action": action, "beside": true })).map(|_| {
                if json {
                    println!("{}", json!({ "ok": true }));
                }
            })
        }
        ["launcher", action @ ("toggle" | "open" | "close"), tab @ ..] if tab.len() <= 1 => {
            let mut request = json!({ "request": "launcher", "action": action });
            if let [tab] = tab {
                if foo_apps::launcher::Tab::from_name(tab).is_none() {
                    return Some(Err(CliError::Usage(t!("cli-launcher-tab-invalid"))));
                }
                request["tab"] = json!(tab);
            }
            food_request(&request).map(|_| {
                if json {
                    println!("{}", json!({ "ok": true }));
                }
            })
        }
        ["launcher", "search", rest @ ..] => {
            let mut limit = None;
            let mut tab = None;
            let mut query = Vec::new();
            let mut args = rest.iter();
            while let Some(arg) = args.next() {
                if *arg == "--limit" {
                    match args.next().and_then(|n| n.parse::<u64>().ok()).filter(|n| *n > 0) {
                        Some(n) => limit = Some(n),
                        None => return Some(Err(CliError::Usage(t!("cli-limit-invalid")))),
                    }
                } else if *arg == "--tab" {
                    match args.next().filter(|t| foo_apps::launcher::Tab::from_name(t).is_some()) {
                        Some(t) => tab = Some(*t),
                        None => return Some(Err(CliError::Usage(t!("cli-launcher-tab-invalid")))),
                    }
                } else {
                    query.push(*arg);
                }
            }
            let mut request = json!({ "request": "launcher_search", "query": query.join(" ") });
            if let Some(limit) = limit {
                request["limit"] = json!(limit);
            }
            if let Some(tab) = tab {
                request["tab"] = json!(tab);
            }
            let reply = match food_request(&request) {
                Ok(reply) => reply,
                Err(e) => return Some(Err(e)),
            };
            let output = &reply["ok"];
            if json {
                return Some(print_json(output));
            }
            if let Some(note) = output["note"].as_str() {
                println!("({note})");
            }
            for item in output["results"].as_array().into_iter().flatten() {
                let subtitle = item["subtitle"].as_str().map(|s| format!("  — {s}")).unwrap_or_default();
                println!(
                    "{:<8} {}{subtitle}",
                    item["kind"].as_str().unwrap_or("?"),
                    item["title"].as_str().unwrap_or("")
                );
            }
            Ok(())
        }
        ["launcher", ..] => Err(CliError::Usage(t!("cli-launcher-usage"))),
        ["emoji", "search", rest @ ..] => {
            let mut limit = 30usize;
            let mut query = Vec::new();
            let mut args = rest.iter();
            while let Some(arg) = args.next() {
                if *arg == "--limit" {
                    match args.next().and_then(|n| n.parse::<usize>().ok()).filter(|n| *n > 0) {
                        Some(n) => limit = n,
                        None => return Some(Err(CliError::Usage(t!("cli-limit-invalid")))),
                    }
                } else {
                    query.push(*arg);
                }
            }
            let found = foo_apps::emoji::search(
                foo_apps::emoji::all(),
                &query.join(" "),
                limit,
                &foo_apps::History::load(),
                history::now(),
            );
            if json {
                let items: Vec<_> = found
                    .iter()
                    .map(|e| json!({ "emoji": e.emoji, "name": e.name_es, "name_en": e.name_en, "group": e.group }))
                    .collect();
                return Some(print_json(&items));
            }
            // El nombre en el idioma de la persona (los emojis traen español e inglés).
            let spanish = foo_i18n::current().locale().starts_with("es");
            for e in found {
                println!("{}  {}", e.emoji, if spanish { &e.name_es } else { &e.name_en });
            }
            Ok(())
        }
        ["emoji", "copy", emoji] => {
            let sources = Sources::from_env();
            if let Err(e) = foo_apps::emoji::copy(emoji, &sources.path) {
                return Some(Err(e.into()));
            }
            // El historial es una comodidad: sube los emojis que más se usan.
            let _ = history::record_launch(&foo_apps::emoji::history_id(emoji));
            if json {
                println!("{}", json!({ "ok": true }));
            }
            Ok(())
        }
        ["emoji", "paste", emoji] => {
            let sources = Sources::from_env();
            let delay = std::env::var("FOO_PASTE_DELAY_MS")
                .ok()
                .and_then(|v| v.parse::<u64>().ok())
                .map_or(foo_apps::emoji::DEFAULT_PASTE_DELAY, std::time::Duration::from_millis);
            let pasted = match foo_apps::emoji::paste(emoji, &sources.path, delay) {
                Ok(pasted) => pasted,
                Err(e) => return Some(Err(e.into())),
            };
            let _ = history::record_launch(&foo_apps::emoji::history_id(emoji));
            if json {
                println!(
                    "{}",
                    json!({ "ok": true, "typed": pasted.typed, "copied": pasted.copied, "note": pasted.note })
                );
            } else if let Some(note) = &pasted.note {
                // No es un error: el emoji quedó copiado. Se avisa por la salida de error.
                eprintln!("foo: {note}");
            }
            Ok(())
        }
        ["emoji", ..] => Err(CliError::Usage(t!("cli-emoji-usage"))),
        ["package", "search", rest @ ..] => {
            let mut limit = 25usize;
            let mut query = Vec::new();
            let mut args = rest.iter();
            while let Some(arg) = args.next() {
                if *arg == "--limit" {
                    match args.next().and_then(|n| n.parse::<usize>().ok()).filter(|n| *n > 0) {
                        Some(n) => limit = n,
                        None => return Some(Err(CliError::Usage(t!("cli-limit-invalid")))),
                    }
                } else {
                    query.push(*arg);
                }
            }
            let sources = Sources::from_env();
            // Dónde buscar y desde cuántas letras: lo mismo que el lanzador (`launcher.packages.*`).
            let config = foo_config::load().unwrap_or_default().launcher.packages;
            let options = foo_apps::packages::SearchOptions {
                aur: config.aur,
                flatpak: config.flatpak,
                min_chars: config.min_chars as usize,
            };
            let found = foo_apps::packages::search_with(&query.join(" "), limit, &sources.path, &options);
            if json {
                return Some(print_json(&json!({ "packages": found.packages, "notes": found.notes })));
            }
            for p in &found.packages {
                let installed =
                    if p.installed { format!(" {}", t!("cli-package-installed")) } else { String::new() };
                println!("{}/{} {}{installed}", p.repo, p.name, p.version);
                if !p.description.is_empty() {
                    println!("    {}", p.description);
                }
            }
            for note in &found.notes {
                eprintln!("({note})");
            }
            Ok(())
        }
        ["package", "install", rest @ ..] => {
            let usage = t!("cli-package-install-usage");
            let (mut aur, mut flatpak, mut terminal, mut name) = (false, false, false, None);
            for word in rest {
                match *word {
                    "--aur" => aur = true,
                    "--flatpak" => flatpak = true,
                    "--terminal" => terminal = true,
                    other if !other.starts_with("--") && name.is_none() => name = Some(other),
                    _ => return Some(Err(CliError::Usage(usage))),
                }
            }
            let Some(name) = name else { return Some(Err(CliError::Usage(usage))) };
            let origin = match foo_apps::packages::resolve_origin(aur, flatpak, &Sources::from_env().path) {
                Ok(origin) => origin,
                Err(e) => return Some(Err(e.into())),
            };
            if terminal {
                package_in_terminal(name, json, |name| foo_apps::packages::install_script(name, origin))
            } else {
                package_in_background(name, origin, json)
            }
        }
        // Internos del instalador del AUR (ver docs/adr/0015-ayudante-privilegiado-del-aur.md): no los
        // usa una persona. `broker` lo corre `pkexec` como root; `pacman` es lo que `yay` llama como
        // `--sudo`; `broker-done` apaga el ayudante.
        ["package", "broker", socket, name] => package_broker(socket, name),
        ["package", "broker-done", socket] => {
            let socket = std::path::Path::new(socket);
            foo_apps::broker::send(socket, &foo_apps::broker::Request::Done, &mut std::io::sink())
                .map(|_| ())
                .map_err(|e| {
                    AppsError::Launch(t!("cli-package-broker-unreachable", error = e.to_string())).into()
                })
        }
        ["pacman", args @ ..] => pacman_shim(args),
        ["package", "info", rest @ ..] => {
            let (flatpak, name) = match rest {
                ["--flatpak", name] => (true, *name),
                [name] if !name.starts_with("--") => (false, *name),
                _ => return Some(Err(CliError::Usage(t!("cli-package-info-usage")))),
            };
            match foo_apps::packages::resolve_origin(false, flatpak, &Sources::from_env().path) {
                Ok(origin) => {
                    package_in_terminal(name, json, |name| foo_apps::packages::info_script(name, origin))
                }
                Err(e) => Err(e.into()),
            }
        }
        ["package", ..] => Err(CliError::Usage(t!("cli-package-usage"))),
        ["open", target] => match launch::open(target) {
            Ok(pid) => {
                if json {
                    println!("{}", json!({ "ok": true, "pid": pid }));
                }
                Ok(())
            }
            Err(e) => Err(e.into()),
        },
        ["open", ..] => Err(CliError::Usage(t!("cli-open-usage"))),
        // Un terminal (el de `launcher.terminal`, `$TERMINAL` o el primero que haya): vacío, en una
        // sesión nueva de tmux (`--tmux`) o corriendo un programa (`-- claude`).
        ["terminal", rest @ ..] => {
            let Some((tmux, program)) = terminal_args(rest) else {
                return Some(Err(CliError::Usage(t!("cli-terminal-usage"))));
            };
            let terminal = foo_config::load().ok().map(|c| c.launcher.terminal).filter(|t| !t.is_empty());
            let path = Sources::from_env().path;
            match launch::spawn_terminal_running(terminal.as_deref(), &path, tmux, &program) {
                Ok(pid) => {
                    if json {
                        println!("{}", json!({ "ok": true, "pid": pid }));
                    }
                    Ok(())
                }
                Err(e) => Err(e.into()),
            }
        }
        // El gestor de archivos: abre una carpeta (la personal si no se dice cuál) con el que esté por defecto.
        ["files"] | ["files", _] => {
            let target = match words {
                ["files", path] => path.to_string(),
                _ => std::env::var("HOME").unwrap_or_else(|_| "/".into()),
            };
            match launch::open(&target) {
                Ok(pid) => {
                    if json {
                        println!("{}", json!({ "ok": true, "pid": pid }));
                    }
                    Ok(())
                }
                Err(e) => Err(e.into()),
            }
        }
        ["run", rest @ ..] => {
            let (in_terminal, command) = match rest {
                ["--terminal", command @ ..] => (true, command),
                command => (false, command),
            };
            let terminal = foo_config::load().ok().map(|c| c.launcher.terminal).filter(|t| !t.is_empty());
            let sources = Sources::from_env();
            match launch::run_shell(&command.join(" "), in_terminal, terminal.as_deref(), &sources.path) {
                Ok(pid) => {
                    if json {
                        println!("{}", json!({ "ok": true, "pid": pid }));
                    }
                    Ok(())
                }
                Err(e) => Err(e.into()),
            }
        }
        _ => return None,
    })
}

/// Instala un paquete en segundo plano, sin terminal: la contraseña la pide `pkexec` y el avance se
/// avisa con notificaciones (ver `packages::install_background_script`). Devuelve enseguida.
fn package_in_background(name: &str, origin: foo_apps::packages::Origin, json: bool) -> Result<(), CliError> {
    if !foo_apps::packages::valid_name(name) {
        return Err(AppsError::Invalid(t!("cli-package-invalid-name", name = name)).into());
    }
    let log = foo_apps::packages::install_log_path(name);
    // Que `foo package status` no muestre el resultado de una instalación anterior mientras arranca.
    foo_apps::packages::begin_job(&log)
        .map_err(|e| AppsError::Launch(t!("cli-package-job-failed", error = e.to_string())))?;
    // Un paquete del AUR usa el ayudante (2 contraseñas en vez de 5) si este `foo` es de fiar para que
    // root lo corra; si no, cada paso de pacman pide la suya.
    let broker = if origin == foo_apps::packages::Origin::Aur {
        foo_apps::broker::trusted_binary().and_then(|binary| {
            let socket = foo_apps::packages::broker_socket_path();
            std::fs::create_dir_all(socket.parent()?).ok()?;
            Some(foo_apps::packages::Broker { foo: binary, socket })
        })
    } else {
        None
    };
    let script = foo_apps::packages::install_background_script(name, origin, &log, broker.as_ref());
    let sources = foo_apps::Sources::from_env();
    let pid = foo_apps::launch::run_shell(&script, false, None, &sources.path)?;
    if json {
        println!("{}", json!({ "ok": true, "pid": pid, "log": log, "broker": broker.is_some() }));
    }
    Ok(())
}

/// El ayudante privilegiado del instalador del AUR. Lo corre `pkexec`, o sea como root: el usuario
/// que autorizó es `PKEXEC_UID`. Escucha en `socket` hasta que le avisan que terminó.
fn package_broker(socket: &str, name: &str) -> Result<(), CliError> {
    let Some(uid) = std::env::var("PKEXEC_UID").ok().and_then(|v| v.parse::<u32>().ok()) else {
        return Err(CliError::Usage(t!("cli-package-broker-needs-pkexec")));
    };
    if !foo_apps::packages::valid_name(name) {
        return Err(AppsError::Invalid(t!("cli-package-invalid-name", name = name)).into());
    }
    let socket = std::path::Path::new(socket);
    if !socket.is_absolute() {
        return Err(AppsError::Invalid(t!("cli-package-broker-socket-relative")).into());
    }
    foo_apps::broker::serve(socket, uid, &foo_apps::broker::Options::default())
        .map_err(|e| AppsError::Launch(t!("cli-package-broker-failed", error = e.to_string())).into())
}

/// Lo que `yay` llama como `--sudo foo`: `foo pacman <argumentos>`. Un paso que el ayudante puede
/// hacer (`-S` de repositorio o `-D`) se le manda; cualquier otro, incluido el `-U` que instala el
/// archivo compilado, va con su propio `pkexec`, con su diálogo. Si no hay ayudante o no responde,
/// también cae a `pkexec`. Termina con el código de salida de pacman.
fn pacman_shim(args: &[&str]) -> Result<(), CliError> {
    use std::io::Write;
    use std::os::unix::process::CommandExt;

    let args: Vec<String> = args.iter().map(|a| a.to_string()).collect();
    if let (Some(request), Some(socket)) =
        (foo_apps::broker::classify(&args), std::env::var_os(foo_apps::broker::SOCKET_ENV))
    {
        let mut out = std::io::stdout();
        if let Ok(code) = foo_apps::broker::send(std::path::Path::new(&socket), &request, &mut out) {
            let _ = out.flush();
            std::process::exit(code);
        }
    }
    // `exec` solo vuelve si falla.
    let error = std::process::Command::new("pkexec").arg("pacman").args(&args).exec();
    Err(AppsError::Launch(t!("cli-pkexec-failed", error = error.to_string())).into())
}

/// Corre en un terminal el script de un paquete (instalar o mostrar información). El nombre se valida
/// antes de armar el script.
fn package_in_terminal(name: &str, json: bool, script: impl Fn(&str) -> String) -> Result<(), CliError> {
    if !foo_apps::packages::valid_name(name) {
        return Err(AppsError::Invalid(t!("cli-package-invalid-name", name = name)).into());
    }
    let terminal = foo_config::load().ok().map(|c| c.launcher.terminal).filter(|t| !t.is_empty());
    let sources = foo_apps::Sources::from_env();
    let pid = foo_apps::launch::run_shell(&script(name), true, terminal.as_deref(), &sources.path)?;
    if json {
        println!("{}", json!({ "ok": true, "pid": pid }));
    }
    Ok(())
}

/// Le pide a `food` que relea ya el volumen y el brillo (`{"request":"system","levels":true}`). Es
/// opcional y de mejor esfuerzo: si `food` no corre o tarda, no pasa nada (y nunca demora más de un
/// instante al comando que cambió el volumen).
fn refresh_levels() {
    nudge_food(r#"{"request":"system","levels":true}"#);
}

/// Le manda un pedido a `food` sin esperar su respuesta más de un instante: para avisarle que algo
/// cambió y que la UI lo vea ya. Si `food` no corre o tarda, no pasa nada.
pub(crate) fn nudge_food(request: &str) {
    use std::io::{BufRead, BufReader};
    use std::os::unix::net::UnixStream;
    use std::time::Duration;

    let runtime =
        std::env::var_os("XDG_RUNTIME_DIR").map(std::path::PathBuf::from).unwrap_or_else(std::env::temp_dir);
    let Ok(mut stream) = UnixStream::connect(runtime.join("foo").join("food.sock")) else { return };
    let limit = Some(Duration::from_millis(300));
    let _ = stream.set_read_timeout(limit);
    let _ = stream.set_write_timeout(limit);
    if writeln!(stream, "{request}").is_ok() {
        let _ = BufReader::new(stream).read_line(&mut String::new());
    }
}

/// Manda un pedido a `food` y devuelve su respuesta.
fn food_request(request: &serde_json::Value) -> Result<serde_json::Value, CliError> {
    use std::io::{BufRead, BufReader};
    use std::os::unix::net::UnixStream;

    let runtime =
        std::env::var_os("XDG_RUNTIME_DIR").map(std::path::PathBuf::from).unwrap_or_else(std::env::temp_dir);
    let path = runtime.join("foo").join("food.sock");
    let mut stream = UnixStream::connect(&path)
        .map_err(|_| CliError::Food(t!("cli-food-not-running", path = path.display().to_string())))?;
    writeln!(stream, "{request}")
        .map_err(|e| CliError::Food(t!("cli-food-unreachable", error = e.to_string())))?;
    let mut line = String::new();
    BufReader::new(stream)
        .read_line(&mut line)
        .map_err(|e| CliError::Food(t!("cli-food-no-reply", error = e.to_string())))?;
    let reply: serde_json::Value = serde_json::from_str(line.trim())
        .map_err(|e| CliError::Food(t!("cli-food-bad-reply", error = e.to_string())))?;
    match reply.get("error").and_then(|e| e.as_str()) {
        Some(message) => Err(CliError::Food(message.to_string())),
        None => Ok(reply),
    }
}

/// Comandos de audio, red y Bluetooth. `None` si `words` no es uno de ellos.
fn system_command(words: &[&str], json: bool) -> Option<Result<(), CliError>> {
    use foo_system::audio::Target;
    use foo_system::{audio, battery, bluetooth, brightness, network, pairing, System};

    let ok = |json: bool| -> Result<(), CliError> {
        if json {
            println!("{}", json!({ "ok": true }));
        }
        Ok(())
    };
    // Después de cambiar el volumen o el brillo se le avisa a `food` (si corre) para que la UI lo vea
    // al instante y no en su próximo ciclo. No es obligatorio: sin `food`, todo sigue igual.
    let done = |json: bool| -> Result<(), CliError> {
        refresh_levels();
        ok(json)
    };
    let percent = |text: &str| -> Result<u32, CliError> {
        text.parse::<u32>()
            .ok()
            .filter(|n| *n <= 150)
            .ok_or_else(|| SystemError::Invalid(t!("cli-volume-invalid", value = text)).into())
    };
    let brightness_percent = |text: &str| -> Result<u32, CliError> {
        text.parse::<u32>()
            .ok()
            .filter(|n| (1..=100).contains(n))
            .ok_or_else(|| SystemError::Invalid(t!("cli-brightness-invalid", value = text)).into())
    };
    let step = |text: Option<&&str>| -> Result<i32, CliError> {
        match text {
            None => Ok(5),
            Some(t) => t
                .parse::<i32>()
                .ok()
                .filter(|n| (1..=100).contains(n))
                .ok_or_else(|| SystemError::Invalid(t!("cli-step-invalid", value = *t)).into()),
        }
    };

    Some(match words {
        ["system"] => print_json(&System::read()),
        ["battery"] => {
            let b = battery::read();
            if json {
                return Some(print_json(&b));
            }
            if !b.available {
                println!("{}", t!("cli-battery-none"));
                return Some(Ok(()));
            }
            let state = match b.state {
                battery::BatteryState::Charging => "charging",
                battery::BatteryState::Discharging => "discharging",
                battery::BatteryState::Full => "full",
                battery::BatteryState::Idle => "idle",
                battery::BatteryState::Unknown => "unknown",
            };
            let percent = b.percent.to_string();
            let line = match b.minutes {
                None => t!("cli-battery-status", percent = percent, state = state),
                Some(m) => {
                    let time = if m >= 60 {
                        let (hours, minutes) = ((m / 60).to_string(), format!("{:02}", m % 60));
                        t!("cli-duration-hours-minutes", hours = hours, minutes = minutes)
                    } else {
                        t!("cli-duration-minutes", minutes = m.to_string())
                    };
                    if b.state == battery::BatteryState::Charging {
                        t!("cli-battery-status-to-full", percent = percent, time = time)
                    } else {
                        t!("cli-battery-status-left", percent = percent, state = state, time = time)
                    }
                }
            };
            println!("{line}");
            Ok(())
        }
        ["battery", ..] => Err(CliError::Usage(t!("cli-battery-usage"))),
        ["volume"] => {
            let a = audio::read();
            if json {
                return Some(print_json(&a));
            }
            if !a.available {
                println!("{}", t!("cli-volume-unavailable"));
            } else {
                let (volume, device) = (a.volume.to_string(), a.device.unwrap_or_default());
                if a.muted {
                    println!("{}", t!("cli-volume-status-muted", volume = volume, device = device));
                } else {
                    println!("{}", t!("cli-volume-status", volume = volume, device = device));
                }
            }
            Ok(())
        }
        ["volume", "set", n] => percent(n).and_then(|n| Ok(audio::set_volume(n)?)).and_then(|_| done(json)),
        ["volume", "up", rest @ ..] if rest.len() <= 1 => {
            step(rest.first()).and_then(|n| Ok(audio::change_volume(n)?)).and_then(|_| done(json))
        }
        ["volume", "down", rest @ ..] if rest.len() <= 1 => {
            step(rest.first()).and_then(|n| Ok(audio::change_volume(-n)?)).and_then(|_| done(json))
        }
        ["volume", "mute"] => audio::set_muted(Some(true)).map_err(Into::into).and_then(|_| done(json)),
        ["volume", "unmute"] => audio::set_muted(Some(false)).map_err(Into::into).and_then(|_| done(json)),
        ["volume", "toggle-mute"] => audio::set_muted(None).map_err(Into::into).and_then(|_| done(json)),
        ["mic"] => {
            let m = audio::read_mic();
            if json {
                return Some(print_json(&m));
            }
            if !m.available {
                println!("{}", t!("cli-mic-unavailable"));
            } else if m.muted {
                println!("{}", t!("cli-mic-status-muted", volume = m.volume.to_string()));
            } else {
                println!("{}", t!("cli-mic-status", volume = m.volume.to_string()));
            }
            Ok(())
        }
        ["mic", "set", n] => {
            percent(n).and_then(|n| Ok(audio::set_volume_of(Target::Mic, n)?)).and_then(|_| done(json))
        }
        ["mic", "up", rest @ ..] if rest.len() <= 1 => step(rest.first())
            .and_then(|n| Ok(audio::change_volume_of(Target::Mic, n)?))
            .and_then(|_| done(json)),
        ["mic", "down", rest @ ..] if rest.len() <= 1 => step(rest.first())
            .and_then(|n| Ok(audio::change_volume_of(Target::Mic, -n)?))
            .and_then(|_| done(json)),
        ["mic", "mute"] => {
            audio::set_muted_of(Target::Mic, Some(true)).map_err(Into::into).and_then(|_| done(json))
        }
        ["mic", "unmute"] => {
            audio::set_muted_of(Target::Mic, Some(false)).map_err(Into::into).and_then(|_| done(json))
        }
        ["mic", "toggle-mute"] => {
            audio::set_muted_of(Target::Mic, None).map_err(Into::into).and_then(|_| done(json))
        }
        ["mic", ..] => Err(CliError::Usage(t!("cli-mic-usage"))),
        ["brightness", "displays"] => {
            use foo_system::ddc;
            let displays = ddc::detect();
            match displays {
                Ok(list) if json => {
                    println!("{}", json!({ "displays": list }));
                    Ok(())
                }
                Ok(list) => {
                    if list.is_empty() {
                        println!("{}", t!("cli-brightness-no-displays"));
                    }
                    for d in list {
                        println!("{}  {:<24} {}%", d.id, d.name, d.percent);
                    }
                    Ok(())
                }
                Err(e) => Err(e.into()),
            }
        }
        ["brightness", rest @ .., "--display", id] if !rest.is_empty() => {
            use foo_system::ddc;
            let id = id.parse::<u32>().map_err(|_| {
                CliError::from(SystemError::Invalid(t!("cli-brightness-display-invalid", value = *id)))
            });
            id.and_then(|id| match rest {
                ["set", n] => brightness_percent(n).and_then(|n| Ok(ddc::set_percent(id, n)?)),
                ["up", more @ ..] if more.len() <= 1 => {
                    step(more.first()).and_then(|n| Ok(ddc::change(id, n)?))
                }
                ["down", more @ ..] if more.len() <= 1 => {
                    step(more.first()).and_then(|n| Ok(ddc::change(id, -n)?))
                }
                _ => Err(CliError::Usage(t!("cli-brightness-display-usage"))),
            })
            .and_then(|_| ok(json))
        }
        ["brightness"] => {
            let b = brightness::read();
            if json {
                return Some(print_json(&b));
            }
            if b.available {
                println!("{}% {}", b.percent, b.device.unwrap_or_default());
            } else {
                println!("{}", t!("cli-brightness-unavailable"));
            }
            Ok(())
        }
        ["brightness", "set", n] => {
            brightness_percent(n).and_then(|n| Ok(brightness::set_percent(n)?)).and_then(|_| done(json))
        }
        ["brightness", "up", rest @ ..] if rest.len() <= 1 => {
            step(rest.first()).and_then(|n| Ok(brightness::change(n)?)).and_then(|_| done(json))
        }
        ["brightness", "down", rest @ ..] if rest.len() <= 1 => {
            step(rest.first()).and_then(|n| Ok(brightness::change(-n)?)).and_then(|_| done(json))
        }
        ["brightness", ..] => Err(CliError::Usage(t!("cli-brightness-usage"))),
        ["volume", ..] => Err(CliError::Usage(t!("cli-volume-usage"))),
        ["network", "wifi", "on"] => network::set_wifi(true).map_err(Into::into).and_then(|_| ok(json)),
        ["network", "wifi", "off"] => network::set_wifi(false).map_err(Into::into).and_then(|_| ok(json)),
        ["network", "wifi", "disconnect"] => {
            network::wifi_disconnect().map_err(Into::into).and_then(|_| ok(json))
        }
        ["network", "wifi", "connect", ssid] | ["network", "wifi", "connect", ssid, "--password-stdin"] => {
            let password = if words.last() == Some(&"--password-stdin") {
                let mut line = String::new();
                if std::io::stdin().read_line(&mut line).is_err() {
                    return Some(Err(SystemError::Invalid(t!("cli-wifi-password-unreadable")).into()));
                }
                Some(line.trim_end_matches(['\n', '\r']).to_string())
            } else {
                None
            };
            network::wifi_connect(ssid, password.as_deref()).map_err(Into::into).and_then(|_| ok(json))
        }
        ["network", "wifi", action @ ("list" | "scan")] => {
            let list = match network::wifi_list(*action == "scan") {
                Ok(list) => list,
                Err(e) => return Some(Err(e.into())),
            };
            if json {
                return Some(print_json(&list));
            }
            for ap in list {
                let security = if ap.security.is_empty() { t!("cli-wifi-open") } else { ap.security };
                let saved = if ap.known { format!(" {}", t!("cli-wifi-saved")) } else { String::new() };
                println!(
                    "{} {:>3}%  {:<10} {}{saved}",
                    if ap.in_use { '*' } else { ' ' },
                    ap.signal,
                    security,
                    ap.ssid
                );
            }
            Ok(())
        }
        ["network", ..] if words.len() > 1 => Err(CliError::Usage(t!("cli-network-usage"))),
        ["network"] => {
            let n = network::read();
            if json {
                return Some(print_json(&n));
            }
            if !n.available {
                println!("{}", t!("cli-network-unavailable"));
            } else {
                match n.active {
                    Some(l) => {
                        let kind = match l.kind {
                            network::LinkKind::Ethernet => "ethernet",
                            network::LinkKind::Wifi => "wifi",
                        };
                        let (name, device, link) = (l.name, l.device, n.connectivity);
                        // Sin formatear: rustfmt partiría el `t!` y el id tiene que quedar en su línea.
                        #[rustfmt::skip]
                        let line = match l.signal.map(|s| s.to_string()) {
                            Some(signal) => t!("cli-network-active-signal", kind = kind, name = name, device = device, connectivity = link, signal = signal),
                            None => t!("cli-network-active", kind = kind, name = name, device = device, connectivity = link),
                        };
                        println!("{line}");
                    }
                    None => println!(
                        "{}",
                        t!("cli-network-disconnected", wifi = if n.wifi_enabled { "on" } else { "off" })
                    ),
                }
            }
            Ok(())
        }
        ["bluetooth", "on"] => bluetooth::set_powered(true).map_err(Into::into).and_then(|_| ok(json)),
        ["bluetooth", "off"] => bluetooth::set_powered(false).map_err(Into::into).and_then(|_| ok(json)),
        ["bluetooth", "scan", rest @ ..] => {
            let seconds = match rest {
                [] => 10,
                ["--seconds", n] => match n.parse::<u64>().ok().filter(|n| (1..=60).contains(n)) {
                    Some(n) => n,
                    None => {
                        return Some(Err(SystemError::Invalid(t!("cli-bluetooth-seconds-invalid")).into()))
                    }
                },
                _ => return Some(Err(CliError::Usage(t!("cli-bluetooth-scan-usage")))),
            };
            let found = match pairing::scan(seconds) {
                Ok(found) => found,
                Err(e) => return Some(Err(e.into())),
            };
            if json {
                return Some(print_json(&found));
            }
            if found.is_empty() {
                println!("{}", t!("cli-bluetooth-scan-none"));
            }
            for d in found {
                let rssi = d.rssi.map(|r| format!("{r} dBm")).unwrap_or_default();
                println!("{:<24} {}  {rssi}", d.name, d.address);
            }
            Ok(())
        }
        ["bluetooth", "pair", target, rest @ ..] => {
            let pin = match rest {
                [] => None,
                ["--pin", pin] => Some(*pin),
                _ => return Some(Err(CliError::Usage(t!("cli-bluetooth-pair-usage")))),
            };
            match pairing::pair(target, pin) {
                Ok(device) if json => print_json(&device),
                Ok(_) => Ok(()),
                Err(e) => Err(e.into()),
            }
        }
        ["bluetooth", "forget", target] => match bluetooth::forget(target) {
            Ok(device) if json => print_json(&device),
            Ok(_) => Ok(()),
            Err(e) => Err(e.into()),
        },
        ["bluetooth", "devices"] => {
            let b = bluetooth::read();
            if json {
                return Some(print_json(&b.paired));
            }
            for d in b.paired {
                let battery = d.battery.map(|p| format!(" {p}%")).unwrap_or_default();
                println!("{} {:<20} {}{battery}", if d.connected { '*' } else { ' ' }, d.name, d.address);
            }
            Ok(())
        }
        ["bluetooth", action @ ("connect" | "disconnect"), target] => {
            let result =
                if *action == "connect" { bluetooth::connect(target) } else { bluetooth::disconnect(target) };
            match result {
                Ok(device) if json => print_json(&device),
                Ok(_) => Ok(()),
                Err(e) => Err(e.into()),
            }
        }
        ["bluetooth", ..] if words.len() > 1 => Err(CliError::Usage(t!("cli-bluetooth-usage"))),
        ["bluetooth"] => {
            let b = bluetooth::read();
            if json {
                return Some(print_json(&b));
            }
            if !b.available {
                println!("{}", t!("cli-bluetooth-unavailable"));
            } else if !b.powered {
                println!("{}", t!("cli-bluetooth-off"));
            } else if b.connected.is_empty() {
                println!("{}", t!("cli-bluetooth-no-devices"));
            } else {
                for d in b.connected {
                    let battery = d.battery.map(|p| format!(" ({p}%)")).unwrap_or_default();
                    println!("{}{battery}", d.name);
                }
            }
            Ok(())
        }
        _ => return None,
    })
}

/// Imprime un árbol JSON como líneas `clave.subclave = valor`.
fn print_flat(prefix: &str, value: &serde_json::Value) {
    match value {
        serde_json::Value::Object(map) => {
            for (key, child) in map {
                let name = if prefix.is_empty() { key.clone() } else { format!("{prefix}.{key}") };
                print_flat(&name, child);
            }
        }
        serde_json::Value::String(text) => println!("{prefix} = {text}"),
        other => println!("{prefix} = {other}"),
    }
}

fn status(c: &dyn Compositor, json: bool) -> Result<(), CliError> {
    let s = c.snapshot()?;
    if json {
        return print_json(&json!({
            "compositor": s.compositor,
            "output": s.focused_output(),
            "workspace": s.focused_workspace(),
            "window": s.focused_window(),
        }));
    }
    // Etiqueta y valor: la etiqueta se alinea acá, en cualquier idioma.
    let row = |label: String, value: String| println!("{label:<11} {value}");
    row(t!("cli-status-compositor"), s.compositor.to_string());
    row(t!("cli-status-output"), s.focused_output().map(|o| o.name.clone()).unwrap_or_else(|| "-".into()));
    let workspace = match s.focused_workspace() {
        Some(w) => {
            let name = w.name.clone().unwrap_or_else(|| w.idx.to_string());
            t!("cli-status-workspace-value", name = name, count = w.windows)
        }
        None => "-".into(),
    };
    row(t!("cli-status-workspace"), workspace);
    let window = match s.focused_window() {
        Some(w) => format!("{} — {}", w.app_id.as_deref().unwrap_or("?"), w.title.as_deref().unwrap_or("")),
        None => "-".into(),
    };
    row(t!("cli-status-window"), window);
    Ok(())
}

/// `*` enfocado, `+` visible en su monitor.
fn mark(focused: bool, active: bool) -> char {
    if focused {
        '*'
    } else if active {
        '+'
    } else {
        ' '
    }
}

/// Las opciones de `foo terminal`: `[--tmux] [-- PROGRAMA [ARGUMENTOS…]]`. `None` si no se entienden.
fn terminal_args(args: &[&str]) -> Option<(bool, Vec<String>)> {
    let (tmux, rest) = match args {
        ["--tmux", rest @ ..] => (true, rest),
        rest => (false, rest),
    };
    match rest {
        [] => Some((tmux, Vec::new())),
        ["--", program @ ..] if !program.is_empty() => {
            Some((tmux, program.iter().map(|s| s.to_string()).collect()))
        }
        _ => None,
    }
}

fn print_json<T: Serialize>(value: &T) -> Result<(), CliError> {
    let text = serde_json::to_string_pretty(value).map_err(Error::from)?;
    println!("{text}");
    Ok(())
}

/// Escribe un evento por línea. Devuelve `false` si stdout se cerró (por ejemplo, `| head`).
fn print_line(event: &Event) -> bool {
    let Ok(line) = serde_json::to_string(event) else { return true };
    let mut out = std::io::stdout().lock();
    writeln!(out, "{line}").and_then(|_| out.flush()).is_ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn terminal_takes_tmux_and_a_program() {
        let program = |v: &[&str]| v.iter().map(|s| s.to_string()).collect::<Vec<_>>();
        assert_eq!(terminal_args(&[]), Some((false, vec![])));
        assert_eq!(terminal_args(&["--tmux"]), Some((true, vec![])));
        assert_eq!(terminal_args(&["--", "claude"]), Some((false, program(&["claude"]))));
        assert_eq!(
            terminal_args(&["--tmux", "--", "opencode", "--continue"]),
            Some((true, program(&["opencode", "--continue"])))
        );
        assert_eq!(terminal_args(&["--"]), None);
        assert_eq!(terminal_args(&["claude"]), None);
        assert_eq!(terminal_args(&["--", "claude", "--tmux"]), Some((false, program(&["claude", "--tmux"]))));
    }

    #[test]
    fn the_help_aligns_the_syntax_and_the_description() {
        foo_i18n::set_language("es");
        let text = help();
        assert!(text
            .starts_with("foo — shell Wayland para Niri y Hyprland\n\nUSO:\n    foo <comando> [--json]\n"));
        assert!(text
            .contains("\n    status                  Compositor, monitor, workspace y ventana enfocados\n"));
        // Una sintaxis larga deja la descripción abajo, en la columna 28, y las líneas que siguen también.
        assert!(text.contains(
            "\n    config set <clave> <valor>\n                            Cambia una clave y guarda el archivo\n"
        ));
        assert!(
            text.contains("thinking, reading, building, running, browsing,\n                            delegating, waiting")
        );
        // Una entrada sin descripción queda sola.
        assert!(text.contains("\n    volume mute|unmute|toggle-mute\n    brightness "));
        assert!(text.contains("\n    mic mute|unmute|toggle-mute\n"));
        assert!(text.contains("\n    keyboard next           Pasa a la distribución del teclado siguiente\n"));
        assert!(text.ends_with(
            "CÓDIGOS DE SALIDA:\n    0 ok · 1 error · 2 uso incorrecto · 3 no hay compositor soportado\n"
        ));
    }

    #[test]
    fn the_help_has_its_english_version() {
        let en = foo_i18n::Localizer::new("en");
        assert_eq!(
            en.format("cli-help-config-set", &[]),
            "config set <key> <value>\nChanges a key and saves the file"
        );
        assert_eq!(en.format("cli-workspaces-windows", &[("count", 1.into())]), "1 window");
    }
}
