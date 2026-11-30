//! Gestores de paquetes de otras distribuciones (`apt`, `dnf`, `zypper`) y Flatpak.
//!
//! `packages.rs` busca en Arch (`pacman` y el AUR); acá está lo mismo para Debian y derivadas
//! (`apt`), Fedora y derivadas (`dnf`), openSUSE (`zypper`) y para Flatpak, que va **además** del
//! gestor de la distribución. Ver `docs/adr/0016-paquetes-de-otras-distros.md`.
//!
//! Buscar solo lee y no necesita privilegios: se consulta la caché local de cada gestor (la que la
//! distribución mantiene al día), sin refrescarla. Cada gestor busca en dos pasos, porque ninguno
//! da en una sola llamada el nombre, la descripción, la versión y si está instalado:
//!
//! 1. **Buscar:** nombre y descripción de lo que coincide (`apt-cache search`, `dnf search`,
//!    `zypper search`).
//! 2. **Completar** con la versión, el repositorio y si está instalado, **solo** de los pocos
//!    resultados que se van a mostrar (`apt-cache policy`, `dnf repoquery` y `rpm -q`,
//!    `zypper search -s`).
//!
//! Los parsers son funciones puras y se prueban con salidas reales de cada herramienta.

use std::collections::{HashMap, HashSet};
use std::path::PathBuf;
use std::time::Duration;

use crate::packages::{capture, capture_any_status, in_path, regex_escape, valid_name, Package, Source};

const SEARCH_TIMEOUT: Duration = Duration::from_secs(15);

/// El gestor de paquetes de la distribución.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Manager {
    /// Arch y derivadas (`pacman`, y el AUR con `yay` o `paru`). Su búsqueda está en `packages.rs`.
    Pacman,
    /// Debian y derivadas (Ubuntu, Mint...).
    Apt,
    /// Fedora y derivadas (RHEL, Nobara...).
    Dnf,
    /// openSUSE.
    Zypper,
}

impl Manager {
    /// El gestor de la distribución, según lo que haya instalado. Solo uno: son excluyentes.
    pub fn detect(path: &[PathBuf]) -> Option<Manager> {
        if in_path("pacman", path) {
            Some(Manager::Pacman)
        } else if in_path("apt-get", path) && in_path("apt-cache", path) {
            Some(Manager::Apt)
        } else if in_path("dnf", path) {
            Some(Manager::Dnf)
        } else if in_path("zypper", path) {
            Some(Manager::Zypper)
        } else {
            None
        }
    }

    /// Cómo se llama, para los mensajes.
    pub fn label(self) -> &'static str {
        match self {
            Manager::Pacman => "pacman",
            Manager::Apt => "apt",
            Manager::Dnf => "dnf",
            Manager::Zypper => "zypper",
        }
    }

    /// Paso 1: busca `tokens` y devuelve nombre y descripción de lo que coincide (y lo que el
    /// gestor ya diga de la versión o de si está instalado). `None` si no se pudo consultar.
    /// Con `Pacman` no hace nada: lo resuelve `packages.rs`.
    pub fn search(self, tokens: &[&str], path: &[PathBuf]) -> Option<Vec<Package>> {
        match self {
            Manager::Pacman => None,
            Manager::Apt => {
                // `apt-cache search` toma expresiones regulares y exige que coincidan todas.
                let mut argv = vec!["search".to_string()];
                argv.extend(tokens.iter().map(|t| regex_escape(t)));
                capture(path, "apt-cache", &argv, SEARCH_TIMEOUT).map(|t| parse_apt_search(&t))
            }
            Manager::Dnf => {
                let mut argv = vec!["-q".to_string(), "search".to_string()];
                argv.extend(plain_tokens(tokens));
                capture(path, "dnf", &argv, SEARCH_TIMEOUT).map(|t| parse_dnf_search(&t))
            }
            Manager::Zypper => {
                // Varias palabras en `zypper search` se **suman** (cualquiera): se le pasa solo la
                // más larga, que es la más específica, y el resto lo filtra el ranking local.
                let longest = plain_tokens(tokens).into_iter().max_by_key(|t| t.chars().count())?;
                let argv = zypper_args(&["search", &longest]);
                capture(path, "zypper", &argv, SEARCH_TIMEOUT).map(|t| parse_zypper_search(&t))
            }
        }
    }

    /// Paso 2: completa la versión, el repositorio y si está instalado de `packages`. Lo que no
    /// se pueda consultar queda como estaba.
    pub fn enrich(self, packages: &mut [Package], path: &[PathBuf]) {
        // Solo nombres que un gestor aceptaría: así nada se confunde con una opción.
        let names: Vec<String> = packages
            .iter()
            .filter(|p| p.source == Source::Repo)
            .map(|p| p.name.clone())
            .filter(|n| valid_name(n))
            .collect();
        if names.is_empty() {
            return;
        }
        match self {
            Manager::Pacman => {}
            Manager::Apt => {
                let mut argv = vec!["policy".to_string()];
                argv.extend(names);
                if let Some(text) = capture(path, "apt-cache", &argv, SEARCH_TIMEOUT) {
                    let policy = parse_apt_policy(&text);
                    for p in packages.iter_mut().filter(|p| p.source == Source::Repo) {
                        if let Some((installed, candidate)) = policy.get(&p.name) {
                            p.installed = installed != "(none)";
                            p.version =
                                if candidate != "(none)" { candidate.clone() } else { installed.clone() };
                        }
                    }
                }
            }
            Manager::Dnf => {
                let mut argv = vec![
                    "-q".to_string(),
                    "repoquery".to_string(),
                    "--latest-limit=1".to_string(),
                    "--qf".to_string(),
                    "%{name}|%{version}-%{release}|%{repoid}|%{summary}\n".to_string(),
                ];
                argv.extend(names.iter().cloned());
                let available = capture(path, "dnf", &argv, SEARCH_TIMEOUT).map(|t| parse_dnf_repoquery(&t));
                // `rpm -q` es instantáneo y dice cuáles de esos nombres están instalados.
                let mut rpm = vec!["-q".to_string(), "--qf".to_string(), "%{NAME}\n".to_string()];
                rpm.extend(names);
                // `rpm -q` sale con la cantidad de paquetes que NO están instalados: no es un error.
                let installed =
                    capture_any_status(path, "rpm", &rpm, SEARCH_TIMEOUT).map(|t| parse_rpm_installed(&t));
                for p in packages.iter_mut().filter(|p| p.source == Source::Repo) {
                    if let Some((version, repo)) = available.as_ref().and_then(|a| a.get(&p.name)) {
                        p.version = version.clone();
                        p.repo = repo.clone();
                    }
                    if let Some(set) = &installed {
                        p.installed = set.contains(&p.name);
                    }
                }
            }
            Manager::Zypper => {
                let mut args = vec!["search", "-s", "--match-exact"];
                args.extend(names.iter().map(String::as_str));
                if let Some(text) = capture(path, "zypper", &zypper_args(&args), SEARCH_TIMEOUT) {
                    let versions = parse_zypper_versions(&text);
                    for p in packages.iter_mut().filter(|p| p.source == Source::Repo) {
                        if let Some((version, repo, installed)) = versions.get(&p.name) {
                            p.version = version.clone();
                            p.repo = repo.clone();
                            p.installed = p.installed || *installed;
                        }
                    }
                }
            }
        }
    }
}

/// Los argumentos de `zypper` que se usan siempre: sin preguntar, sin ruido y sin refrescar los
/// repositorios (refrescar necesita privilegios y tarda).
fn zypper_args(rest: &[&str]) -> Vec<String> {
    ["--non-interactive", "--quiet", "--no-refresh"].iter().chain(rest).map(|s| s.to_string()).collect()
}

/// Las palabras de la búsqueda sin lo que un gestor tomaría por una opción (guiones al principio)
/// o por un comodín (`* ? [ ]`).
fn plain_tokens(tokens: &[&str]) -> Vec<String> {
    tokens
        .iter()
        .map(|t| {
            t.trim_start_matches('-')
                .chars()
                .filter(|c| !c.is_control() && !matches!(c, '*' | '?' | '[' | ']'))
                .collect::<String>()
        })
        .filter(|t| !t.is_empty())
        .collect()
}

fn repo_package(name: &str, repo: &str, description: &str) -> Package {
    Package {
        name: name.to_string(),
        repo: repo.to_string(),
        version: String::new(),
        description: description.trim().to_string(),
        installed: false,
        source: Source::Repo,
    }
}

// ---- apt ----

/// Interpreta `apt-cache search`: una línea `nombre - descripción` por paquete.
pub fn parse_apt_search(text: &str) -> Vec<Package> {
    text.lines()
        .filter_map(|line| {
            let (name, description) = line.split_once(" - ")?;
            valid_name(name.trim()).then(|| repo_package(name.trim(), "apt", description))
        })
        .collect()
}

/// Interpreta `apt-cache policy a b c`: por cada paquete, `(instalada, candidata)` (`(none)` si no
/// hay).
pub fn parse_apt_policy(text: &str) -> HashMap<String, (String, String)> {
    let mut out: HashMap<String, (String, String)> = HashMap::new();
    let mut current: Option<String> = None;
    for line in text.lines() {
        if !line.starts_with(char::is_whitespace) {
            current = line.trim_end().strip_suffix(':').map(str::to_string);
            if let Some(name) = &current {
                out.insert(name.clone(), ("(none)".into(), "(none)".into()));
            }
            continue;
        }
        let (Some(name), Some((key, value))) = (&current, line.trim().split_once(':')) else { continue };
        if let Some(entry) = out.get_mut(name) {
            match key {
                "Installed" => entry.0 = value.trim().to_string(),
                "Candidate" => entry.1 = value.trim().to_string(),
                _ => {}
            }
        }
    }
    out
}

// ---- dnf ----

/// Quita la arquitectura de `nombre.arch`, si la tiene.
fn strip_arch(full: &str) -> &str {
    const ARCHES: [&str; 9] =
        ["noarch", "x86_64", "i686", "i386", "aarch64", "armv7hl", "ppc64le", "s390x", "src"];
    match full.rsplit_once('.') {
        Some((name, arch)) if ARCHES.contains(&arch) => name,
        _ => full,
    }
}

/// Interpreta `dnf search`. Las dos versiones de dnf escriben distinto: dnf5, `nombre.arch<TAB>resumen`
/// bajo líneas `Matched fields: ...`; dnf4, `nombre.arch : resumen` bajo líneas `=== ... ===`. Un
/// paquete con varias arquitecturas sale una sola vez.
pub fn parse_dnf_search(text: &str) -> Vec<Package> {
    let mut seen = HashSet::new();
    text.lines()
        .filter_map(|line| {
            let line = line.trim();
            let (full, summary) = line.split_once('\t').or_else(|| line.split_once(" : "))?;
            let name = strip_arch(full.trim());
            (valid_name(name) && seen.insert(name.to_string())).then(|| repo_package(name, "dnf", summary))
        })
        .collect()
}

/// Interpreta `dnf repoquery --qf '%{name}|%{version}-%{release}|%{repoid}|%{summary}'`:
/// `nombre -> (versión, repositorio)`. Se queda con la primera línea de cada nombre.
pub fn parse_dnf_repoquery(text: &str) -> HashMap<String, (String, String)> {
    let mut out = HashMap::new();
    for line in text.lines() {
        let mut fields = line.splitn(4, '|');
        if let (Some(name), Some(version), Some(repo)) = (fields.next(), fields.next(), fields.next()) {
            out.entry(name.trim().to_string())
                .or_insert_with(|| (version.trim().to_string(), repo.trim().to_string()));
        }
    }
    out
}

/// Interpreta `rpm -q --qf '%{NAME}\n' ...`: los nombres instalados. Los que no lo están salen como
/// `package x is not installed`, que no es un nombre.
pub fn parse_rpm_installed(text: &str) -> HashSet<String> {
    text.lines().map(str::trim).filter(|l| !l.is_empty() && !l.contains(' ')).map(str::to_string).collect()
}

// ---- zypper ----

/// Las filas de una tabla de `zypper` (`S | Nombre | ...`), sin el encabezado ni la línea de
/// guiones, con las celdas sin espacios de los costados.
fn zypper_rows(text: &str) -> Vec<Vec<String>> {
    text.lines()
        .filter(|l| l.contains('|'))
        .map(|l| l.split('|').map(|c| c.trim().to_string()).collect::<Vec<_>>())
        .filter(|cells| cells.first().is_some_and(|c| c != "S"))
        .collect()
}

/// Interpreta `zypper search`: `S | Name | Summary | Type`. `S` dice si está instalado (`i`, `i+`;
/// `v` es otra versión instalada).
pub fn parse_zypper_search(text: &str) -> Vec<Package> {
    let mut seen = HashSet::new();
    zypper_rows(text)
        .into_iter()
        .filter_map(|cells| {
            let [status, name, summary, kind] = <[String; 4]>::try_from(cells).ok()?;
            if kind != "package" || !valid_name(&name) || !seen.insert(name.clone()) {
                return None;
            }
            let mut package = repo_package(&name, "zypper", &summary);
            package.installed = status.contains('i') || status.contains('v');
            Some(package)
        })
        .collect()
}

/// Interpreta `zypper search -s`: `S | Name | Type | Version | Arch | Repository`:
/// `nombre -> (versión, repositorio, instalado)`. Un paquete puede salir en varias filas (la
/// instalada y las disponibles): se queda con la primera versión y marca instalado si alguna lo está.
pub fn parse_zypper_versions(text: &str) -> HashMap<String, (String, String, bool)> {
    let mut out: HashMap<String, (String, String, bool)> = HashMap::new();
    for cells in zypper_rows(text) {
        let Ok([status, name, kind, version, _arch, repo]) = <[String; 6]>::try_from(cells) else { continue };
        if kind != "package" {
            continue;
        }
        let installed = status.contains('i') || status.contains('v');
        let entry = out.entry(name).or_insert((version, repo, false));
        entry.2 |= installed;
    }
    out
}

// ---- flatpak ----

/// Interpreta `flatpak search --columns=application,name,description,version,remotes`: columnas
/// separadas por tabulador. El nombre del paquete es el identificador de la aplicación
/// (`org.mozilla.firefox`), que es lo que se instala; el nombre legible va al principio de la
/// descripción.
pub fn parse_flatpak_search(text: &str) -> Vec<Package> {
    text.lines()
        .filter_map(|line| {
            let mut cells = line.split('\t');
            let (app, name, description, version, remotes) =
                (cells.next()?, cells.next()?, cells.next()?, cells.next()?, cells.next()?);
            if !valid_name(app.trim()) {
                return None;
            }
            let (name, description) = (name.trim(), description.trim());
            let description = match (name.is_empty(), description.is_empty()) {
                (false, false) => format!("{name}: {description}"),
                (false, true) => name.to_string(),
                _ => description.to_string(),
            };
            Some(Package {
                name: app.trim().to_string(),
                repo: remotes.split(',').next().unwrap_or("flathub").trim().to_string(),
                version: version.trim().to_string(),
                description,
                installed: false,
                source: Source::Flatpak,
            })
        })
        .collect()
}

/// Interpreta `flatpak list --app --columns=application`: un identificador por línea.
pub fn parse_flatpak_installed(text: &str) -> HashSet<String> {
    text.lines().map(str::trim).filter(|l| !l.is_empty()).map(str::to_string).collect()
}

/// Busca en Flatpak (en todos los remotos que haya configurados) y marca lo ya instalado. `None` si
/// `flatpak` no está o no se pudo consultar.
pub fn search_flatpak(tokens: &[&str], path: &[PathBuf]) -> Option<Vec<Package>> {
    if !in_path("flatpak", path) {
        return None;
    }
    let mut argv =
        vec!["search".to_string(), "--columns=application,name,description,version,remotes".to_string()];
    argv.extend(plain_tokens(tokens));
    let mut packages = parse_flatpak_search(&capture(path, "flatpak", &argv, SEARCH_TIMEOUT)?);
    let list = ["list", "--app", "--columns=application"].map(String::from);
    if let Some(text) = capture(path, "flatpak", &list, SEARCH_TIMEOUT) {
        let installed = parse_flatpak_installed(&text);
        for p in &mut packages {
            p.installed = installed.contains(&p.name);
        }
    }
    Some(packages)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::os::unix::fs::PermissionsExt;

    // Todas las salidas de abajo son reales: de `debian:stable-slim` (Debian 13), `fedora:latest`
    // (dnf5 5.4), `opensuse/tumbleweed` (zypper 1.14) y Flatpak 1.18 en la VM de pruebas.

    #[test]
    fn parses_apt_search() {
        let out = "cowsay - configurable talking cow\n\
                   cowsay-off - configurable talking cow (offensive cows)\n\
                   xcowsay - Graphical configurable talking cow\n\
                   libadios2-common-c++11-dev - Adaptable IO system for simulations - C++11 binding include files (common)\n";
        let found = parse_apt_search(out);
        assert_eq!(found.len(), 4);
        assert_eq!(found[0].name, "cowsay");
        assert_eq!(found[0].description, "configurable talking cow");
        assert_eq!(found[0].repo, "apt");
        // La descripción puede traer más " - ": solo se corta en el primero.
        assert_eq!(found[3].name, "libadios2-common-c++11-dev");
        assert!(found[3].description.starts_with("Adaptable IO system for simulations - C++11"));
        assert!(found.iter().all(|p| p.source == Source::Repo && !p.installed));
    }

    #[test]
    fn parses_apt_policy() {
        let out = "bash:\n  Installed: 5.2.37-2+b10\n  Candidate: 5.2.37-2+b10\n  Version table:\n *** 5.2.37-2+b10 500\n        500 http://deb.debian.org/debian stable/main amd64 Packages\n        100 /var/lib/dpkg/status\n\
                   cowsay:\n  Installed: (none)\n  Candidate: 3.03+dfsg2-8\n  Version table:\n     3.03+dfsg2-8 500\n        500 http://deb.debian.org/debian stable/main amd64 Packages\n";
        let policy = parse_apt_policy(out);
        assert_eq!(policy["bash"], ("5.2.37-2+b10".to_string(), "5.2.37-2+b10".to_string()));
        assert_eq!(policy["cowsay"], ("(none)".to_string(), "3.03+dfsg2-8".to_string()));
        assert_eq!(policy.len(), 2);
    }

    #[test]
    fn parses_dnf5_search() {
        let out = "Matched fields: name (exact)\n cowsay.noarch\tConfigurable speaking/thinking cow\n\
                   Matched fields: name, summary\n cowsay-beefymiracle.noarch\tCowsay file for the Beefy Miracle\n\
                   Matched fields: name\n xcowsay.x86_64\tDisplays a cute cow and message on your desktop\n\
                   Matched fields: name\n xcowsay.i686\tDisplays a cute cow and message on your desktop\n";
        let found = parse_dnf_search(out);
        let names: Vec<&str> = found.iter().map(|p| p.name.as_str()).collect();
        // `xcowsay` está en dos arquitecturas y sale una sola vez, sin la arquitectura.
        assert_eq!(names, ["cowsay", "cowsay-beefymiracle", "xcowsay"]);
        assert_eq!(found[0].description, "Configurable speaking/thinking cow");
    }

    #[test]
    fn parses_dnf4_search() {
        // dnf4 usa " : " y encabezados con signos igual (formato documentado de dnf4).
        let out = "Last metadata expiration check: 0:12:34 ago on Sat 28 Nov 2026.\n\
                   ================== Name Exactly Matched: cowsay ===================\n\
                   cowsay.noarch : Configurable speaking/thinking cow\n\
                   =================== Name & Summary Matched: cow ====================\n\
                   xcowsay.x86_64 : Displays a cute cow and message on your desktop\n";
        let found = parse_dnf_search(out);
        let names: Vec<&str> = found.iter().map(|p| p.name.as_str()).collect();
        assert_eq!(names, ["cowsay", "xcowsay"]);
    }

    #[test]
    fn parses_dnf_repoquery_and_rpm() {
        let out = "bash|5.3.15-2.fc45|fedora|The GNU Bourne Again shell\n\
                   cowsay|3.8.4-6.fc45|fedora|Configurable speaking/thinking cow\n\
                   cowsay|3.8.4-5.fc45|updates|Un resumen | con una barra\n\
                   xcowsay|1.6-11.fc45|fedora|Displays a cute cow and message on your desktop\n";
        let available = parse_dnf_repoquery(out);
        assert_eq!(available["cowsay"], ("3.8.4-6.fc45".to_string(), "fedora".to_string()));
        assert_eq!(available.len(), 3);
        let installed = parse_rpm_installed("cowsay\nbash\npackage no-existe is not installed\n");
        assert!(installed.contains("bash") && installed.contains("cowsay") && installed.len() == 2);
    }

    #[test]
    fn parses_zypper_search() {
        let out = "\nS  | Name    | Summary                                                 | Type\n\
                   ---+---------+---------------------------------------------------------+--------\n\
                   i+ | bash    | The GNU Bourne-Again Shell                              | package\n\
                      | cowsay  | Configurable talking cow (and some other creatures)     | package\n\
                      | xcowsay | Tool that displays a cow and message on the X11 desktop | package\n\
                      | cowsay  | Un patrón con el mismo nombre                           | srcpackage\n";
        let found = parse_zypper_search(out);
        let names: Vec<&str> = found.iter().map(|p| p.name.as_str()).collect();
        assert_eq!(names, ["bash", "cowsay", "xcowsay"]);
        assert!(found[0].installed && !found[1].installed);
        assert_eq!(found[1].description, "Configurable talking cow (and some other creatures)");
        // Sin resultados `zypper` escribe un aviso y sale con 104: no hay filas.
        assert!(parse_zypper_search("No matching items found.\n").is_empty());
    }

    #[test]
    fn parses_zypper_versions() {
        let out = "\nS  | Name    | Type    | Version     | Arch   | Repository\n\
                   ---+---------+---------+-------------+--------+------------------------\n\
                   i+ | bash    | package | 5.3.20-11.1 | x86_64 | openSUSE-Tumbleweed-Oss\n\
                      | cowsay  | package | 3.8.4-1.5   | noarch | openSUSE-Tumbleweed-Oss\n\
                      | xcowsay | package | 1.6-1.17    | x86_64 | openSUSE-Tumbleweed-Oss\n\
                   v  | cowsay  | package | 3.8.3-1.1   | noarch | @System\n";
        let versions = parse_zypper_versions(out);
        assert_eq!(
            versions["bash"],
            ("5.3.20-11.1".to_string(), "openSUSE-Tumbleweed-Oss".to_string(), true)
        );
        // La primera versión manda, y una fila instalada marca el paquete como instalado.
        assert_eq!(
            versions["cowsay"],
            ("3.8.4-1.5".to_string(), "openSUSE-Tumbleweed-Oss".to_string(), true)
        );
        assert!(!versions["xcowsay"].2);
    }

    #[test]
    fn parses_flatpak_search() {
        let out = "io.github.erkin.ponysay\tPonysay\tcowsay reimplemention for ponies\t3.0.3a\tflathub\n\
                   org.mozilla.firefox\tFirefox\tFast, Private & Safe Web Browser\t161.0\tflathub,fedora\n\
                   org.sin.Descripcion\tSolo Nombre\t\t1.0\tflathub\n\
                   No matches found\n";
        let found = parse_flatpak_search(out);
        assert_eq!(found.len(), 3, "{found:?}");
        assert_eq!(found[1].name, "org.mozilla.firefox");
        assert_eq!(found[1].description, "Firefox: Fast, Private & Safe Web Browser");
        assert_eq!(found[1].version, "161.0");
        // Con varios remotos se queda con el primero.
        assert_eq!(found[1].repo, "flathub");
        assert_eq!(found[2].description, "Solo Nombre");
        assert!(found.iter().all(|p| p.source == Source::Flatpak));
        assert_eq!(parse_flatpak_installed("org.mozilla.firefox\n\ncom.x.Y\n").len(), 2);
    }

    #[test]
    fn plain_tokens_drop_options_and_wildcards() {
        assert_eq!(
            plain_tokens(&["--help", "-x", "py*thon", "a?b", "[x]", "---", "yaml"]),
            ["help", "x", "python", "ab", "x", "yaml"]
        );
        assert!(plain_tokens(&["-", "--", "*"]).is_empty());
    }

    // ---- detección y búsqueda con programas de mentira ----

    fn fake_path(name: &str, programs: &[(&str, &str)]) -> Vec<PathBuf> {
        let dir = std::env::temp_dir().join(format!("foo-distros-test-{}-{name}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        for (program, body) in programs {
            let path = dir.join(program);
            std::fs::write(&path, format!("#!/bin/sh\n{body}\n")).unwrap();
            std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o755)).unwrap();
        }
        vec![dir]
    }

    #[test]
    fn detects_the_distribution_manager() {
        let none = fake_path("none", &[]);
        assert_eq!(Manager::detect(&none), None);
        let apt = fake_path("apt", &[("apt-get", ""), ("apt-cache", "")]);
        assert_eq!(Manager::detect(&apt), Some(Manager::Apt));
        // `apt-get` solo no alcanza.
        assert_eq!(Manager::detect(&fake_path("half", &[("apt-get", "")])), None);
        assert_eq!(Manager::detect(&fake_path("dnf", &[("dnf", "")])), Some(Manager::Dnf));
        assert_eq!(Manager::detect(&fake_path("zypper", &[("zypper", "")])), Some(Manager::Zypper));
        // Si hay pacman, es Arch aunque haya otros programas.
        let both = fake_path("both", &[("pacman", ""), ("dnf", "")]);
        assert_eq!(Manager::detect(&both), Some(Manager::Pacman));
    }

    #[test]
    fn dnf_enrich_reads_rpm_even_when_it_exits_with_the_count_of_missing_packages() {
        // Regresión: `rpm -q a b c` sale con 2 si faltan dos, y eso descartaba la salida entera
        // (y el paquete que sí estaba instalado salía como no instalado).
        let dnf = "echo 'cowsay|3.8.4-6.fc45|fedora|Configurable speaking/thinking cow'; echo 'xcowsay|1.6-11.fc45|fedora|x'; echo 'cowsay-beefymiracle|1.0-34.fc45|fedora|y'";
        let rpm = "echo cowsay; echo 'package cowsay-beefymiracle is not installed'; echo 'package xcowsay is not installed'; exit 2";
        let path = fake_path("rpmcount", &[("dnf", dnf), ("rpm", rpm)]);
        let mut found = vec![
            repo_package("cowsay", "dnf", "a"),
            repo_package("cowsay-beefymiracle", "dnf", "b"),
            repo_package("xcowsay", "dnf", "c"),
        ];
        Manager::Dnf.enrich(&mut found, &path);
        let state: Vec<_> =
            found.iter().map(|p| (p.name.as_str(), p.installed, p.version.as_str())).collect();
        assert_eq!(
            state,
            [
                ("cowsay", true, "3.8.4-6.fc45"),
                ("cowsay-beefymiracle", false, "1.0-34.fc45"),
                ("xcowsay", false, "1.6-11.fc45")
            ]
        );
    }

    #[test]
    fn apt_search_and_enrich_run_the_real_commands() {
        // `apt-cache` de mentira: contesta lo mismo que el real (salidas copiadas de Debian).
        let script = "case \"$1\" in\n\
            search) echo 'cowsay - configurable talking cow'; echo 'xcowsay - Graphical configurable talking cow';;\n\
            policy) shift; for p in \"$@\"; do case $p in\n\
              cowsay) printf 'cowsay:\\n  Installed: 3.03\\n  Candidate: 3.03\\n';;\n\
              *) printf '%s:\\n  Installed: (none)\\n  Candidate: 1.6\\n' \"$p\";; esac; done;;\n\
            esac";
        let path = vec![fake_path("aptsearch", &[("apt-cache", script)]).remove(0)];
        let mut found = Manager::Apt.search(&["cow"], &path).unwrap();
        Manager::Apt.enrich(&mut found, &path);
        assert_eq!(found.len(), 2);
        assert!(found[0].installed && found[0].version == "3.03");
        assert!(!found[1].installed && found[1].version == "1.6");
    }
}
