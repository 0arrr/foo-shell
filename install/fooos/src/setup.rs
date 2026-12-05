//! `fooos setup`: instala foo en un Arch Linux o CachyOS que ya está instalado.
//!
//! Instala las dependencias con `pacman`, construye el paquete `foo-shell` del árbol de trabajo
//! (`packaging/arch`) con `makepkg` y lo instala (con `--installed`, el paquete ya lo instaló `get.sh`
//! con pacman: ADR 0003), habilita las unidades del usuario y deja la config de niri de foo (ADR 0005,
//! módulo `niri`) con niri, o sin compositor si ya hay una config de niri. La de Hyprland no la toca:
//! al final dice qué agregarle.

use std::collections::BTreeSet;
use std::fmt;
use std::fs;
use std::io::{BufRead, Write};
use std::path::{Path, PathBuf};

use crate::distro::{self, Distro};
use crate::runner::{Cmd, Runner};

/// Lo que se instala además de lo que foo necesita para andar: cada módulo de foo se apaga solo si
/// le falta su herramienta, y esto es lo que hace que ninguno falte (red, audio, Bluetooth,
/// emojis, colores del fondo, videos de fondo y las notificaciones de prueba). Lo que no esté en
/// los repositorios se saltea y se avisa.
pub const RECOMMENDED: [&str; 18] = [
    "networkmanager",
    // `wireplumber` solo no alcanza: sin `pipewire-audio` faltan los plugins de ALSA y Bluetooth, y
    // sin `pipewire-pulse` no responde `pactl` (lo que usa `foo volume`).
    "pipewire-audio",
    "pipewire-pulse",
    "pipewire-alsa",
    "rtkit",
    "wireplumber",
    "bluez",
    "wl-clipboard",
    // El historial del portapapeles (pestaña Portapapeles del launcher, foo-clipboard.service).
    "cliphist",
    "wtype",
    // Cada terminal de Mod+Return abre una sesión de tmux (`foo terminal --tmux`).
    "tmux",
    "noto-fonts-emoji",
    "ttf-roboto",
    // La letra monoespaciada de kitty y de las terminales.
    "ttf-jetbrains-mono",
    "matugen",
    "ffmpeg",
    "qt6-multimedia-ffmpeg",
    "libnotify",
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Compositor {
    Niri,
    Hyprland,
    /// No instalar ninguno (ya tenés uno).
    None,
}

impl Compositor {
    pub fn parse(text: &str) -> Option<Compositor> {
        match text.to_lowercase().as_str() {
            "niri" => Some(Compositor::Niri),
            "hyprland" => Some(Compositor::Hyprland),
            "none" | "ninguno" => Some(Compositor::None),
            _ => None,
        }
    }

    pub fn package(self) -> Option<&'static str> {
        match self {
            Compositor::Niri => Some("niri"),
            Compositor::Hyprland => Some("hyprland"),
            Compositor::None => None,
        }
    }
}

#[derive(Debug, Clone)]
pub struct Options {
    pub compositor: Compositor,
    /// La carpeta con el código de foo (la que tiene `packaging/arch/PKGBUILD`). Sin esto se busca
    /// desde donde se corre.
    pub source: Option<PathBuf>,
    /// `foo-shell` ya está instalado con pacman (lo hace `get.sh`, ADR 0003): no se busca el código ni
    /// se construye nada, y no hace falta `base-devel`.
    pub installed: bool,
    /// Muestra qué haría y no cambia nada.
    pub dry_run: bool,
    /// No pregunta (y le pasa `--noconfirm` a `pacman` y `makepkg`).
    pub yes: bool,
    /// Solo lo que foo necesita y el compositor: sin la lista recomendada.
    pub minimal: bool,
    /// No habilita las unidades de systemd del usuario (`fooos install` lo hace con `--global`, porque
    /// dentro de un `chroot` no hay una sesión del usuario).
    pub skip_units: bool,
    /// Instala `sddm` y activa el tema de inicio de sesión de foo (`foo-sddm enable`, docs/sddm.md). No
    /// cambia qué gestor de inicio de sesión arranca el sistema: eso lo decide la persona.
    pub sddm: bool,
    /// Paquetes elegidos aparte (terminales, navegadores, editores...): se instalan además de lo demás
    /// y, si alguno no está en los repositorios de pacman, se saltea y se avisa.
    pub with: Vec<String>,
}

/// ¿Es un nombre de paquete de pacman razonable? (Minúsculas, números y `@ . _ + -`, sin empezar con `-`:
/// así nunca se lee como una opción de `pacman`.)
pub fn valid_package(name: &str) -> bool {
    let ok = |c: char| c.is_ascii_lowercase() || c.is_ascii_digit() || "@._+-".contains(c);
    !name.is_empty() && name.len() <= 64 && !name.starts_with('-') && name.chars().all(ok)
}

/// El nombre de un paquete del AUR pedido como `aur:nombre` (solo `fooos install` los instala, con `makepkg`).
pub fn aur_name(app: &str) -> Option<&str> {
    app.strip_prefix("aur:").filter(|n| valid_package(n))
}

/// El nombre de un paquete pedido como `any:nombre`: de pacman si está en los repositorios y, si no, del AUR
/// (lo decide `fooos install` en el momento, adentro del sistema nuevo).
pub fn any_name(app: &str) -> Option<&str> {
    app.strip_prefix("any:").filter(|n| valid_package(n))
}

/// El `OWNER/REPO` de una app pedida como `gh:OWNER/REPO`: el tar.gz x86_64 del último release de
/// GitHub, que se extrae en el sistema nuevo (como hacía foo-installer).
pub fn gh_name(app: &str) -> Option<&str> {
    let repo = app.strip_prefix("gh:")?;
    let (owner, name) = repo.split_once('/')?;
    let ok = |s: &str| {
        s.chars().next().is_some_and(|c| c.is_ascii_alphanumeric())
            && s.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.'))
    };
    (ok(owner) && ok(name)).then_some(repo)
}

/// ¿Es una app que `fooos install` sabe instalar? Un paquete de pacman, `aur:nombre`, `any:nombre` o
/// `gh:OWNER/REPO`.
pub fn valid_app(app: &str) -> bool {
    valid_package(app) || aur_name(app).is_some() || any_name(app).is_some() || gh_name(app).is_some()
}

/// El entorno del que depende (para poder probarlo).
#[derive(Debug, Clone)]
pub struct Env {
    pub os_release: PathBuf,
    /// El contenido de `PATH`.
    pub path: String,
    /// El usuario que corre `fooos` (`0` es root).
    pub uid: u32,
    pub cwd: PathBuf,
    /// Carpeta de trabajo (se crea y se borra): acá se construye el paquete.
    pub work: PathBuf,
    /// La casa del usuario (donde está `~/.config/niri`).
    pub home: PathBuf,
    /// Donde el paquete deja sus archivos (`/usr/share/foo`).
    pub share: PathBuf,
    /// La config por defecto de niri (`/usr/share/doc/niri/default-config.kdl`): de ahí sale el
    /// `config.kdl` si la persona no tiene uno.
    pub niri_default_config: PathBuf,
}

#[derive(Debug)]
pub enum Error {
    /// No se puede empezar (distro, root, falta una herramienta, no hay código).
    Refused(String),
    /// Una persona dijo que no.
    Declined,
    /// Un paso falló.
    Failed {
        step: String,
        code: i32,
    },
    Io(String),
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::Refused(msg) | Error::Io(msg) => write!(f, "{msg}"),
            Error::Declined => write!(f, "{}", t!("installer-cancelled")),
            Error::Failed { step, code } => {
                write!(f, "{}", t!("installer-step-failed", step = step.as_str(), code = *code))
            }
        }
    }
}

impl std::error::Error for Error {}

pub(crate) fn io(e: impl fmt::Display) -> Error {
    Error::Io(e.to_string())
}

/// ¿Está `name` en alguna carpeta de `path`?
pub(crate) fn in_path(path: &str, name: &str) -> bool {
    path.split(':').filter(|d| !d.is_empty()).any(|d| Path::new(d).join(name).is_file())
}

/// «no pude correr `cmd`: error», para cuando un programa ni siquiera arranca.
pub(crate) fn cannot_run(cmd: &Cmd, error: &dyn fmt::Display) -> String {
    t!("installer-cannot-run", command = cmd.display(), error = error.to_string())
}

/// La carpeta del código: la pedida o la primera, subiendo desde `cwd`, que tenga el `PKGBUILD`.
pub fn find_source(wanted: Option<&Path>, cwd: &Path) -> Result<PathBuf, Error> {
    let has = |dir: &Path| dir.join("packaging/arch/PKGBUILD").is_file();
    if let Some(dir) = wanted {
        let dir = if dir.is_absolute() { dir.to_path_buf() } else { cwd.join(dir) };
        return if has(&dir) {
            Ok(dir)
        } else {
            Err(Error::Refused(t!("installer-source-not-foo", path = dir.display().to_string())))
        };
    }
    cwd.ancestors()
        .find(|d| has(d))
        .map(Path::to_path_buf)
        .ok_or_else(|| Error::Refused(t!("installer-source-not-found")))
}

/// Los paquetes a instalar, sin repetir y en orden: primero el compositor y después los
/// recomendados. Los que `available` dice que no están en los repositorios van aparte.
pub fn choose_packages(
    opts: &Options,
    mut available: impl FnMut(&str) -> bool,
) -> Result<(Vec<String>, Vec<String>), Error> {
    let mut wanted: Vec<&str> = Vec::new();
    if let Some(compositor) = opts.compositor.package() {
        if !available(compositor) {
            return Err(Error::Refused(t!("installer-package-not-in-repos", package = compositor)));
        }
        wanted.push(compositor);
    }
    if opts.sddm {
        if !available("sddm") {
            return Err(Error::Refused(t!("installer-sddm-not-in-repos")));
        }
        wanted.push("sddm");
    }
    let mut skipped = Vec::new();
    if !opts.minimal {
        for pkg in RECOMMENDED {
            if available(pkg) {
                wanted.push(pkg);
            } else {
                skipped.push(pkg.to_string());
            }
        }
    }
    for pkg in &opts.with {
        if available(pkg) {
            wanted.push(pkg);
        } else {
            skipped.push(pkg.clone());
        }
    }
    let mut seen = BTreeSet::new();
    let installed = wanted.into_iter().filter(|p| seen.insert(*p)).map(String::from).collect();
    Ok((installed, skipped))
}

/// Los pasos, en orden.
#[derive(Debug, Clone)]
enum Step {
    /// `pacman -S --needed`: las herramientas de compilación, el compositor y lo recomendado.
    Packages(Vec<String>),
    /// `makepkg`: construye `foo-shell` con el código de acá.
    Build,
    /// `pacman -U` del paquete que salió.
    InstallBuilt,
    /// `systemctl --user enable`: `food` y `foo-shell` arrancan con la sesión.
    EnableUnits,
    /// `foo-sddm enable`: el tema de foo para SDDM (pide la contraseña con sudo).
    Sddm,
    /// `systemctl enable -f sddm.service`: sin esto SDDM no arranca al reiniciar.
    SddmUnit,
    /// `foo theme export`: los colores del tema para niri (`~/.config/foo/export/niri.kdl`).
    ThemeExport,
    /// La config de niri de foo en `~/.config/niri` ([`crate::niri::apply`]). No es un comando.
    NiriConfig,
}

struct Plan {
    /// El código de foo; `None` con `--installed`.
    source: Option<PathBuf>,
    work: PathBuf,
    home: PathBuf,
    share: PathBuf,
    niri_default_config: PathBuf,
    yes: bool,
    steps: Vec<Step>,
}

impl Plan {
    fn pkgdest(&self) -> PathBuf {
        self.work.join("pkg")
    }

    fn noconfirm(&self) -> Vec<&'static str> {
        if self.yes {
            vec!["--noconfirm"]
        } else {
            Vec::new()
        }
    }

    fn describe(&self, step: &Step) -> (String, String) {
        match step {
            Step::Packages(pkgs) => (t!("installer-setup-step-packages"), self.packages_cmd(pkgs).display()),
            Step::Build => (t!("installer-setup-step-build"), self.build_cmd().display()),
            Step::InstallBuilt => (
                t!("installer-setup-step-install-built"),
                format!(
                    "sudo pacman -U{} {}/foo-shell-*.pkg.tar.*",
                    if self.yes { " --noconfirm" } else { "" },
                    self.pkgdest().display()
                ),
            ),
            Step::EnableUnits => (t!("installer-setup-step-enable-units"), enable_cmd().display()),
            Step::Sddm => (t!("installer-setup-step-sddm"), sddm_cmd().display()),
            Step::SddmUnit => (t!("installer-setup-step-sddm-unit"), sddm_unit_cmd().display()),
            Step::ThemeExport => (t!("installer-setup-step-theme-export"), theme_export_cmd().display()),
            Step::NiriConfig => {
                (t!("installer-setup-step-niri-config"), t!("installer-setup-step-niri-config-detail"))
            }
        }
    }

    /// Lo que instala `pacman -S`: `base-devel` (para `makepkg`) solo si se construye.
    fn packages(&self, pkgs: &[String]) -> Vec<String> {
        let mut all: Vec<String> = Vec::new();
        if self.source.is_some() {
            all.push("base-devel".into());
        }
        all.extend(pkgs.iter().cloned());
        all
    }

    fn packages_cmd(&self, pkgs: &[String]) -> Cmd {
        let mut args: Vec<String> = vec!["pacman".into(), "-S".into(), "--needed".into()];
        args.extend(self.noconfirm().into_iter().map(String::from));
        args.extend(self.packages(pkgs));
        Cmd::new("sudo", &args)
    }

    fn build_cmd(&self) -> Cmd {
        let mut args = vec!["-sf", "--nocheck"];
        args.extend(self.noconfirm());
        let source = self.source.as_deref().unwrap_or(Path::new("."));
        // Se construye afuera del árbol: no deja `src/` ni `pkg/` dentro del repositorio.
        Cmd::new("makepkg", &args)
            .cwd(source.join("packaging/arch"))
            .env("BUILDDIR", self.work.join("build").display().to_string())
            .env("PKGDEST", self.pkgdest().display().to_string())
    }
}

fn enable_cmd() -> Cmd {
    Cmd::new("systemctl", &["--user", "enable", "food.service", "foo-shell.service", "foo-clipboard.service"])
}

fn sddm_unit_cmd() -> Cmd {
    Cmd::new("sudo", &["systemctl", "enable", "-f", "sddm.service"])
}

fn sddm_cmd() -> Cmd {
    Cmd::new("foo-sddm", &["enable"])
}

fn theme_export_cmd() -> Cmd {
    Cmd::new("foo", &["theme", "export"])
}

/// El paquete `foo-shell` que dejó `makepkg` en `dir` (el de versión más alta si hay varios).
/// `makepkg` deja también `foo-shell-debug-…`: el nombre del paquete tiene que seguir con la versión.
fn built_package(dir: &Path) -> Option<PathBuf> {
    let mut found: Vec<PathBuf> = fs::read_dir(dir)
        .ok()?
        .flatten()
        .map(|e| e.path())
        .filter(|p| {
            let name = p.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
            name.strip_prefix("foo-shell-").is_some_and(|rest| rest.starts_with(|c: char| c.is_ascii_digit()))
                && name.contains(".pkg.tar.")
                && !name.ends_with(".sig")
        })
        .collect();
    found.sort();
    found.pop()
}

/// Las respuestas que valen como «sí»: en español y en inglés, sea cual sea el idioma.
const YES: [&str; 5] = ["s", "si", "sí", "y", "yes"]; // i18n: no

pub(crate) fn ask(out: &mut dyn Write, input: &mut dyn BufRead, question: &str) -> Result<bool, Error> {
    write!(out, "{} ", t!("installer-ask-yes-no", question = question)).map_err(io)?;
    out.flush().map_err(io)?;
    let mut line = String::new();
    input.read_line(&mut line).map_err(io)?;
    Ok(YES.contains(&line.trim().to_lowercase().as_str()))
}

/// Instala foo. Escribe lo que hace en `out` y, si hace falta, pregunta por `input`.
pub fn run(
    opts: &Options,
    env: &Env,
    runner: &mut dyn Runner,
    out: &mut dyn Write,
    input: &mut dyn BufRead,
) -> Result<(), Error> {
    // 1. Que se pueda: distro, usuario y herramientas.
    let distro = distro::detect(&env.os_release).map_err(Error::Refused)?;
    if env.uid == 0 {
        return Err(Error::Refused(t!("installer-setup-as-root")));
    }
    for tool in ["pacman", "sudo"] {
        if !in_path(&env.path, tool) {
            return Err(Error::Refused(t!("installer-missing-tool", tool = tool)));
        }
    }
    // Con `--installed` no hace falta el código: el paquete ya está.
    let source = if opts.installed { None } else { Some(find_source(opts.source.as_deref(), &env.cwd)?) };

    // 2. Qué paquetes hay (preguntar es de solo lectura: también en --dry-run).
    let (packages, skipped) = choose_packages(opts, |pkg| {
        runner.output(&Cmd::new("pacman", &["-Si", pkg])).map(|(code, _)| code == 0).unwrap_or(false)
    })?;
    let plan = Plan {
        source,
        work: env.work.clone(),
        home: env.home.clone(),
        share: env.share.clone(),
        niri_default_config: env.niri_default_config.clone(),
        yes: opts.yes,
        steps: {
            let mut steps = vec![Step::Packages(packages.clone())];
            if !opts.installed {
                steps.extend([Step::Build, Step::InstallBuilt]);
            }
            if !opts.skip_units {
                steps.push(Step::EnableUnits);
            }
            // Sin compositor (`none`), solo si ya usás niri: no se crea una config de niri para nadie.
            let niri = match opts.compositor {
                Compositor::Niri => true,
                Compositor::None => env.home.join(".config/niri/config.kdl").is_file(),
                Compositor::Hyprland => false,
            };
            if niri {
                // Primero los colores: la config de niri incluye ese archivo si existe.
                steps.extend([Step::ThemeExport, Step::NiriConfig]);
            }
            if opts.sddm {
                steps.push(Step::Sddm);
                if !opts.skip_units {
                    steps.push(Step::SddmUnit);
                }
            }
            steps
        },
    };

    // 3. Mostrar el plan.
    show(out, &distro, opts, &plan, &packages, &skipped).map_err(io)?;
    if opts.dry_run {
        writeln!(out, "\n{}", t!("installer-dry-run-done")).map_err(io)?;
        return Ok(());
    }
    if !opts.yes && !ask(out, input, &format!("\n{}", t!("installer-setup-confirm")))? {
        return Err(Error::Declined);
    }

    // 4. Hacerlo. La carpeta de trabajo se borra siempre, haya salido bien o no.
    fs::create_dir_all(&plan.work).map_err(io)?;
    let result = execute(&plan, runner, out);
    let _ = fs::remove_dir_all(&plan.work);
    result?;
    finish(out, opts.compositor).map_err(io)
}

fn show(
    out: &mut dyn Write,
    distro: &Distro,
    opts: &Options,
    plan: &Plan,
    packages: &[String],
    skipped: &[String],
) -> std::io::Result<()> {
    writeln!(out, "{}", t!("installer-setup-plan-title", distro = distro.name()))?;
    if let Distro::ArchBased(_) = distro {
        writeln!(out, "  {}", t!("installer-setup-plan-arch-based"))?;
    }
    if let Some(source) = &plan.source {
        writeln!(out, "  {}", t!("installer-setup-plan-source", path = source.display().to_string()))?;
    }
    let compositor = match opts.compositor.package() {
        Some(package) => package.to_string(),
        None => t!("installer-setup-plan-no-compositor"),
    };
    writeln!(out, "  {}", t!("installer-setup-plan-compositor", compositor = compositor))?;
    writeln!(out, "  {}", t!("installer-setup-plan-packages", packages = plan.packages(packages).join(" ")))?;
    if !skipped.is_empty() {
        writeln!(out, "  {}", t!("installer-setup-plan-skipped", packages = skipped.join(" ")))?;
    }
    writeln!(out, "\n{}", t!("installer-plan-steps"))?;
    for (n, step) in plan.steps.iter().enumerate() {
        let (title, command) = plan.describe(step);
        writeln!(out, "  {}. {title}\n       {command}", n + 1)?;
    }
    writeln!(out, "\n{}", t!("installer-setup-plan-untouched"))
}

fn execute(plan: &Plan, runner: &mut dyn Runner, out: &mut dyn Write) -> Result<(), Error> {
    let total = plan.steps.len();
    for (n, step) in plan.steps.iter().enumerate() {
        let (title, _) = plan.describe(step);
        writeln!(out, "\n[{}/{total}] {title}", n + 1).map_err(io)?;
        if matches!(step, Step::NiriConfig) {
            // Nunca frena la instalación: si algo falla es un aviso (y `config.kdl` queda como estaba).
            let result = crate::niri::apply(
                &plan.home.join(".config/niri"),
                &plan.share,
                &plan.niri_default_config,
                &plan.home.join(".config/foo/export/niri.kdl"),
                out,
            );
            if let Err(e) = result {
                writeln!(out, "  {}", t!("installer-niri-config-failed", error = e.to_string()))
                    .map_err(io)?;
            }
            continue;
        }
        let cmd = match step {
            Step::Packages(pkgs) => plan.packages_cmd(pkgs),
            Step::Build => plan.build_cmd(),
            Step::InstallBuilt => {
                let package = built_package(&plan.pkgdest()).ok_or_else(|| {
                    Error::Io(t!("installer-makepkg-no-package", path = plan.pkgdest().display().to_string()))
                })?;
                let mut args = vec!["pacman".to_string(), "-U".into()];
                args.extend(plan.noconfirm().into_iter().map(String::from));
                args.push(package.display().to_string());
                Cmd::new("sudo", &args)
            }
            Step::EnableUnits => enable_cmd(),
            Step::Sddm => sddm_cmd(),
            Step::SddmUnit => sddm_unit_cmd(),
            Step::ThemeExport => theme_export_cmd(),
            Step::NiriConfig => unreachable!("se resuelve arriba"),
        };
        let status = runner.status(&cmd);
        if matches!(step, Step::ThemeExport) {
            // Sin los colores, niri sigue con los suyos: es un aviso.
            let error = match status {
                Ok(0) => None,
                Ok(code) => Some(t!("installer-exit-code", command = cmd.display(), code = code)),
                Err(e) => Some(cannot_run(&cmd, &e)),
            };
            if let Some(error) = error {
                writeln!(out, "  {}", t!("installer-theme-export-failed", error = error)).map_err(io)?;
            }
            continue;
        }
        let code = status.map_err(|e| Error::Io(cannot_run(&cmd, &e)))?;
        if code != 0 {
            // Habilitar las unidades puede fallar sin sesión de systemd del usuario (en una TTY, un
            // contenedor): no invalida lo instalado.
            if matches!(step, Step::Sddm | Step::SddmUnit) {
                writeln!(out, "  {}", t!("installer-sddm-failed", command = cmd.display())).map_err(io)?;
                continue;
            }
            if matches!(step, Step::EnableUnits) {
                writeln!(out, "  {}", t!("installer-units-failed", command = cmd.display())).map_err(io)?;
                continue;
            }
            return Err(Error::Failed { step: title, code });
        }
    }
    Ok(())
}

fn finish(out: &mut dyn Write, compositor: Compositor) -> std::io::Result<()> {
    writeln!(out, "\n{}\n", t!("installer-setup-done"))?;
    // La de niri ya quedó escrita; la de Hyprland (o la de otro compositor) es de la persona.
    if compositor != Compositor::Niri {
        writeln!(out, "{}", t!("installer-setup-compositor-todo"))?;
    }
    let what = match compositor {
        Compositor::Hyprland => t!("installer-setup-hyprland"),
        Compositor::Niri => t!("installer-setup-niri"),
        Compositor::None => t!("installer-setup-no-compositor"),
    };
    // Las líneas que siguen a la primera van con sangría, debajo del texto.
    writeln!(out, "  {}", what.replace('\n', "\n  "))?;
    writeln!(out, "\n{}", t!("installer-setup-relogin"))?;
    writeln!(out, "{}", t!("installer-setup-tray-hint"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Cursor;

    struct Fake {
        calls: Vec<String>,
        /// Programas que fallan (con ese código): por el nombre del programa o de pacman -Si.
        fail: Vec<(String, i32)>,
        /// Paquetes que `pacman -Si` no encuentra.
        missing: Vec<String>,
        /// Si `makepkg` deja el paquete en PKGDEST.
        builds: bool,
    }

    impl Fake {
        fn new() -> Fake {
            Fake { calls: Vec::new(), fail: Vec::new(), missing: Vec::new(), builds: true }
        }
        fn ran(&self, needle: &str) -> bool {
            self.calls.iter().any(|c| c.contains(needle))
        }
        fn at(&self, needle: &str) -> usize {
            self.calls.iter().position(|c| c.contains(needle)).unwrap_or_else(|| panic!("no corrió {needle}"))
        }
    }

    impl Runner for Fake {
        fn status(&mut self, cmd: &Cmd) -> std::io::Result<i32> {
            let shown = cmd.display();
            self.calls.push(shown.clone());
            if cmd.program == "makepkg" && self.builds {
                let dest = cmd.env.iter().find(|(k, _)| k == "PKGDEST").map(|(_, v)| v.clone()).unwrap();
                fs::create_dir_all(&dest).unwrap();
                fs::write(Path::new(&dest).join("foo-shell-0.0.1-1-x86_64.pkg.tar.zst"), b"x").unwrap();
                fs::write(Path::new(&dest).join("foo-shell-0.0.1-1-x86_64.pkg.tar.zst.sig"), b"x").unwrap();
                // `makepkg` deja también el paquete de depuración, que ordena después.
                fs::write(Path::new(&dest).join("foo-shell-debug-0.0.1-1-x86_64.pkg.tar.zst"), b"x").unwrap();
            }
            Ok(self.fail.iter().find(|(p, _)| shown.contains(p.as_str())).map_or(0, |(_, c)| *c))
        }
        fn output(&mut self, cmd: &Cmd) -> std::io::Result<(i32, String)> {
            self.calls.push(cmd.display());
            let missing = cmd.program == "pacman" && self.missing.iter().any(|m| cmd.args.last() == Some(m));
            Ok((i32::from(missing), String::new()))
        }
    }

    /// Un entorno de mentira: un Arch, un usuario común, `pacman` y `sudo` en el PATH y el código
    /// de foo en la carpeta actual.
    fn env(name: &str) -> Env {
        // Las pruebas miran los textos en español (es global al proceso: acá solo se fija `es`).
        foo_i18n::set_language("es");
        let root = std::env::temp_dir().join(format!("fooos-setup-{}-{name}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(root.join("bin")).unwrap();
        fs::create_dir_all(root.join("foo/packaging/arch")).unwrap();
        fs::write(root.join("foo/packaging/arch/PKGBUILD"), "pkgname=foo-shell\n").unwrap();
        for tool in ["pacman", "sudo"] {
            fs::write(root.join("bin").join(tool), "").unwrap();
        }
        fs::write(root.join("os-release"), "ID=arch\n").unwrap();
        // Lo que deja el paquete en /usr/share/foo y la config por defecto de niri.
        let niri = root.join("share/compositors/niri");
        fs::create_dir_all(&niri).unwrap();
        for file in crate::niri::FILES {
            let text = if file == "foo-binds.kdl" { BINDS } else { "// foo\n" };
            fs::write(niri.join(file), text).unwrap();
        }
        fs::write(root.join("niri-default.kdl"), NIRI_DEFAULT).unwrap();
        Env {
            os_release: root.join("os-release"),
            path: root.join("bin").display().to_string(),
            uid: 1000,
            cwd: root.join("foo"),
            work: root.join("work"),
            home: root.join("home"),
            share: root.join("share"),
            niri_default_config: root.join("niri-default.kdl"),
        }
    }

    const BINDS: &str =
        "binds {\n    Mod+Q { close-window; }\n    Mod+Escape { spawn \"foo\" \"power\"; }\n}\n";
    const NIRI_DEFAULT: &str =
        "binds {\n    Mod+Q repeat=false { close-window; }\n    Mod+O { toggle-overview; }\n}\n";

    fn opts() -> Options {
        Options {
            compositor: Compositor::Niri,
            source: None,
            installed: false,
            dry_run: false,
            yes: true,
            minimal: false,
            skip_units: false,
            sddm: false,
            with: Vec::new(),
        }
    }

    fn go(opts: &Options, env: &Env, fake: &mut Fake, stdin: &str) -> (Result<(), Error>, String) {
        let mut out = Vec::new();
        let result = run(opts, env, fake, &mut out, &mut Cursor::new(stdin.to_string()));
        (result, String::from_utf8(out).unwrap())
    }

    #[test]
    fn the_setup_plan_has_the_niri_steps_with_niri_or_with_none_if_niri_is_already_set_up() {
        for (compositor, has_config, expected) in [
            (Compositor::Niri, false, true),
            (Compositor::None, false, false),
            (Compositor::None, true, true),
            (Compositor::Hyprland, true, false),
        ] {
            let env = env("niri-step");
            if has_config {
                fs::create_dir_all(env.home.join(".config/niri")).unwrap();
                fs::write(env.home.join(".config/niri/config.kdl"), "binds {\n}\n").unwrap();
            }
            let mut fake = Fake::new();
            let mut o = opts();
            o.compositor = compositor;
            let (_, out) = go(&o, &env, &mut fake, "");
            let case = format!("{compositor:?} con config.kdl: {has_config}");
            assert_eq!(out.contains("Configurar niri con foo"), expected, "{case}: {out}");
            assert_eq!(fake.ran("foo theme export"), expected, "{case}");
            assert_eq!(env.home.join(".config/niri/foo-binds.kdl").exists(), expected, "{case}");
        }
    }

    #[test]
    fn niri_gets_foo_files_and_its_config_keeps_the_rest_with_a_backup() {
        let env = env("niri-config");
        let niri = env.home.join(".config/niri");
        fs::create_dir_all(&niri).unwrap();
        let original = "// mía\nbinds {\n    Mod+Q { close-window; }\n    Mod+D { spawn \"fuzzel\"; }\n}\n";
        fs::write(niri.join("config.kdl"), original).unwrap();
        // El archivo del tema que deja `foo theme export` (el de mentira no escribe nada).
        let export = env.home.join(".config/foo/export/niri.kdl");
        fs::create_dir_all(export.parent().unwrap()).unwrap();
        fs::write(&export, "layout { }\n").unwrap();
        let mut fake = Fake::new();
        let (result, out) = go(&opts(), &env, &mut fake, "");
        result.unwrap();
        assert!(fake.at("foo theme export") > fake.at("systemctl --user enable"), "{:?}", fake.calls);
        let text = fs::read_to_string(niri.join("config.kdl")).unwrap();
        assert!(
            text.contains("// foo: Mod+Q { close-window; }")
                && text.contains("    Mod+D { spawn \"fuzzel\"; }"),
            "{text}"
        );
        assert!(
            text.ends_with(&format!("include \"foo-binds.kdl\"\ninclude \"{}\"\n", export.display())),
            "{text}"
        );
        assert_eq!(fs::read_to_string(niri.join("config.kdl.foo-backup")).unwrap(), original);
        for file in crate::niri::FILES {
            assert!(niri.join(file).exists(), "{file}");
        }
        assert!(out.contains("Mod+Q") && out.contains("config.kdl.foo-backup"), "{out}");
        // Correrlo de nuevo no cambia nada.
        go(&opts(), &env, &mut Fake::new(), "").0.unwrap();
        assert_eq!(fs::read_to_string(niri.join("config.kdl")).unwrap(), text);
    }

    #[test]
    fn without_a_config_niri_starts_from_its_default_and_failures_are_only_warnings() {
        let env = env("niri-default");
        let mut fake = Fake::new();
        fake.fail = vec![("foo theme export".into(), 3)];
        let (result, out) = go(&opts(), &env, &mut fake, "");
        result.unwrap();
        let text = fs::read_to_string(env.home.join(".config/niri/config.kdl")).unwrap();
        assert!(
            text.contains("// foo: Mod+Q repeat=false") && text.contains("Mod+O { toggle-overview; }"),
            "{text}"
        );
        assert!(!text.contains("export/niri.kdl"), "sin el archivo del tema no se incluye: {text}");
        assert!(out.contains("aviso: no pude generar los colores") && out.contains("código 3"), "{out}");
        // Sin los archivos de foo no se toca config.kdl, y la instalación termina igual.
        let broken = self::env("niri-broken");
        fs::remove_file(broken.share.join("compositors/niri/foo-rules.kdl")).unwrap();
        let (result, out) = go(&opts(), &broken, &mut Fake::new(), "");
        result.unwrap();
        assert!(!broken.home.join(".config/niri/config.kdl").exists());
        assert!(
            out.contains("aviso: no pude configurar niri") && out.contains("foo está instalado"),
            "{out}"
        );
    }

    #[test]
    fn installed_skips_the_source_the_build_and_base_devel() {
        let mut env = env("installed");
        // Sin el código de foo cerca: con --installed no hace falta.
        env.cwd = std::env::temp_dir();
        let mut o = opts();
        o.installed = true;
        o.dry_run = true;
        let (result, out) = go(&o, &env, &mut Fake::new(), "");
        result.unwrap();
        assert!(
            !out.contains("código de foo") && !out.contains("base-devel") && !out.contains("makepkg"),
            "{out}"
        );
        assert!(out.contains("paquetes:      niri networkmanager"), "{out}");
        o.dry_run = false;
        let mut fake = Fake::new();
        go(&o, &env, &mut fake, "").0.unwrap();
        let commands: Vec<&String> = fake.calls.iter().filter(|c| !c.starts_with("pacman -Si")).collect();
        assert!(
            commands[0].starts_with("sudo pacman -S --needed --noconfirm niri networkmanager"),
            "{}",
            commands[0]
        );
        assert!(
            !fake.ran("makepkg") && !fake.ran("pacman -U") && !fake.ran("base-devel"),
            "{:?}",
            fake.calls
        );
        assert_eq!(
            commands[1],
            "systemctl --user enable food.service foo-shell.service foo-clipboard.service"
        );
        // Sin --installed, el plan dice de dónde sale el código y suma base-devel.
        let from_source = self::env("not-installed");
        let mut o = opts();
        o.dry_run = true;
        let (_, out) = go(&o, &from_source, &mut Fake::new(), "");
        assert!(out.contains("código de foo") && out.contains("paquetes:      base-devel niri"), "{out}");
    }

    #[test]
    fn a_normal_run_installs_builds_installs_and_enables_in_order() {
        let env = env("normal");
        let mut fake = Fake::new();
        let (result, out) = go(&opts(), &env, &mut fake, "");
        result.unwrap();
        let commands: Vec<&String> = fake.calls.iter().filter(|c| !c.starts_with("pacman -Si")).collect();
        assert_eq!(commands.len(), 5, "{commands:?}");
        assert!(
            commands[0].starts_with("sudo pacman -S --needed --noconfirm base-devel niri networkmanager"),
            "{}",
            commands[0]
        );
        assert!(
            commands[1].starts_with("BUILDDIR=") && commands[1].contains("makepkg -sf --nocheck --noconfirm")
        );
        assert!(
            commands[2].starts_with("sudo pacman -U --noconfirm ")
                && commands[2].ends_with("foo-shell-0.0.1-1-x86_64.pkg.tar.zst"),
            "{}",
            commands[2]
        );
        assert_eq!(
            commands[3],
            "systemctl --user enable food.service foo-shell.service foo-clipboard.service"
        );
        assert_eq!(commands[4], "foo theme export");
        assert!(
            out.contains("foo está instalado") && out.contains("niri: ~/.config/niri/config.kdl"),
            "{out}"
        );
        assert!(!env.work.exists(), "la carpeta de trabajo se borra");
        // Se construye afuera del árbol de foo.
        assert!(!env.cwd.join("packaging/arch/src").exists() && !env.cwd.join("packaging/arch/pkg").exists());
    }

    #[test]
    fn the_sddm_option_installs_sddm_and_enables_the_theme_last() {
        let env = env("sddm");
        let mut fake = Fake::new();
        let mut o = opts();
        o.sddm = true;
        let (result, _) = go(&o, &env, &mut fake, "");
        result.unwrap();
        let commands: Vec<&String> = fake.calls.iter().filter(|c| !c.starts_with("pacman -Si")).collect();
        assert!(commands[0].contains(" sddm"), "{}", commands[0]);
        assert_eq!(commands[commands.len() - 2].as_str(), "foo-sddm enable");
        assert_eq!(commands.last().unwrap().as_str(), "sudo systemctl enable -f sddm.service");
        // Con --skip-units (lo usa `fooos install`) no se habilita desde acá.
        let mut fake = Fake::new();
        o.skip_units = true;
        go(&o, &env, &mut fake, "").0.unwrap();
        assert!(!fake.ran("systemctl"));
        // Sin la opción no se toca SDDM.
        let mut fake = Fake::new();
        go(&opts(), &env, &mut fake, "").0.unwrap();
        assert!(!fake.ran("foo-sddm") && !fake.ran(" sddm"));
    }

    #[test]
    fn a_dry_run_changes_nothing_and_only_asks_pacman_what_exists() {
        let env = env("dry");
        let mut fake = Fake::new();
        let mut o = opts();
        o.dry_run = true;
        o.yes = false;
        let (result, out) = go(&o, &env, &mut fake, "");
        result.unwrap();
        assert!(fake.calls.iter().all(|c| c.starts_with("pacman -Si ")), "{:?}", fake.calls);
        assert!(
            out.contains("simulación")
                && out.contains("1. Instalar las dependencias")
                && out.contains("4. Habilitar"),
            "{out}"
        );
        assert!(!env.work.exists());
    }

    #[test]
    fn without_yes_it_asks_and_a_no_stops_before_changing_anything() {
        let env = env("ask");
        let mut o = opts();
        o.yes = false;
        for answer in ["n\n", "\n", ""] {
            let mut fake = Fake::new();
            let (result, out) = go(&o, &env, &mut fake, answer);
            assert!(matches!(result, Err(Error::Declined)), "{answer:?}");
            assert!(out.contains("¿Seguimos?"));
            assert!(
                fake.calls.iter().all(|c| c.starts_with("pacman -Si ")),
                "no corrió nada: {:?}",
                fake.calls
            );
        }
        // Un sí, sin --noconfirm: pacman pregunta lo suyo.
        let mut fake = Fake::new();
        let (result, _) = go(&o, &env, &mut fake, "s\n");
        result.unwrap();
        assert!(fake.ran("sudo pacman -S --needed base-devel") && !fake.ran("--noconfirm"));
    }

    #[test]
    fn packages_not_in_the_repositories_are_skipped_but_the_compositor_is_required() {
        let env = env("missing");
        let mut fake = Fake::new();
        fake.missing = vec!["matugen".into(), "wtype".into()];
        let (result, out) = go(&opts(), &env, &mut fake, "");
        result.unwrap();
        assert!(out.contains("no están en los repositorios (se saltean): wtype matugen"), "{out}");
        let install = fake.calls.iter().find(|c| c.starts_with("sudo pacman -S")).unwrap();
        assert!(!install.contains("matugen") && !install.contains("wtype") && install.contains("ffmpeg"));
        // Sin el compositor no se sigue.
        let mut fake = Fake::new();
        fake.missing = vec!["niri".into()];
        let (result, _) = go(&opts(), &env, &mut fake, "");
        assert!(matches!(result, Err(Error::Refused(m)) if m.contains("`niri` no está")));
        assert!(!fake.ran("sudo"));
    }

    #[test]
    fn the_chosen_apps_are_added_and_the_missing_ones_skipped() {
        let mut o = opts();
        o.minimal = true;
        o.compositor = Compositor::None;
        o.with = vec!["kitty".into(), "firefox".into(), "kitty".into(), "no-existe".into()];
        let (pkgs, skipped) = choose_packages(&o, |p| p != "no-existe").unwrap();
        assert_eq!(pkgs, ["kitty", "firefox"], "sin repetir y en orden");
        assert_eq!(skipped, ["no-existe"]);
        assert!(valid_package("qt6-multimedia-ffmpeg") && valid_package("gtk3+x"));
        assert!(!valid_package("") && !valid_package("-S") && !valid_package("a b") && !valid_package("A"));
    }

    #[test]
    fn the_compositor_and_the_minimal_option_decide_the_packages() {
        let all = |_: &str| true;
        let mut o = opts();
        o.compositor = Compositor::Hyprland;
        let (pkgs, skipped) = choose_packages(&o, all).unwrap();
        assert_eq!(pkgs[0], "hyprland");
        assert_eq!(pkgs.len(), 1 + RECOMMENDED.len());
        assert!(skipped.is_empty());
        o.minimal = true;
        assert_eq!(choose_packages(&o, all).unwrap().0, ["hyprland"]);
        o.compositor = Compositor::None;
        assert!(choose_packages(&o, all).unwrap().0.is_empty());
        o.minimal = false;
        assert_eq!(choose_packages(&o, all).unwrap().0.len(), RECOMMENDED.len());
        assert_eq!(Compositor::parse("NIRI"), Some(Compositor::Niri));
        assert_eq!(Compositor::parse("ninguno"), Some(Compositor::None));
        assert_eq!(Compositor::parse("sway"), None);
    }

    #[test]
    fn it_refuses_to_start_on_other_distros_as_root_or_without_tools_or_code() {
        let mut fake = Fake::new();
        // Otra distro.
        let e = env("debian");
        fs::write(&e.os_release, "PRETTY_NAME=\"Debian\"\nID=debian\n").unwrap();
        assert!(matches!(go(&opts(), &e, &mut fake, "").0, Err(Error::Refused(m)) if m.contains("Debian")));
        // Root.
        let mut e = env("root");
        e.uid = 0;
        assert!(
            matches!(go(&opts(), &e, &mut fake, "").0, Err(Error::Refused(m)) if m.contains("como root"))
        );
        // Sin sudo.
        let e = env("nosudo");
        fs::remove_file(Path::new(&e.path).join("sudo")).unwrap();
        assert!(
            matches!(go(&opts(), &e, &mut fake, "").0, Err(Error::Refused(m)) if m.contains("falta `sudo`"))
        );
        // Sin el código de foo.
        let mut e = env("nosource");
        e.cwd = std::env::temp_dir();
        assert!(matches!(go(&opts(), &e, &mut fake, "").0, Err(Error::Refused(m)) if m.contains("--source")));
        assert!(fake.calls.is_empty(), "no corrió nada: {:?}", fake.calls);
    }

    #[test]
    fn the_source_is_found_going_up_or_given_and_must_be_foo() {
        let e = env("source");
        let deep = e.cwd.join("crates/x/src");
        fs::create_dir_all(&deep).unwrap();
        assert_eq!(find_source(None, &deep).unwrap(), e.cwd);
        assert_eq!(find_source(Some(&e.cwd), Path::new("/")).unwrap(), e.cwd);
        assert_eq!(find_source(Some(Path::new("foo")), e.cwd.parent().unwrap()).unwrap(), e.cwd);
        assert!(find_source(Some(Path::new("/tmp")), &deep).is_err());
    }

    #[test]
    fn a_failing_step_stops_the_rest_and_a_missing_package_file_is_an_error() {
        let env = env("fail");
        let mut fake = Fake::new();
        fake.fail = vec![("makepkg".into(), 4)];
        let (result, _) = go(&opts(), &env, &mut fake, "");
        assert!(
            matches!(&result, Err(Error::Failed { step, code: 4 }) if step.contains("Construir")),
            "{result:?}"
        );
        assert!(!fake.ran("pacman -U") && !fake.ran("systemctl"), "no siguió: {:?}", fake.calls);
        assert!(!env.work.exists(), "la carpeta de trabajo se borra aunque falle");
        // makepkg «anduvo» pero no dejó el paquete.
        let mut fake = Fake::new();
        fake.builds = false;
        let (result, _) = go(&opts(), &env, &mut fake, "");
        assert!(matches!(result, Err(Error::Io(m)) if m.contains("no dejó el paquete")));
        // Falla el primer paso.
        let mut fake = Fake::new();
        fake.fail = vec![("--needed".into(), 1)];
        assert!(matches!(go(&opts(), &env, &mut fake, "").0, Err(Error::Failed { .. })));
        assert!(!fake.ran("makepkg"));
    }

    #[test]
    fn skipping_the_units_leaves_out_the_last_step() {
        let env = env("skipunits");
        let mut fake = Fake::new();
        let mut o = opts();
        o.skip_units = true;
        let (result, out) = go(&o, &env, &mut fake, "");
        result.unwrap();
        assert!(!fake.ran("systemctl") && !out.contains("Habilitar"), "{out}");
        assert!(fake.ran("makepkg") && fake.ran("pacman -U"));
    }

    #[test]
    fn failing_to_enable_the_units_is_only_a_warning() {
        let env = env("units");
        let mut fake = Fake::new();
        fake.fail = vec![("systemctl".into(), 1)];
        let (result, out) = go(&opts(), &env, &mut fake, "");
        result.unwrap();
        assert!(
            out.contains("aviso: no pude habilitar las unidades") && out.contains("foo está instalado"),
            "{out}"
        );
    }

    #[test]
    fn the_package_is_the_newest_foo_shell_file_and_never_a_signature() {
        let dir = std::env::temp_dir().join(format!("fooos-built-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        assert_eq!(built_package(&dir), None);
        for f in [
            "foo-shell-0.0.1-1-x86_64.pkg.tar.zst",
            "foo-shell-0.0.2-1-x86_64.pkg.tar.zst",
            "foo-shell-0.0.2-1-x86_64.pkg.tar.zst.sig",
            "otro-1.pkg.tar.zst",
            "foo-shell-debug-1.txt",
            "foo-shell-debug-0.0.9-1-x86_64.pkg.tar.zst",
        ] {
            fs::write(dir.join(f), b"x").unwrap();
        }
        assert_eq!(built_package(&dir).unwrap().file_name().unwrap(), "foo-shell-0.0.2-1-x86_64.pkg.tar.zst");
        assert_eq!(built_package(&dir.join("no-existe")), None);
    }
}
