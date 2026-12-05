//! `fooos`: el instalador de foo. Hace `fooos setup` (instalar foo en un Arch Linux o CachyOS que ya está
//! instalado) y `fooos usb` (bajar la ISO, verificarla y escribirla en un pendrive); la instalación
//! completa en un disco (`fooos install`, desde el live ISO). Decisiones: docs/adr/0037-instalador-fooos.md,
//! docs/adr/0038-fooos-usb.md y docs/adr/0039-fooos-install.md.

/// Lo mismo que `foo_i18n::t!` (con el idioma de todo el programa) y, además, la forma `t!(<id> in loc,
/// nombre = valor)`, con un traductor propio: la usa el asistente, que cambia de idioma sin tocar el del
/// programa (así se prueba sin pisar el español de las demás pruebas). El id va siempre literal, como pide
/// la prueba de `foo-i18n` que busca los ids en el código.
macro_rules! t {
    ($id:literal in $loc:expr) => {
        $loc.format($id, &[])
    };
    ($id:literal in $loc:expr, $($name:ident = $value:expr),+ $(,)?) => {
        $loc.format($id, &[$((stringify!($name), foo_i18n::Arg::from($value))),+])
    };
    ($($rest:tt)*) => {
        foo_i18n::t!($($rest)*)
    };
}

mod catalog;
mod device;
mod distro;
mod install;
mod iso;
mod niri;
mod runner;
mod setup;
mod shells;
mod usb;
mod verify;
mod wizard;

use std::io::{self, BufRead, Read};
use std::os::unix::fs::MetadataExt;
use std::path::PathBuf;
use std::process::ExitCode;

/// `a,b,c` como lista de paquetes de pacman; `None` si alguno no es un nombre razonable.
fn parse_packages(text: &str) -> Option<Vec<String>> {
    let list: Vec<String> = text.split(',').map(|p| p.trim().to_string()).filter(|p| !p.is_empty()).collect();
    (!list.is_empty() && list.iter().all(|p| setup::valid_app(p))).then_some(list)
}

fn usage(message: &str) -> ExitCode {
    eprintln!("{}", t!("installer-usage-error", message = message));
    ExitCode::from(2)
}

/// Saca `--lang <código>` (o `--lang=<código>`) de los argumentos, en cualquier lugar. `Ok(None)`: no
/// se pidió; `Err`: el mensaje de uso incorrecto.
fn take_lang(args: &mut Vec<String>) -> Result<Option<String>, String> {
    let Some(at) = args.iter().position(|a| a == "--lang" || a.starts_with("--lang=")) else {
        return Ok(None);
    };
    let arg = args.remove(at);
    let value = match arg.strip_prefix("--lang=") {
        Some(v) => v.to_string(),
        None if at < args.len() => args.remove(at),
        None => return Err(t!("installer-usage-lang")),
    };
    // Solo los idiomas que trae el binario (el pseudo-idioma de prueba incluido): uno que no existe
    // no cae a `en` en silencio, se avisa.
    let available = foo_i18n::available();
    // `es_AR.UTF-8` o `es-AR` valen como `es` si no hay un catálogo propio para la región.
    let pick = |code: String| -> Option<String> {
        if available.contains(&code) {
            return Some(code);
        }
        let base = code.split('-').next()?.to_string();
        available.contains(&base).then_some(base)
    };
    match foo_i18n::normalize(&value).and_then(pick) {
        Some(code) => Ok(Some(code)),
        None => Err(t!("installer-unknown-language", language = value, available = available.join(", "))),
    }
}

fn main() -> ExitCode {
    let mut args: Vec<String> = std::env::args().skip(1).collect();
    // El idioma: el de `--lang` o el del sistema (`LANGUAGE`, `LC_ALL`, `LC_MESSAGES`, `LANG`).
    foo_i18n::set_language("auto");
    let lang = match take_lang(&mut args) {
        Ok(lang) => lang,
        Err(message) => return usage(&message),
    };
    if let Some(code) = &lang {
        foo_i18n::set_language(code);
    }
    match args.first().map(String::as_str) {
        None | Some("help" | "--help" | "-h") => {
            println!("{}", t!("installer-help"));
            ExitCode::SUCCESS
        }
        Some("version" | "--version") => {
            println!("fooos {}", env!("CARGO_PKG_VERSION"));
            ExitCode::SUCCESS
        }
        Some("setup") => setup(&args[1..]),
        Some("usb") => usb(&args[1..]),
        Some("install") => install(&args[1..], lang),
        Some(other) => usage(&t!("installer-unknown-command", command = other)),
    }
}

fn setup(args: &[String]) -> ExitCode {
    let mut opts = setup::Options {
        compositor: setup::Compositor::Niri,
        source: None,
        installed: false,
        dry_run: false,
        yes: false,
        minimal: false,
        skip_units: false,
        sddm: false,
        with: Vec::new(),
    };
    let mut iter = args.iter();
    while let Some(arg) = iter.next() {
        match arg.as_str() {
            "--compositor" => match iter.next().and_then(|v| setup::Compositor::parse(v)) {
                Some(c) => opts.compositor = c,
                None => return usage(&t!("installer-usage-compositor")),
            },
            "--source" => match iter.next() {
                Some(dir) => opts.source = Some(PathBuf::from(dir)),
                None => return usage(&t!("installer-usage-source")),
            },
            "--installed" => opts.installed = true,
            "--minimal" => opts.minimal = true,
            "--with" => match iter.next().map(|v| parse_packages(v)) {
                Some(Some(list)) if list.iter().any(|p| p.starts_with("aur:") || p.starts_with("any:")) => {
                    return usage(&t!("installer-usage-with-aur"))
                }
                Some(Some(list)) => opts.with.extend(list),
                _ => return usage(&t!("installer-usage-with")),
            },
            "--skip-units" => opts.skip_units = true,
            "--sddm" => opts.sddm = true,
            "--dry-run" => opts.dry_run = true,
            "-y" | "--yes" => opts.yes = true,
            other => return usage(&t!("installer-unknown-option", option = other)),
        }
    }
    let pid = std::process::id();
    let env = setup::Env {
        os_release: PathBuf::from("/etc/os-release"),
        path: std::env::var("PATH").unwrap_or_default(),
        // El dueño de /proc/self es quien corre el proceso.
        uid: std::fs::metadata("/proc/self").map(|m| m.uid()).unwrap_or(0),
        cwd: std::env::current_dir().unwrap_or_default(),
        work: std::env::temp_dir().join(format!("fooos-{pid}")),
        home: std::env::var_os("HOME").map(PathBuf::from).unwrap_or_default(),
        share: PathBuf::from("/usr/share/foo"),
        niri_default_config: PathBuf::from("/usr/share/doc/niri/default-config.kdl"),
    };
    let stdin = io::stdin();
    let mut input: Box<dyn BufRead> = Box::new(stdin.lock());
    match setup::run(&opts, &env, &mut runner::System, &mut io::stdout(), &mut input) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("fooos: {e}");
            ExitCode::from(1)
        }
    }
}

fn usb(args: &[String]) -> ExitCode {
    let mut opts = usb::Options { flavor: None, device: None, dry_run: false, yes: false };
    let mut cache: Option<PathBuf> = None;
    let mut iter = args.iter();
    while let Some(arg) = iter.next() {
        match arg.as_str() {
            "--distro" => match iter.next().and_then(|v| iso::Flavor::parse(v)) {
                Some(f) => opts.flavor = Some(f),
                None => return usage(&t!("installer-usage-distro")),
            },
            "--device" => match iter.next() {
                Some(path) => opts.device = Some(path.clone()),
                None => return usage(&t!("installer-usage-device")),
            },
            "--cache" => match iter.next() {
                Some(dir) => cache = Some(PathBuf::from(dir)),
                None => return usage(&t!("installer-usage-cache")),
            },
            "--dry-run" => opts.dry_run = true,
            "-y" | "--yes" => opts.yes = true,
            other => return usage(&t!("installer-unknown-option", option = other)),
        }
    }
    let cache = cache.unwrap_or_else(|| {
        let base = std::env::var_os("XDG_CACHE_HOME")
            .map(PathBuf::from)
            .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".cache")))
            .unwrap_or_else(std::env::temp_dir);
        base.join("fooos")
    });
    let env = usb::Env {
        path: std::env::var("PATH").unwrap_or_default(),
        uid: std::fs::metadata("/proc/self").map(|m| m.uid()).unwrap_or(0),
        cache,
        work: std::env::temp_dir().join(format!("fooos-usb-{}", std::process::id())),
    };
    let stdin = io::stdin();
    let mut input: Box<dyn BufRead> = Box::new(stdin.lock());
    match usb::run(&opts, &env, &mut runner::System, &mut io::stdout(), &mut input) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("fooos: {e}");
            ExitCode::from(1)
        }
    }
}

/// El asistente de `fooos install`: completa las opciones con lo que se elige y devuelve las contraseñas
/// (como las lee `--password-stdin`). `None`: se canceló.
fn guided(opts: &mut install::Options, env: &install::Env) -> Result<Option<String>, setup::Error> {
    install::preflight(opts, env)?;
    let devs = device::list(&mut runner::System).map_err(setup::Error::Refused)?;
    let disks = device::install_targets(&devs, install::MIN_DISK);
    if disks.is_empty() {
        let size = device::human(install::MIN_DISK);
        return Err(setup::Error::Refused(t!("installer-no-free-disk", size = size)));
    }
    let prefill = wizard::Prefill {
        user: opts.user.clone(),
        hostname: opts.hostname.clone(),
        timezone: opts.timezone.clone(),
        locale: opts.locale.clone(),
        keymap: opts.keymap.clone(),
        terminal: opts.terminal.clone(),
        compositor: Some(opts.compositor),
        no_sudo: opts.no_sudo,
        sddm: opts.sddm,
        shell: opts.shell.clone(),
        prompt: opts.prompt.clone(),
        disk: opts.disk.clone(),
        language: opts.language.clone(),
        hardware: crate::catalog::detect(),
    };
    let wiz = wizard::Wizard::new(
        &prefill,
        env.zoneinfo.clone(),
        std::path::Path::new("/usr/share/i18n/SUPPORTED"),
        disks,
    );
    let answers = wizard::run(wiz, |keymap| {
        let _ = runner::Runner::status(&mut runner::System, &runner::Cmd::new("loadkeys", &[keymap]));
    })
    .map_err(|e| setup::Error::Io(e.to_string()))?;
    // Lo que se pasó con --with se conserva: el asistente suma, no pisa.
    let from_cli = opts.apps.clone();
    Ok(answers.map(|a| {
        // Lo que sigue (el plan, el progreso) sale en el idioma que se eligió en el asistente.
        foo_i18n::set_language(&a.language);
        a.apply(opts);
        for app in from_cli {
            if !opts.apps.contains(&app) {
                opts.apps.push(app);
            }
        }
        a.stdin_text()
    }))
}

fn install(args: &[String], language: Option<String>) -> ExitCode {
    let mut opts = install::Options {
        flavor: None,
        disk: None,
        hostname: None,
        user: None,
        password_stdin: false,
        no_sudo: false,
        shell: None,
        prompt: None,
        agents: Vec::new(),
        terminal: None,
        minimal: false,
        apps: Vec::new(),
        sddm: false,
        timezone: None,
        locale: None,
        keymap: None,
        compositor: setup::Compositor::Niri,
        kernel_params: String::new(),
        source: None,
        dry_run: false,
        yes: false,
        no_live_check: false,
        language,
    };
    let mut no_tui = false;
    let mut iter = args.iter();
    // El valor que sigue a una opción.
    macro_rules! value {
        ($message:expr) => {
            match iter.next() {
                Some(v) => v.clone(),
                None => return usage(&$message),
            }
        };
    }
    while let Some(arg) = iter.next() {
        match arg.as_str() {
            "--distro" => match iter.next().and_then(|v| iso::Flavor::parse(v)) {
                Some(f) => opts.flavor = Some(f),
                None => return usage(&t!("installer-usage-distro")),
            },
            "--compositor" => match iter.next().and_then(|v| setup::Compositor::parse(v)) {
                Some(c) => opts.compositor = c,
                None => return usage(&t!("installer-usage-compositor")),
            },
            "--disk" => opts.disk = Some(value!(t!("installer-usage-disk"))),
            "--user" => opts.user = Some(value!(t!("installer-usage-user"))),
            "--hostname" => opts.hostname = Some(value!(t!("installer-usage-hostname"))),
            "--timezone" => opts.timezone = Some(value!(t!("installer-usage-timezone"))),
            "--locale" => opts.locale = Some(value!(t!("installer-usage-locale"))),
            "--keymap" => opts.keymap = Some(value!(t!("installer-usage-keymap"))),
            "--kernel-params" => opts.kernel_params = value!(t!("installer-usage-kernel-params")),
            "--source" => opts.source = Some(PathBuf::from(value!(t!("installer-usage-source")))),
            "--password-stdin" => opts.password_stdin = true,
            "--no-sudo" => opts.no_sudo = true,
            "--sddm" => opts.sddm = true,
            "--shell" => opts.shell = Some(value!(t!("installer-usage-shell"))),
            "--prompt" => opts.prompt = Some(value!(t!("installer-usage-prompt"))),
            "--agents" => {
                let list = value!(t!("installer-usage-agents"));
                opts.agents.extend(list.split(',').map(|a| a.trim().to_string()).filter(|a| !a.is_empty()));
            }
            "--terminal" => opts.terminal = Some(value!(t!("installer-usage-terminal"))),
            "--minimal" => opts.minimal = true,
            "--with" => match parse_packages(&value!(t!("installer-usage-with"))) {
                Some(list) => opts.apps.extend(list),
                None => return usage(&t!("installer-usage-with")),
            },
            "--dry-run" => opts.dry_run = true,
            "-y" | "--yes" => opts.yes = true,
            "--no-live-check" => opts.no_live_check = true,
            "--no-tui" => no_tui = true,
            other => return usage(&t!("installer-unknown-option", option = other)),
        }
    }
    let stdin = io::stdin();
    let env = install::Env::system();
    let mut input: Box<dyn BufRead> = Box::new(stdin.lock());
    // El asistente: solo con una terminal de verdad, sin --yes (que es para instalar sin preguntar) y
    // sin --no-tui. Antes se comprueba que se pueda instalar acá, para no hacer contestar todo en vano.
    if !opts.yes && !no_tui && wizard::available() {
        match guided(&mut opts, &env) {
            Ok(Some(passwords)) => {
                // Las contraseñas se leen primero; después, lo que se escriba (la ruta del disco) viene de la terminal.
                input = Box::new(io::Cursor::new(passwords).chain(input));
            }
            Ok(None) => {
                eprintln!("fooos: {}", setup::Error::Declined);
                return ExitCode::from(1);
            }
            Err(e) => {
                eprintln!("fooos: {e}");
                return ExitCode::from(1);
            }
        }
    }
    match install::run_install(&opts, &env, &mut runner::System, &mut io::stdout(), &mut input) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("fooos: {e}");
            ExitCode::from(1)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn args(list: &[&str]) -> Vec<String> {
        list.iter().map(|a| a.to_string()).collect()
    }

    #[test]
    fn lang_is_taken_from_anywhere_and_must_be_a_language_foo_has() {
        foo_i18n::set_language("es");
        let mut a = args(&["install", "--lang", "en", "--dry-run"]);
        assert_eq!(take_lang(&mut a), Ok(Some("en".into())));
        assert_eq!(a, args(&["install", "--dry-run"]), "se saca de los argumentos");
        let mut a = args(&["--lang=es_AR.UTF-8", "usb"]);
        assert_eq!(take_lang(&mut a), Ok(Some("es".into())), "un código regional cae a su idioma base");
        let mut a = args(&["setup"]);
        assert_eq!(take_lang(&mut a), Ok(None));
        assert!(take_lang(&mut args(&["setup", "--lang"])).is_err(), "sin valor");
        let unknown = take_lang(&mut args(&["--lang", "fr"])).unwrap_err();
        assert!(unknown.contains("fr") && unknown.contains("es"), "{unknown}");
    }
}
