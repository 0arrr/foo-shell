//! Búsqueda e instalación de paquetes: los repositorios de la distribución (`pacman`, `apt`, `dnf`
//! o `zypper`: ver [`crate::distros`]), el AUR con `yay` o `paru` en Arch, y Flatpak si está
//! instalado. Buscar solo lee. Instalar tiene dos formas: en **segundo plano** (por defecto:
//! la contraseña la pide `pkexec` con el agente de polkit de la sesión, no se pregunta nada más y
//! se avisa con notificaciones) o **en un terminal**, donde se ve todo lo que pasa, incluido el
//! `PKGBUILD` de los paquetes del AUR.

use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::mpsc;
use std::thread;
use std::time::{Duration, Instant};

use foo_i18n::t;
use serde::{Deserialize, Serialize};

use crate::distros::{self, Manager};
use crate::search::{fold, text_score};

const PACMAN_TIMEOUT: Duration = Duration::from_secs(6);
const HELPER_TIMEOUT: Duration = Duration::from_secs(10);

/// De qué tipo de fuente sale un paquete, que decide cómo se instala.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Source {
    /// Un repositorio de la distribución (`core`, `extra`, `updates`, `apt`...).
    #[default]
    Repo,
    /// El AUR de Arch.
    Aur,
    /// Un remoto de Flatpak (`flathub`...).
    Flatpak,
}

/// Un paquete encontrado.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Package {
    /// El nombre con el que se instala. En Flatpak es el identificador de la aplicación
    /// (`org.mozilla.firefox`).
    pub name: String,
    /// De dónde sale: `core`, `extra`, `cachyos`, `aur`, `apt`, `fedora`, `flathub`...
    pub repo: String,
    pub version: String,
    pub description: String,
    pub installed: bool,
    /// El tipo de fuente (`repo`, `aur` o `flatpak`).
    #[serde(default)]
    pub source: Source,
}

impl Package {
    pub fn is_aur(&self) -> bool {
        self.source == Source::Aur
    }

    pub fn is_flatpak(&self) -> bool {
        self.source == Source::Flatpak
    }

    /// El orden entre fuentes a igual puntaje: repositorios, después el AUR, después Flatpak.
    fn source_order(&self) -> u8 {
        match self.source {
            Source::Repo => 0,
            Source::Aur => 1,
            Source::Flatpak => 2,
        }
    }
}

/// Resultado de una búsqueda: los paquetes y avisos para mostrar (el AUR no está disponible...).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Found {
    pub packages: Vec<Package>,
    pub notes: Vec<String>,
}

/// Interpreta la salida de `pacman -Ss` (y la de `yay -Ssa`): una línea `repo/nombre versión
/// [instalado]` seguida de la descripción, con sangría.
pub fn parse_listing(text: &str) -> Vec<Package> {
    let mut out: Vec<Package> = Vec::new();
    for line in text.lines() {
        if line.trim().is_empty() {
            continue;
        }
        if line.starts_with(char::is_whitespace) {
            // Descripción del último paquete.
            if let Some(last) = out.last_mut() {
                if !last.description.is_empty() {
                    last.description.push(' ');
                }
                last.description.push_str(line.trim());
            }
            continue;
        }
        let mut words = line.split_whitespace();
        let (Some(full), Some(version)) = (words.next(), words.next()) else { continue };
        let Some((repo, name)) = full.split_once('/') else { continue };
        let rest = line[line.find(version).map_or(0, |i| i + version.len())..].to_lowercase();
        out.push(Package {
            name: name.to_string(),
            repo: repo.to_string(),
            version: version.to_string(),
            description: String::new(),
            installed: rest.contains("[installed"),
            source: if repo == "aur" { Source::Aur } else { Source::Repo },
        });
    }
    out
}

/// Escapa un término para que `pacman -Ss`, que lo toma como expresión regular, lo busque tal cual
/// (`c++` no es "una c y una o más c").
pub fn regex_escape(term: &str) -> String {
    let mut out = String::with_capacity(term.len());
    for c in term.chars() {
        if !c.is_alphanumeric() && c != '_' && !c.is_whitespace() {
            out.push('\\');
        }
        out.push(c);
    }
    out
}

/// Ordena por qué tan bien coincide con la búsqueda: el nombre pesa mucho más que la descripción
/// y un nombre exacto va primero. A igual puntaje, los de repositorio antes que los del AUR.
pub fn rank(query: &str, packages: Vec<Package>) -> Vec<Package> {
    let tokens: Vec<String> = fold(query).split_whitespace().map(str::to_string).collect();
    let mut scored: Vec<(f64, Package)> = packages
        .into_iter()
        .filter_map(|p| {
            let (name, description) = (fold(&p.name), fold(&p.description));
            let mut total = 0.0;
            for token in &tokens {
                let by_name = text_score(token, &name, false);
                let by_description = 0.25 * text_score(token, &description, false);
                let best = by_name.max(by_description);
                if best <= 0.0 {
                    return None;
                }
                total += best;
            }
            Some((total, p))
        })
        .collect();
    scored.sort_by(|a, b| {
        b.0.partial_cmp(&a.0)
            .unwrap_or(std::cmp::Ordering::Equal)
            .then(a.1.source_order().cmp(&b.1.source_order()))
            .then_with(|| a.1.name.cmp(&b.1.name))
    });
    scored.into_iter().map(|(_, p)| p).collect()
}

/// Busca `query` en los repositorios de la distribución y, según lo que haya instalado, en el AUR
/// (`yay` o `paru`, en Arch) y en Flatpak, todo a la vez. Con menos de dos letras no se busca
/// (devolvería miles de paquetes).
pub fn search(query: &str, limit: usize, path: &[PathBuf]) -> Found {
    let tokens: Vec<&str> = query.split_whitespace().collect();
    if query.chars().filter(|c| !c.is_whitespace()).count() < 2 {
        return Found { packages: vec![], notes: vec![t!("apps-packages-query-too-short")] };
    }
    let manager = Manager::detect(path);
    let flatpak = in_path("flatpak", path);
    if manager.is_none() && !flatpak {
        return Found { packages: vec![], notes: vec![t!("apps-packages-no-manager-or-flatpak")] };
    }
    let helper = if manager == Some(Manager::Pacman) {
        ["yay", "paru"].into_iter().find(|h| in_path(h, path))
    } else {
        None
    };

    // Todas las consultas corren en paralelo: el AUR y Flatpak dependen de la red y tardan más.
    let (tx, rx) = mpsc::channel::<(&str, Option<Vec<Package>>)>();
    let owned: Vec<String> = tokens.iter().map(|t| t.to_string()).collect();
    if let Some(manager) = manager {
        let (tx, owned, path) = (tx.clone(), owned.clone(), path.to_vec());
        thread::spawn(move || {
            let found = if manager == Manager::Pacman {
                let mut argv = vec!["-Ss".to_string()];
                argv.extend(owned.iter().map(|t| regex_escape(t)));
                capture(&path, "pacman", &argv, PACMAN_TIMEOUT).map(|text| parse_listing(&text))
            } else {
                let tokens: Vec<&str> = owned.iter().map(String::as_str).collect();
                manager.search(&tokens, &path)
            };
            let _ = tx.send(("repos", found));
        });
    }
    if let Some(helper) = helper {
        let (tx, owned, path) = (tx.clone(), owned.clone(), path.to_vec());
        thread::spawn(move || {
            let mut argv = vec!["-Ssa".to_string()];
            argv.extend(owned.iter().map(|t| regex_escape(t)));
            // `yay -Ssa` también puede listar otros repositorios: acá solo importa el AUR.
            let found = capture(&path, helper, &argv, HELPER_TIMEOUT)
                .map(|text| parse_listing(&text).into_iter().filter(|p| p.is_aur()).collect());
            let _ = tx.send(("aur", found));
        });
    }
    if flatpak {
        let (tx, owned, path) = (tx.clone(), owned.clone(), path.to_vec());
        thread::spawn(move || {
            let tokens: Vec<&str> = owned.iter().map(String::as_str).collect();
            let _ = tx.send(("flatpak", distros::search_flatpak(&tokens, &path)));
        });
    }
    drop(tx);

    let mut all = Vec::new();
    let mut notes = Vec::new();
    for (source, found) in rx {
        match (source, found) {
            (_, Some(packages)) => all.extend(packages),
            ("repos", None) => notes.push(match manager {
                Some(manager) => t!("apps-packages-query-failed", manager = manager.label()),
                None => t!("apps-packages-query-manager-failed"),
            }),
            ("aur", None) => notes.push(t!("apps-packages-query-aur-failed")),
            (_, None) => notes.push(t!("apps-packages-query-flatpak-failed")),
        }
    }
    if manager == Some(Manager::Pacman) && helper.is_none() {
        notes.push(t!("apps-packages-aur-unavailable"));
    }

    let mut packages = rank(query, all);
    packages.truncate(limit);
    // La versión, el repositorio y si está instalado se piden solo de lo que se va a mostrar.
    if let Some(manager) = manager {
        manager.enrich(&mut packages, path);
    }
    Found { packages, notes }
}

/// Un nombre de paquete válido: letras, números y `@ . _ + -`, sin empezar con guion. Es lo que
/// permiten los gestores, y evita que un nombre armado a mano se interprete como otra cosa.
pub fn valid_name(name: &str) -> bool {
    !name.is_empty()
        && !name.starts_with('-')
        && name.len() <= 255
        && name.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, '@' | '.' | '_' | '+' | '-'))
}

/// El ayudante privilegiado con el que se instala un paquete del AUR pidiendo menos contraseñas
/// (ver [`crate::broker`]): el `foo` que `pkexec` corre como root y el socket donde escucha.
pub struct Broker {
    /// El `foo` que se pasa a `pkexec` (tiene que ser de fiar: [`crate::broker::trusted_binary`]).
    pub foo: PathBuf,
    /// El socket donde escucha el ayudante.
    pub socket: PathBuf,
}

/// Dónde escucha el ayudante de esta instalación: `$XDG_RUNTIME_DIR/foo/broker-<pid>.sock`.
pub fn broker_socket_path() -> PathBuf {
    let runtime = std::env::var_os("XDG_RUNTIME_DIR").map(PathBuf::from).unwrap_or_else(std::env::temp_dir);
    runtime.join("foo").join(format!("broker-{}.sock", std::process::id()))
}

/// De dónde viene un paquete, que decide cómo se instala y cómo se ve su información.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Origin {
    /// Un repositorio de la distribución, con su gestor.
    Native(Manager),
    /// El AUR de Arch (`yay` o `paru`).
    Aur,
    /// Un remoto de Flatpak.
    Flatpak,
}

/// El origen de un paquete según las banderas de `foo package install|info` (`--aur`, `--flatpak`; sin
/// ninguna es del gestor de la distribución, que se detecta en `path`).
pub fn resolve_origin(aur: bool, flatpak: bool, path: &[PathBuf]) -> crate::Result<Origin> {
    let invalid = |m: String| Err(crate::Error::Invalid(m));
    match (aur, flatpak) {
        (true, true) => invalid(t!("apps-packages-aur-and-flatpak", aur = "--aur", flatpak = "--flatpak")),
        (true, false) if Manager::detect(path) == Some(Manager::Pacman) => Ok(Origin::Aur),
        (true, false) => invalid(t!("apps-packages-aur-only-arch")),
        (false, true) if in_path("flatpak", path) => Ok(Origin::Flatpak),
        (false, true) => invalid(t!("apps-packages-no-flatpak")),
        (false, false) => Manager::detect(path)
            .map(Origin::Native)
            .ok_or_else(|| crate::Error::Invalid(t!("apps-packages-no-manager"))),
    }
}

/// El comando del gestor `manager` que instala `name` (ya entre comillas), sin `sudo` ni `pkexec`.
/// `interactive` es para correrlo en un terminal, donde se puede responder; si no, no pregunta nada.
fn native_install(manager: Manager, name: &str, interactive: bool) -> String {
    match (manager, interactive) {
        (Manager::Pacman, false) => format!("pacman -S --needed --noconfirm -- {name}"),
        (Manager::Pacman, true) => format!("pacman -S --needed -- {name}"),
        // `pkexec` limpia el entorno, así que el modo no interactivo de apt se pide con `env`.
        (Manager::Apt, false) => format!("env DEBIAN_FRONTEND=noninteractive apt-get install -y -- {name}"),
        (Manager::Apt, true) => format!("apt install -- {name}"),
        (Manager::Dnf, false) => format!("dnf install -y -- {name}"),
        (Manager::Dnf, true) => format!("dnf install -- {name}"),
        (Manager::Zypper, false) => format!("zypper --non-interactive install -- {name}"),
        (Manager::Zypper, true) => format!("zypper install -- {name}"),
    }
}

/// El comando de `sh` que instala `name` **en segundo plano**, sin terminal.
///
/// - Los del gestor de la distribución van con `pkexec`: `pkexec pacman -S --needed --noconfirm`,
///   `pkexec apt-get install -y`, `pkexec dnf install -y`... La contraseña la pide `pkexec` con el
///   agente de polkit de la sesión.
/// - Los de Flatpak van con `flatpak install -y`, sin `pkexec`: si la instalación es del sistema,
///   Flatpak pide la autorización a polkit por su cuenta (y el agente de foo la atiende). **No** se
///   le pasa `--noninteractive`: con ese flag Flatpak no deja que polkit pregunte y la instalación
///   de sistema se rechaza sin mostrar ningún diálogo.
/// - Los del AUR, con `yay` o `paru` y `--noconfirm`: el paquete se compila como el usuario y
///   solo los pasos de pacman piden privilegios. **Con `--noconfirm` no se muestra el
///   `PKGBUILD`**: un paquete del AUR es código que escribió cualquiera y se ejecuta al compilarlo.
///   Quien quiera revisarlo usa la forma con terminal ([`install_script`]).
///   - Con `broker`, `yay` corre con `--sudo foo` y un **único** `pkexec` abre el ayudante, que
///     hace los pasos livianos (`-S` de repositorio y `-D`); el `-U` va con su propio `pkexec`.
///     Son 2 contraseñas en vez de 5. Ver [`crate::broker`].
///   - Sin `broker`, `--sudo pkexec`: una contraseña por cada paso de pacman.
///
/// Como no hay terminal, avisa con una notificación al empezar y otra al terminar (con
/// `notify-send` si existe y, si no, por D-Bus con `busctl`), y deja la salida en `log`.
pub fn install_background_script(name: &str, origin: Origin, log: &Path, broker: Option<&Broker>) -> String {
    let log_path = log.display().to_string();
    let log = shell_quote(&log_path);
    let name_q = shell_quote(name);
    // Los textos de las notificaciones ya traducidos y entre comillas para `sh`.
    let installing = shell_quote(&t!("apps-install-installing-title", name = name));
    let may_ask_password = shell_quote(&t!("apps-install-may-ask-password"));
    let installed = shell_quote(&t!("apps-install-installed-title", name = name));
    let done = shell_quote(&if origin == Origin::Aur {
        t!("apps-install-done-aur")
    } else {
        t!("apps-install-done")
    });
    let failed = shell_quote(&t!("apps-install-failed-title", name = name));
    let see_log = shell_quote(&t!("apps-install-see-log", path = log_path.as_str()));
    let not_authorized = shell_quote(&t!("apps-install-not-authorized"));
    let authorization_timeout = shell_quote(&t!("apps-install-authorization-timeout"));
    let needs_helper = shell_quote(&t!("apps-install-aur-needs-helper"));

    // La función `install` hace la instalación; `setup` y `teardown` rodean al ayudante, si hay.
    let (setup, install, teardown) = match (origin, broker) {
        (Origin::Native(manager), _) => {
            (String::new(), format!("pkexec {}", native_install(manager, "\"$name\"", false)), String::new())
        }
        (Origin::Flatpak, _) => {
            (String::new(), "flatpak install -y -- \"$name\"".to_string(), String::new())
        }
        (Origin::Aur, None) => (
            String::new(),
            format!(
                "if command -v yay >/dev/null 2>&1; then yay -S --needed --noconfirm --sudo pkexec -- \"$name\"; \
                 elif command -v paru >/dev/null 2>&1; then paru -S --needed --noconfirm --sudo pkexec -- \"$name\"; \
                 else echo {needs_helper}; false; fi"
            ),
            String::new(),
        ),
        (Origin::Aur, Some(broker)) => (
            format!(
                "foo={foo}; sock={sock}; helper=''\n\
                 if command -v yay >/dev/null 2>&1 || command -v paru >/dev/null 2>&1; then\n\
                   pkexec \"$foo\" package broker \"$sock\" \"$name\" >>\"$log\" 2>&1 &\n\
                   helper=$!\n\
                   tries=0\n\
                   until [ -S \"$sock\" ]; do\n\
                     if ! kill -0 \"$helper\" 2>/dev/null; then\n\
                       notify {failed} {not_authorized}; exit 1; fi\n\
                     tries=$((tries + 1))\n\
                     if [ \"$tries\" -gt 600 ]; then kill \"$helper\" 2>/dev/null\n\
                       notify {failed} {authorization_timeout}; exit 1; fi\n\
                     sleep 0.5\n\
                   done\n\
                   export FOO_BROKER_SOCKET=\"$sock\"\n\
                 fi\n",
                foo = shell_quote(&broker.foo.display().to_string()),
                sock = shell_quote(&broker.socket.display().to_string()),
            ),
            format!(
                "if command -v yay >/dev/null 2>&1; then yay -S --needed --noconfirm --sudo \"$foo\" -- \"$name\"; \
                 elif command -v paru >/dev/null 2>&1; then paru -S --needed --noconfirm --sudo \"$foo\" -- \"$name\"; \
                 else echo {needs_helper}; false; fi"
            ),
            // Se apaga el ayudante pase lo que pase (y si no, se apaga solo a los 30 minutos).
            "if [ -n \"$helper\" ]; then \"$foo\" package broker-done \"$sock\" >/dev/null 2>&1; \
             wait \"$helper\" 2>/dev/null; fi\n"
                .to_string(),
        ),
    };
    format!(
        "name={name_q}; log={log}; mkdir -p \"$(dirname \"$log\")\"; : >\"$log\"\n\
         notify() {{\n\
           if command -v notify-send >/dev/null 2>&1; then notify-send -a foo -i package-x-generic \"$1\" \"$2\"\n\
           else busctl --user call org.freedesktop.Notifications /org/freedesktop/Notifications \
             org.freedesktop.Notifications Notify susssasa{{sv}}i foo 0 package-x-generic \"$1\" \"$2\" 0 0 6000 \
             >/dev/null 2>&1; fi\n\
         }}\n\
         install() {{ {install}; }}\n\
         notify {installing} {may_ask_password}\n\
         {setup}\
         install >>\"$log\" 2>&1; rc=$?\n\
         {teardown}\
         if [ \"$rc\" -eq 0 ]; then notify {installed} {done}\n\
         else notify {failed} {see_log}; exit 1; fi",
    )
}

/// Entre comillas simples, para pasarlo seguro a `sh` (las comillas simples de adentro se escapan).
fn shell_quote(text: &str) -> String {
    format!("'{}'", text.replace('\'', "'\\''"))
}

/// Dónde deja `foo package install` la salida de la instalación de `name`: en la carpeta de estado
/// de foo (la del historial del lanzador), como `install-<nombre>.log`.
pub fn install_log_path(name: &str) -> PathBuf {
    let state = crate::history::path();
    state.parent().unwrap_or(Path::new(".")).join(format!("install-{name}.log"))
}

/// El comando de `sh` que instala `name`, para correr dentro de un terminal. Los del gestor de la
/// distribución van con `sudo` (o `pkexec` si no hay `sudo`); los del AUR, con `yay` o `paru`, que
/// muestran el `PKGBUILD` para revisarlo; los de Flatpak, con `flatpak install`. Al terminar espera
/// una tecla, para que se pueda leer el resultado.
pub fn install_script(name: &str, origin: Origin) -> String {
    let needs_helper = shell_quote(&t!("apps-install-aur-needs-helper"));
    let install = match origin {
        Origin::Aur => format!(
            "if command -v yay >/dev/null 2>&1; then yay -S --needed -- '{name}'; \
             elif command -v paru >/dev/null 2>&1; then paru -S --needed -- '{name}'; \
             else echo {needs_helper}; fi"
        ),
        Origin::Flatpak => format!("flatpak install -- '{name}'"),
        Origin::Native(manager) => {
            let command = native_install(manager, &format!("'{name}'"), true);
            format!("if command -v sudo >/dev/null 2>&1; then sudo {command}; else pkexec {command}; fi")
        }
    };
    let close = shell_quote(&format!("{} ", t!("apps-install-done-press-enter")));
    format!("{install}; echo; printf '%s' {close}; read _")
}

/// El comando de `sh` que muestra la información de un paquete ya instalado: con el paginador
/// (`$PAGER` o `less`) si existe y, si no, la imprime y espera una tecla para que dé tiempo a leerla
/// (sin paginador el terminal se cerraría de golpe).
pub fn info_script(name: &str, origin: Origin) -> String {
    let show = match origin {
        // Un paquete del AUR instalado es un paquete más para pacman.
        Origin::Native(Manager::Pacman) | Origin::Aur => format!("pacman -Qi -- '{name}'"),
        Origin::Native(Manager::Apt) => format!("apt show -- '{name}' 2>/dev/null"),
        Origin::Native(Manager::Dnf) => format!("dnf info -- '{name}'"),
        Origin::Native(Manager::Zypper) => format!("zypper info -- '{name}'"),
        Origin::Flatpak => format!("flatpak info -- '{name}'"),
    };
    let close = shell_quote(&format!("{} ", t!("apps-install-press-enter")));
    format!(
        "out=$({show}); p=\"${{PAGER:-less}}\"; \
         if command -v \"$p\" >/dev/null 2>&1; then printf '%s\\n' \"$out\" | \"$p\"; \
         else printf '%s\\n\\n' \"$out\"; printf '%s' {close}; read _; fi"
    )
}

fn is_executable(path: &Path) -> bool {
    use std::os::unix::fs::PermissionsExt;
    std::fs::metadata(path).is_ok_and(|m| m.is_file() && m.permissions().mode() & 0o111 != 0)
}

pub(crate) fn in_path(program: &str, path: &[PathBuf]) -> bool {
    path.iter().any(|dir| is_executable(&dir.join(program)))
}

/// Corre un programa (buscado en `path`) y devuelve su salida si terminó bien dentro del límite de
/// tiempo. (Parecida a la de `foo-system`; no se comparte para que este crate no dependa de aquel.)
pub(crate) fn capture(path: &[PathBuf], program: &str, args: &[String], timeout: Duration) -> Option<String> {
    // `pacman -Ss` sale con 1 cuando no encuentra nada y `zypper search` con 104: no son fallos.
    run(path, program, args, timeout)
        .filter(|(status, _)| status.success() || matches!(status.code(), Some(1 | 104)))
        .map(|(_, text)| text)
}

/// Como [`capture`], pero **sin mirar el código de salida**: para programas cuyo código no dice si
/// anduvieron sino otra cosa. `rpm -q a b c` sale con la cantidad de paquetes que no están
/// instalados, y esa cantidad no es un error.
pub(crate) fn capture_any_status(
    path: &[PathBuf],
    program: &str,
    args: &[String],
    timeout: Duration,
) -> Option<String> {
    run(path, program, args, timeout).map(|(_, text)| text)
}

fn run(
    path: &[PathBuf],
    program: &str,
    args: &[String],
    timeout: Duration,
) -> Option<(std::process::ExitStatus, String)> {
    let exe = path.iter().map(|dir| dir.join(program)).find(|p| is_executable(p));
    let mut child = crate::spawn(
        Command::new(exe.as_deref().unwrap_or(Path::new(program)))
            .args(args)
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::null()),
    )
    .ok()?;
    let mut stdout = child.stdout.take()?;
    let reader = thread::spawn(move || {
        let mut text = String::new();
        let _ = stdout.read_to_string(&mut text);
        text
    });
    let deadline = Instant::now() + timeout;
    let status = loop {
        match child.try_wait() {
            Ok(Some(status)) => break Some(status),
            Ok(None) if Instant::now() < deadline => thread::sleep(Duration::from_millis(10)),
            _ => {
                let _ = child.kill();
                let _ = child.wait();
                break None;
            }
        }
    };
    let text = reader.join().ok()?;
    status.map(|status| (status, text))
}

#[cfg(test)]
mod tests {
    use super::*;

    // Salida real de `pacman -Ss kitty` (recortada).
    const PACMAN: &str = "extra/hyperkitty 1.3.12-7\n\
        \x20   A web interface to access GNU Mailman v3 archives\n\
        extra/kitty 0.51.1-1 [installed]\n\
        \x20   A modern, hackable, featureful, OpenGL-based terminal emulator\n\
        cachyos/kitty-shell-integration 0.51.1-1 [installed: 0.50.0-1]\n\
        \x20   Shell integration scripts for kitty,\n\
        \x20   an OpenGL-based terminal emulator\n\
        extra/gnome-extra 1-1 (gnome) [installed]\n\
        \x20   Grupo de ejemplo\n";

    // Salida real de `yay -Ssa kitty` (recortada).
    const YAY: &str = "aur/wq 0.1.0-1 (+0 0.00) [2d5h] \n\
        \x20   Pure TUI plain-text editor built for Ghostty & Kitty protocols on Linux\n\
        aur/paw 1.28.0-1 (+3 0.10) [46d11h] [Installed]\n\
        \x20   Wayland terminal emulator, a fork of foot, with the kitty graphics protocol\n";

    fn names(packages: &[Package]) -> Vec<&str> {
        packages.iter().map(|p| p.name.as_str()).collect()
    }

    #[test]
    fn parses_pacman_output() {
        let found = parse_listing(PACMAN);
        assert_eq!(names(&found), ["hyperkitty", "kitty", "kitty-shell-integration", "gnome-extra"]);
        assert_eq!(
            (found[0].repo.as_str(), found[0].version.as_str(), found[0].installed),
            ("extra", "1.3.12-7", false)
        );
        assert!(found[1].installed);
        assert_eq!(found[1].description, "A modern, hackable, featureful, OpenGL-based terminal emulator");
        // `[installed: versión]` también cuenta, y una descripción en varias líneas se une.
        assert!(found[2].installed);
        assert_eq!(found[2].repo, "cachyos");
        assert_eq!(
            found[2].description,
            "Shell integration scripts for kitty, an OpenGL-based terminal emulator"
        );
        // Un grupo entre paréntesis no estorba.
        assert!(found[3].installed);
    }

    #[test]
    fn parses_yay_output() {
        let found = parse_listing(YAY);
        assert_eq!(names(&found), ["wq", "paw"]);
        assert!(found.iter().all(Package::is_aur));
        // `(+votos popularidad)` y la edad no son la versión ni confunden el estado.
        assert_eq!(found[0].version, "0.1.0-1");
        assert!(!found[0].installed);
        assert!(found[1].installed);
    }

    #[test]
    fn ignores_garbage_lines() {
        assert!(parse_listing("").is_empty());
        assert!(parse_listing("\n   sangría sin paquete\nsin-barra 1.0\n").is_empty());
    }

    #[test]
    fn escapes_regex_characters() {
        assert_eq!(regex_escape("kitty"), "kitty");
        assert_eq!(regex_escape("c++"), r"c\+\+");
        assert_eq!(regex_escape("lib32-gcc.so"), r"lib32\-gcc\.so");
        assert_eq!(regex_escape("a(b)[c]*"), r"a\(b\)\[c\]\*");
        // Nunca queda un guion al principio que parezca una opción.
        assert!(!regex_escape("-rf").starts_with('-'));
    }

    #[test]
    fn ranks_by_name_before_description_and_repos_before_aur() {
        let packages = vec![
            Package {
                name: "kitty-extras".into(),
                repo: "aur".into(),
                version: "1".into(),
                description: "x".into(),
                installed: false,
                source: Source::Aur,
            },
            Package {
                name: "terminal-foo".into(),
                repo: "extra".into(),
                version: "1".into(),
                description: "usa kitty por dentro".into(),
                installed: false,
                source: Source::Repo,
            },
            Package {
                name: "kitty".into(),
                repo: "extra".into(),
                version: "1".into(),
                description: "terminal".into(),
                installed: true,
                source: Source::Repo,
            },
            Package {
                name: "kitty".into(),
                repo: "aur".into(),
                version: "1".into(),
                description: "terminal".into(),
                installed: false,
                source: Source::Aur,
            },
            Package {
                name: "sin-relacion".into(),
                repo: "extra".into(),
                version: "1".into(),
                description: "otra cosa".into(),
                installed: false,
                source: Source::Repo,
            },
        ];
        let ranked = rank("kitty", packages);
        let order: Vec<_> = ranked.iter().map(|p| format!("{}@{}", p.name, p.repo)).collect();
        // Nombre exacto primero (repo antes que AUR), después los que empiezan con la palabra, y por
        // último el que solo la menciona en la descripción. El que no tiene nada que ver, afuera.
        assert_eq!(order, ["kitty@extra", "kitty@aur", "kitty-extras@aur", "terminal-foo@extra"]);
    }

    #[test]
    fn validates_package_names() {
        for good in ["kitty", "lib32-gcc-libs", "python-pip", "g++", "gtk4.0", "foo@bar", "a_b"] {
            assert!(valid_name(good), "{good}");
        }
        for bad in ["", "-rf", "a b", "a;b", "a'b", "$(x)", "a/b", "a`b`", "ñandú"] {
            assert!(!valid_name(bad), "{bad}");
        }
    }

    #[test]
    fn install_script_uses_the_right_tool_and_waits_at_the_end() {
        foo_i18n::set_language("es");
        let repo = install_script("kitty", Origin::Native(Manager::Pacman));
        assert!(repo.contains("sudo pacman -S --needed -- 'kitty'"));
        assert!(repo.contains("pkexec pacman -S --needed -- 'kitty'"));
        assert!(!repo.contains("yay"));
        assert!(repo.ends_with("read _"));
        let aur = install_script("paw", Origin::Aur);
        assert!(aur.contains("yay -S --needed -- 'paw'") && aur.contains("paru -S --needed -- 'paw'"));
        assert!(!aur.contains("pacman -S"));
        assert!(info_script("kitty", Origin::Native(Manager::Pacman)).contains("pacman -Qi -- 'kitty'"));
    }

    /// Un directorio con programas de mentira: `pkexec` ejecuta lo que le pasan (como si ya hubiera
    /// autenticado), y `pacman`, `yay`, `paru`, `busctl` y `notify-send` solo anotan cómo los llamaron.
    fn fake_bin(name: &str, tools: &[&str]) -> (PathBuf, PathBuf) {
        use std::os::unix::fs::PermissionsExt;
        // Un directorio distinto por llamada: los tests corren en paralelo y no deben pisarse.
        static NEXT: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
        let n = NEXT.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        let dir = std::env::temp_dir().join(format!("foo-install-test-{}-{n}-{name}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let calls = dir.join("llamadas");
        // El PATH de la prueba es solo este directorio: así nunca corre un `yay` o `pacman` reales.
        // Hacen falta unas pocas herramientas básicas de verdad.
        for basic in ["mkdir", "dirname", "basename", "sleep", "cat"] {
            std::os::unix::fs::symlink(format!("/usr/bin/{basic}"), dir.join(basic)).unwrap();
        }
        let write = |program: &str, body: &str| {
            let path = dir.join(program);
            std::fs::write(&path, format!("#!/bin/sh\n{body}\n")).unwrap();
            std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o755)).unwrap();
        };
        let record = format!(
            "echo \"$(basename \"$0\") $* [sock=$FOO_BROKER_SOCKET]\" >> {}\n[ -z \"$FAKE_FAIL\" ]",
            calls.display()
        );
        for tool in tools {
            if *tool == "foo" {
                // El `foo` de mentira: el ayudante "escucha" durmiendo hasta que le avisan con
                // `broker-done` (o muere de entrada si FAKE_BROKER_DIES, como si cancelaran el pkexec).
                write(
                    "foo",
                    &format!(
                        "echo \"foo $*\" >> {calls}\ncase \"$1 $2\" in\n\
                         \"package broker\") [ -n \"$FAKE_BROKER_DIES\" ] && exit 126; echo $$ > {pid}; exec sleep 30;;\n\
                         \"package broker-done\") kill \"$(cat {pid})\" 2>/dev/null;;\nesac",
                        calls = calls.display(),
                        pid = dir.join("ayudante.pid").display()
                    ),
                );
            } else if *tool == "pkexec" {
                write("pkexec", &format!("echo \"pkexec $*\" >> {}\nexec \"$@\"", calls.display()));
            } else {
                write(tool, &record);
            }
        }
        (dir, calls)
    }

    /// Corre el script con `PATH` limitado a los programas de mentira (más lo básico) y devuelve
    /// (salió bien, llamadas anotadas, registro).
    fn run_background(name: &str, aur: bool, tools: &[&str], fail: bool) -> (bool, String, String) {
        let origin = if aur { Origin::Aur } else { Origin::Native(Manager::Pacman) };
        let (dir, calls) = fake_bin(&format!("{name}-{aur}-{fail}"), tools);
        let log = dir.join("instalacion.log");
        let status = Command::new("/bin/sh")
            .args(["-c", &install_background_script(name, origin, &log, None)])
            .env("PATH", &dir)
            .env("FAKE_FAIL", if fail { "1" } else { "" })
            .stdin(Stdio::null())
            .status()
            .unwrap();
        (
            status.success(),
            std::fs::read_to_string(&calls).unwrap_or_default(),
            std::fs::read_to_string(&log).unwrap_or_default(),
        )
    }

    /// Como [`run_background`] pero para un paquete del AUR **con ayudante**. `socket` dice si el
    /// socket del ayudante existe (un `UnixListener` real, abierto por el test); `dies`, si el
    /// ayudante muere de entrada (el `pkexec` cancelado). Devuelve (salió bien, llamadas, ruta del
    /// `foo` de mentira, ruta del socket).
    fn run_with_broker(
        tools: &[&str],
        socket: bool,
        dies: bool,
        fail: bool,
        tag: &str,
    ) -> (bool, String, PathBuf, PathBuf) {
        let (dir, calls) = fake_bin(&format!("broker-{tag}"), tools);
        let sock = dir.join("ayudante.sock");
        let _listener = socket.then(|| std::os::unix::net::UnixListener::bind(&sock).unwrap());
        let foo = dir.join("foo");
        let broker = Broker { foo: foo.clone(), socket: sock.clone() };
        let script = install_background_script(
            "pipes-rs-bin",
            Origin::Aur,
            &dir.join("instalacion.log"),
            Some(&broker),
        );
        let status = Command::new("/bin/sh")
            .args(["-c", &script])
            .env("PATH", &dir)
            .env("FAKE_BROKER_DIES", if dies { "1" } else { "" })
            .env("FAKE_FAIL", if fail { "1" } else { "" })
            .stdin(Stdio::null())
            .status()
            .unwrap();
        (status.success(), std::fs::read_to_string(&calls).unwrap_or_default(), foo, sock)
    }

    #[test]
    fn aur_install_with_the_broker_asks_pkexec_once_and_runs_yay_with_fu_as_sudo() {
        foo_i18n::set_language("es");
        let (ok, calls, foo, sock) =
            run_with_broker(&["pkexec", "yay", "busctl", "foo"], true, false, false, "ok");
        assert!(ok, "{calls}");
        let (foo, sock) = (foo.display().to_string(), sock.display().to_string());
        // Un solo pkexec, y es el del ayudante (no hay `pkexec pacman`).
        assert_eq!(calls.matches("pkexec ").count(), 1, "{calls}");
        assert!(calls.contains(&format!("pkexec {foo} package broker {sock} pipes-rs-bin")), "{calls}");
        assert!(!calls.contains("pkexec pacman"), "{calls}");
        // yay usa `foo` como sudo y sabe dónde está el ayudante.
        assert!(
            calls
                .contains(&format!("yay -S --needed --noconfirm --sudo {foo} -- pipes-rs-bin [sock={sock}]")),
            "{calls}"
        );
        // Al terminar se apaga el ayudante.
        assert!(calls.contains(&format!("foo package broker-done {sock}")), "{calls}");
        assert!(
            calls.contains("pipes-rs-bin instalado") && calls.contains("sin revisar el PKGBUILD"),
            "{calls}"
        );
    }

    #[test]
    fn aur_install_with_the_broker_reports_a_cancelled_authorization_and_does_not_run_yay() {
        foo_i18n::set_language("es");
        // El pkexec del ayudante termina enseguida (cancelaron el diálogo) y el socket nunca aparece.
        let (ok, calls, _, _) =
            run_with_broker(&["pkexec", "yay", "busctl", "foo"], false, true, false, "cancel");
        assert!(!ok);
        assert!(
            calls.contains("No se pudo instalar pipes-rs-bin") && calls.contains("No se autorizó"),
            "{calls}"
        );
        assert!(!calls.contains("yay "), "sin autorización no se compila nada: {calls}");
        assert!(!calls.contains("pipes-rs-bin instalado"), "{calls}");
    }

    #[test]
    fn aur_install_with_the_broker_shuts_it_down_even_when_yay_fails() {
        foo_i18n::set_language("es");
        let (ok, calls, _, sock) =
            run_with_broker(&["pkexec", "yay", "busctl", "foo"], true, false, true, "fail");
        assert!(!ok);
        assert!(calls.contains(&format!("foo package broker-done {}", sock.display())), "{calls}");
        assert!(calls.contains("No se pudo instalar pipes-rs-bin"), "{calls}");
    }

    #[test]
    fn aur_install_with_the_broker_does_not_ask_for_a_password_without_a_helper_program() {
        foo_i18n::set_language("es");
        // Sin yay ni paru no hay nada que instalar: no se pide la contraseña para nada.
        let (ok, calls, _, _) =
            run_with_broker(&["pkexec", "busctl", "foo"], false, false, false, "nohelper");
        assert!(!ok);
        assert!(!calls.contains("pkexec "), "no debe pedir autorización: {calls}");
        assert!(calls.contains("No se pudo instalar pipes-rs-bin"), "{calls}");
    }

    #[test]
    fn background_install_of_a_repo_package_uses_pkexec_and_noconfirm() {
        foo_i18n::set_language("es");
        let script = install_background_script(
            "kitty",
            Origin::Native(Manager::Pacman),
            Path::new("/tmp/x/instalacion.log"),
            None,
        );
        assert!(script.contains("pkexec pacman -S --needed --noconfirm --"));
        assert!(!script.contains("sudo") && !script.contains("yay") && !script.contains("read _"));
        let (ok, calls, _) = run_background("kitty", false, &["pkexec", "pacman", "busctl"], false);
        assert!(ok);
        assert!(calls.contains("pkexec pacman -S --needed --noconfirm -- kitty"), "{calls}");
        // Avisa al empezar y al terminar, por D-Bus (no hay notify-send en este PATH).
        assert_eq!(calls.matches("busctl --user call org.freedesktop.Notifications").count(), 2, "{calls}");
        assert!(calls.contains("kitty instalado"), "{calls}");
    }

    #[test]
    fn background_install_prefers_notify_send_when_it_exists() {
        foo_i18n::set_language("es");
        let (ok, calls, _) =
            run_background("kitty", false, &["pkexec", "pacman", "busctl", "notify-send"], false);
        assert!(ok);
        assert!(calls.contains("notify-send -a foo"), "{calls}");
        assert!(!calls.contains("busctl"), "{calls}");
    }

    #[test]
    fn background_install_reports_a_failure_and_keeps_the_log() {
        foo_i18n::set_language("es");
        let (ok, calls, log) = run_background("kitty", false, &["pkexec", "pacman", "busctl"], true);
        assert!(!ok);
        assert!(calls.contains("No se pudo instalar kitty") && calls.contains("Mirá el registro"), "{calls}");
        assert!(!calls.contains("kitty instalado"), "{calls}");
        // El registro es el archivo donde quedó la salida del instalador.
        let _ = log;
    }

    #[test]
    fn background_install_from_the_aur_uses_the_helper_with_pkexec() {
        foo_i18n::set_language("es");
        let script = install_background_script("pipes-rs-bin", Origin::Aur, Path::new("/tmp/x/i.log"), None);
        assert!(script.contains("yay -S --needed --noconfirm --sudo pkexec --"));
        assert!(script.contains("paru -S --needed --noconfirm --sudo pkexec --"));
        assert!(!script.contains("pacman -S"));
        let (ok, calls, _) = run_background("pipes-rs-bin", true, &["pkexec", "yay", "busctl"], false);
        assert!(ok);
        assert!(calls.contains("yay -S --needed --noconfirm --sudo pkexec -- pipes-rs-bin"), "{calls}");
        assert!(calls.contains("sin revisar el PKGBUILD"), "{calls}");
        // Sin yay, con paru.
        let (ok, calls, _) = run_background("pipes-rs-bin", true, &["pkexec", "paru", "busctl"], false);
        assert!(
            ok && calls.contains("paru -S --needed --noconfirm --sudo pkexec -- pipes-rs-bin"),
            "{calls}"
        );
    }

    #[test]
    fn background_install_from_the_aur_without_a_helper_fails_clearly() {
        foo_i18n::set_language("es");
        let (ok, calls, log) = run_background("pipes-rs-bin", true, &["pkexec", "busctl"], false);
        assert!(!ok);
        assert!(log.contains("necesita yay o paru"), "{log}");
        assert!(calls.contains("No se pudo instalar pipes-rs-bin"), "{calls}");
    }

    #[test]
    fn the_log_path_is_quoted_safely() {
        foo_i18n::set_language("es");
        let script = install_background_script(
            "kitty",
            Origin::Native(Manager::Pacman),
            Path::new("/tmp/mi carpeta/it's.log"),
            None,
        );
        assert!(script.contains(r"log='/tmp/mi carpeta/it'\''s.log'"), "{script}");
        assert!(install_log_path("kitty").ends_with("install-kitty.log"));
    }

    #[test]
    fn info_script_still_shows_the_info_without_a_pager() {
        foo_i18n::set_language("es");
        use std::os::unix::fs::PermissionsExt;
        // Un `pacman` de mentira que imprime algo reconocible.
        let dir = std::env::temp_dir().join(format!("foo-pkg-test-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let fake = dir.join("pacman");
        std::fs::write(&fake, "#!/bin/sh\necho \"Nombre : $3\"\necho \"Versión : 9.9\"\n").unwrap();
        std::fs::set_permissions(&fake, std::fs::Permissions::from_mode(0o755)).unwrap();

        let run = |pager: &str| {
            let out = Command::new("sh")
                .args(["-c", &info_script("kitty", Origin::Native(Manager::Pacman))])
                .env("PATH", format!("{}:/usr/bin:/bin", dir.display()))
                .env("PAGER", pager)
                .stdin(Stdio::null())
                .output()
                .unwrap();
            String::from_utf8_lossy(&out.stdout).to_string()
        };
        // Sin paginador: lo imprime y avisa que espera una tecla.
        let without = run("no-existe-este-paginador");
        assert!(without.contains("Nombre : 'kitty'") || without.contains("Nombre : kitty"), "{without}");
        assert!(without.contains("Versión : 9.9") && without.contains("Enter para cerrar"), "{without}");
        // Con paginador (`cat` hace de paginador): lo pasa por él y no pide la tecla.
        let with = run("cat");
        assert!(with.contains("Versión : 9.9") && !with.contains("Enter para cerrar"), "{with}");
    }

    #[test]
    fn the_origin_comes_from_the_flags_and_what_is_installed() {
        let make = |dir: &str, programs: &[&str]| -> Vec<PathBuf> {
            use std::os::unix::fs::PermissionsExt;
            let d = std::env::temp_dir().join(format!("foo-origin-test-{}-{dir}", std::process::id()));
            let _ = std::fs::remove_dir_all(&d);
            std::fs::create_dir_all(&d).unwrap();
            for p in programs {
                std::fs::write(d.join(p), "#!/bin/sh\n").unwrap();
                std::fs::set_permissions(d.join(p), std::fs::Permissions::from_mode(0o755)).unwrap();
            }
            vec![d]
        };
        let arch = make("arch", &["pacman", "flatpak"]);
        assert_eq!(resolve_origin(false, false, &arch).unwrap(), Origin::Native(Manager::Pacman));
        assert_eq!(resolve_origin(true, false, &arch).unwrap(), Origin::Aur);
        assert_eq!(resolve_origin(false, true, &arch).unwrap(), Origin::Flatpak);
        // El AUR solo existe en Arch.
        let debian = make("debian", &["apt-get", "apt-cache"]);
        assert_eq!(resolve_origin(false, false, &debian).unwrap(), Origin::Native(Manager::Apt));
        assert!(resolve_origin(true, false, &debian).is_err());
        assert!(resolve_origin(false, true, &debian).is_err(), "sin flatpak instalado");
        // Sin ningún gestor soportado no se puede instalar de la distribución, pero Flatpak sí.
        let nothing = make("nothing", &["flatpak"]);
        assert!(resolve_origin(false, false, &nothing).is_err());
        assert_eq!(resolve_origin(false, true, &nothing).unwrap(), Origin::Flatpak);
        assert!(resolve_origin(true, true, &arch).is_err());
    }

    #[test]
    fn install_commands_per_manager_never_ask_in_the_background() {
        let log = Path::new("/tmp/x.log");
        for (manager, expected) in [
            (Manager::Pacman, "pkexec pacman -S --needed --noconfirm -- \"$name\""),
            (Manager::Apt, "pkexec env DEBIAN_FRONTEND=noninteractive apt-get install -y -- \"$name\""),
            (Manager::Dnf, "pkexec dnf install -y -- \"$name\""),
            (Manager::Zypper, "pkexec zypper --non-interactive install -- \"$name\""),
        ] {
            let script = install_background_script("kitty", Origin::Native(manager), log, None);
            assert!(script.contains(expected), "{manager:?}: {script}");
        }
        let flatpak = install_background_script("org.mozilla.firefox", Origin::Flatpak, log, None);
        assert!(flatpak.contains("flatpak install -y -- \"$name\""), "{flatpak}");
        // Con --noninteractive polkit no puede preguntar y la instalación de sistema falla en silencio.
        assert!(!flatpak.contains("--noninteractive"), "{flatpak}");
        assert!(
            !flatpak.contains("pkexec"),
            "flatpak pide la autorización a polkit por su cuenta: {flatpak}"
        );
        // En un terminal sí se puede responder: sin banderas de "no preguntar".
        let apt = install_script("kitty", Origin::Native(Manager::Apt));
        assert!(apt.contains("sudo apt install -- 'kitty'") && !apt.contains("-y"), "{apt}");
        assert!(install_script("kitty", Origin::Native(Manager::Dnf)).contains("sudo dnf install -- 'kitty'"));
        assert!(install_script("kitty", Origin::Native(Manager::Zypper))
            .contains("sudo zypper install -- 'kitty'"));
        assert!(install_script("org.x.Y", Origin::Flatpak).contains("flatpak install -- 'org.x.Y'"));
        // La información, también por gestor.
        assert!(info_script("kitty", Origin::Native(Manager::Apt)).contains("apt show -- 'kitty'"));
        assert!(info_script("kitty", Origin::Native(Manager::Dnf)).contains("dnf info -- 'kitty'"));
        assert!(info_script("kitty", Origin::Native(Manager::Zypper)).contains("zypper info -- 'kitty'"));
        assert!(info_script("org.x.Y", Origin::Flatpak).contains("flatpak info -- 'org.x.Y'"));
        assert!(info_script("kitty", Origin::Aur).contains("pacman -Qi -- 'kitty'"));
    }

    #[test]
    fn short_queries_and_missing_pacman_do_not_search() {
        foo_i18n::set_language("es");
        let path = [PathBuf::from("/no/hay/nada")];
        let short = search("k", 10, &path);
        assert!(short.packages.is_empty() && short.notes[0].contains("dos letras"));
        let missing = search("kitty", 10, &path);
        assert!(missing.packages.is_empty() && missing.notes[0].contains("gestor de paquetes"));
    }
}
