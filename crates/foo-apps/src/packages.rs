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
use std::time::{Duration, Instant, SystemTime};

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

    /// El orden entre fuentes a igual clase de coincidencia: primero los repositorios de CachyOS
    /// (`cachyos`, `cachyos-v3`, `cachyos-extra-v3`...), después el resto de los repositorios
    /// (`core`, `extra`, `multilib`...), después el AUR y al final Flatpak.
    fn source_order(&self) -> u8 {
        match self.source {
            Source::Repo if is_cachyos_repo(&self.repo) => 0,
            Source::Repo => 1,
            Source::Aur => 2,
            Source::Flatpak => 3,
        }
    }
}

/// Si `repo` es un repositorio de CachyOS: `cachyos` y los que empiezan con `cachyos-`
/// (`cachyos-v3`, `cachyos-core-v4`, `cachyos-znver4`...).
fn is_cachyos_repo(repo: &str) -> bool {
    let repo = repo.to_ascii_lowercase();
    repo == "cachyos" || repo.starts_with("cachyos-")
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

/// Los argumentos de `yay` o `paru` para buscar en el AUR. A diferencia de `pacman -Ss`, no se
/// escapan como regex: `paru` busca el texto tal cual y con `android\-studio` no devuelve nada.
/// El `--` evita que un término que empieza con guion se tome por una opción.
fn helper_search_args(tokens: &[String]) -> Vec<String> {
    let mut argv = vec!["-Ssa".to_string(), "--".to_string()];
    argv.extend(tokens.iter().cloned());
    argv
}

/// Qué tipo de coincidencia es la peor de todas las palabras de la búsqueda. Va de 0 (solo aparece
/// en la descripción) a 4 (el nombre es exactamente la palabra). Se agrupa a propósito: dentro de
/// una misma clase manda la fuente (CachyOS, repositorios, AUR), no que el nombre sea unas letras
/// más corto.
fn match_class(name_score: f64) -> u8 {
    match name_score {
        s if s >= 100.0 => 4,
        s if s >= 80.0 => 3,
        s if s >= 70.0 => 2,
        s if s >= 45.0 => 1,
        _ => 0,
    }
}

/// Ordena los resultados. Primero por clase de coincidencia: un nombre exacto, después los que
/// empiezan con la palabra, después los que la tienen como palabra o adentro, y por último los que
/// solo la mencionan en la descripción. Dentro de cada clase, por fuente: **CachyOS, repositorios
/// de la distribución, AUR y Flatpak**; y a igual fuente, por puntaje y por nombre.
pub fn rank(query: &str, packages: Vec<Package>) -> Vec<Package> {
    let tokens: Vec<String> = fold(query).split_whitespace().map(str::to_string).collect();
    let mut scored: Vec<(u8, f64, Package)> = packages
        .into_iter()
        .filter_map(|p| {
            let (name, description) = (fold(&p.name), fold(&p.description));
            let (mut total, mut class) = (0.0, u8::MAX);
            for token in &tokens {
                let by_name = text_score(token, &name, false);
                let by_description = 0.25 * text_score(token, &description, false);
                let best = by_name.max(by_description);
                if best <= 0.0 {
                    return None;
                }
                class = class.min(if by_name >= by_description { match_class(by_name) } else { 0 });
                total += best;
            }
            Some((if tokens.is_empty() { 0 } else { class }, total, p))
        })
        .collect();
    scored.sort_by(|a, b| {
        b.0.cmp(&a.0)
            .then(a.2.source_order().cmp(&b.2.source_order()))
            .then(b.1.partial_cmp(&a.1).unwrap_or(std::cmp::Ordering::Equal))
            .then_with(|| a.2.name.cmp(&b.2.name))
    });
    scored.into_iter().map(|(_, _, p)| p).collect()
}

/// Dónde guarda pacman sus bases (`DBPath` por defecto).
const PACMAN_DB: &str = "/var/lib/pacman";

/// Armar el índice lista todos los paquetes con `pacman -Ss .`, que tarda más que una búsqueda.
const INDEX_TIMEOUT: Duration = Duration::from_secs(30);

/// Cuándo se tocaron por última vez las bases de pacman: la carpeta `local` (cambia al instalar o
/// quitar algo) y cada `sync/*.db` (cambia con `pacman -Sy`). Si cambia, el índice quedó viejo.
pub type DbStamp = Vec<(PathBuf, Option<SystemTime>)>;

/// El [`DbStamp`] de las bases de pacman que están en `root`.
pub fn db_stamp(root: &Path) -> DbStamp {
    let modified = |path: &Path| std::fs::metadata(path).and_then(|m| m.modified()).ok();
    let local = root.join("local");
    let mut stamp = vec![(local.clone(), modified(&local))];
    let mut dbs: Vec<PathBuf> = std::fs::read_dir(root.join("sync"))
        .into_iter()
        .flatten()
        .flatten()
        .map(|entry| entry.path())
        .filter(|path| path.extension().is_some_and(|ext| ext == "db"))
        .collect();
    dbs.sort();
    stamp.extend(dbs.into_iter().map(|path| {
        let at = modified(&path);
        (path, at)
    }));
    stamp
}

/// Un [`DbStamp`] sirve si se pudo leer `local` y hay al menos una base sincronizada.
fn stamp_is_usable(stamp: &DbStamp) -> bool {
    stamp.len() > 1 && stamp.iter().all(|(_, at)| at.is_some())
}

struct IndexEntry {
    package: Package,
    /// Nombre y descripción en minúsculas, para buscar sin rehacerlo. Solo minúsculas, sin sacar
    /// los acentos: `pacman -Ss` tampoco lo hace, y así el índice da lo mismo que `pacman`.
    name: String,
    description: String,
}

/// Todos los paquetes de los repositorios de pacman, en memoria. Buscar `pacman -Ss` cuesta de
/// 0,1 s a más de 1 s según la CPU (lee todas las bases y les pasa una expresión regular); con el
/// índice, buscar es filtrar una lista y tarda milisegundos. Se arma una vez y se rehace cuando
/// cambian las bases ([`RepoIndex::is_current`]).
pub struct RepoIndex {
    entries: Vec<IndexEntry>,
    root: PathBuf,
    stamp: DbStamp,
}

impl RepoIndex {
    /// Arma el índice con `pacman`. `None` si no hay pacman o sus bases, o si falla.
    pub fn build(path: &[PathBuf]) -> Option<RepoIndex> {
        Self::build_in(Path::new(PACMAN_DB), path)
    }

    fn build_in(root: &Path, path: &[PathBuf]) -> Option<RepoIndex> {
        // La marca se toma antes de leer: si las bases cambian mientras se lee, queda vieja y se rehace.
        let stamp = db_stamp(root);
        if !stamp_is_usable(&stamp) {
            return None;
        }
        let argv = ["-Ss".to_string(), ".".to_string()];
        let text = capture(path, "pacman", &argv, INDEX_TIMEOUT)?;
        let packages: Vec<Package> = parse_listing(&text).into_iter().filter(|p| !p.is_aur()).collect();
        (!packages.is_empty()).then(|| Self::from_packages(packages, root.to_path_buf(), stamp))
    }

    fn from_packages(packages: Vec<Package>, root: PathBuf, stamp: DbStamp) -> RepoIndex {
        let entries = packages
            .into_iter()
            .map(|package| IndexEntry {
                name: package.name.to_lowercase(),
                description: package.description.to_lowercase(),
                package,
            })
            .collect();
        RepoIndex { entries, root, stamp }
    }

    /// Si las bases de pacman siguen como cuando se armó.
    pub fn is_current(&self) -> bool {
        db_stamp(&self.root) == self.stamp
    }

    /// Cuántos paquetes tiene.
    pub fn len(&self) -> usize {
        self.entries.len()
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    /// Los paquetes que traen todas las palabras en el nombre o en la descripción (sin distinguir
    /// mayúsculas), como `pacman -Ss`. Sin ordenar: de eso se ocupa [`rank`].
    pub fn search(&self, tokens: &[&str]) -> Vec<Package> {
        let tokens: Vec<String> = tokens.iter().map(|t| t.to_lowercase()).collect();
        self.entries
            .iter()
            .filter(|e| {
                tokens.iter().all(|t| e.name.contains(t.as_str()) || e.description.contains(t.as_str()))
            })
            .map(|e| e.package.clone())
            .collect()
    }
}

/// Dónde buscar y desde cuántas letras: `launcher.packages.*` de la configuración.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SearchOptions {
    /// Buscar también en el AUR (con `yay` o `paru`).
    pub aur: bool,
    /// Buscar también en Flatpak.
    pub flatpak: bool,
    /// Cuántas letras hacen falta para buscar.
    pub min_chars: usize,
}

impl Default for SearchOptions {
    fn default() -> Self {
        SearchOptions { aur: true, flatpak: true, min_chars: 2 }
    }
}

/// [`search_with`] con lo de siempre: AUR y Flatpak, desde dos letras.
pub fn search(query: &str, limit: usize, path: &[PathBuf]) -> Found {
    search_with(query, limit, path, &SearchOptions::default())
}

/// Busca `query` en los repositorios de la distribución y, según lo que haya instalado y lo que diga
/// `options`, en el AUR (`yay` o `paru`, en Arch) y en Flatpak, todo a la vez. Con menos de
/// `options.min_chars` letras no se busca (devolvería miles de paquetes).
pub fn search_with(query: &str, limit: usize, path: &[PathBuf], options: &SearchOptions) -> Found {
    search_with_index(query, limit, path, options, None)
}

/// Como [`search_with`], pero si hay un `index` (Arch) los repositorios se buscan ahí, en memoria,
/// en vez de lanzar `pacman -Ss`.
pub fn search_with_index(
    query: &str,
    limit: usize,
    path: &[PathBuf],
    options: &SearchOptions,
    index: Option<&RepoIndex>,
) -> Found {
    let tokens: Vec<&str> = query.split_whitespace().collect();
    let min = options.min_chars.max(1);
    if query.chars().filter(|c| !c.is_whitespace()).count() < min {
        return Found { packages: vec![], notes: vec![t!("apps-packages-query-too-short", count = min)] };
    }
    let manager = Manager::detect(path);
    let flatpak = options.flatpak && in_path("flatpak", path);
    if manager.is_none() && !flatpak {
        return Found { packages: vec![], notes: vec![t!("apps-packages-no-manager-or-flatpak")] };
    }
    let helper = if manager == Some(Manager::Pacman) && options.aur {
        ["yay", "paru"].into_iter().find(|h| in_path(h, path))
    } else {
        None
    };

    // Todas las consultas corren en paralelo: el AUR y Flatpak dependen de la red y tardan más.
    let (tx, rx) = mpsc::channel::<(&str, Option<Vec<Package>>)>();
    let owned: Vec<String> = tokens.iter().map(|t| t.to_string()).collect();
    let mut all = Vec::new();
    // El índice en memoria responde al instante: no hace falta lanzar `pacman`.
    let indexed = index.filter(|_| manager == Some(Manager::Pacman));
    if let Some(index) = indexed {
        all.extend(index.search(&tokens));
    }
    if let (Some(manager), None) = (manager, indexed) {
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
            let argv = helper_search_args(&owned);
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
    if manager == Some(Manager::Pacman) && options.aur && helper.is_none() {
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
    // Los textos de las notificaciones ya traducidos y entre comillas para `sh`.
    let failed = shell_quote(&t!("apps-install-failed-title", name = name));
    let not_authorized = shell_quote(&t!("apps-install-not-authorized"));
    let authorization_timeout = shell_quote(&t!("apps-install-authorization-timeout"));
    let needs_helper = shell_quote(&t!("apps-install-aur-needs-helper"));
    let texts = Texts {
        starting: t!("apps-install-installing-title", name = name),
        starting_body: t!("apps-install-may-ask-password"),
        finished: t!("apps-install-installed-title", name = name),
        finished_body: if origin == Origin::Aur {
            t!("apps-install-done-aur")
        } else {
            t!("apps-install-done")
        },
        failed: t!("apps-install-failed-title", name = name),
        see_log: t!("apps-install-see-log", path = log_path.as_str()),
    };

    // La función `job` hace la instalación; `setup` y `teardown` rodean al ayudante, si hay. La
    // primera línea del registro es el comando (la UI la muestra como `$ …`).
    let (setup, install, teardown) = match (origin, broker) {
        (Origin::Native(manager), _) => (
            String::new(),
            format!(
                "printf '%s\\n' \"$ pkexec {shown}\"; pkexec {run}",
                shown = native_install(manager, "$name", false),
                run = native_install(manager, "\"$name\"", false)
            ),
            String::new(),
        ),
        (Origin::Flatpak, _) => (
            String::new(),
            "printf '%s\\n' \"$ flatpak install -y -- $name\"; flatpak install -y -- \"$name\"".to_string(),
            String::new(),
        ),
        (Origin::Aur, None) => (
            String::new(),
            format!(
                "if command -v yay >/dev/null 2>&1; then printf '%s\\n' \"$ yay -S --needed --noconfirm -- $name\"; \
                 yay -S --needed --noconfirm --sudo pkexec -- \"$name\"; \
                 elif command -v paru >/dev/null 2>&1; then printf '%s\\n' \"$ paru -S --needed --noconfirm -- $name\"; \
                 paru -S --needed --noconfirm --sudo pkexec -- \"$name\"; \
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
                       finish cancelled; notify {failed} {not_authorized}; exit 1; fi\n\
                     tries=$((tries + 1))\n\
                     if [ \"$tries\" -gt 600 ]; then kill \"$helper\" 2>/dev/null\n\
                       finish cancelled; notify {failed} {authorization_timeout}; exit 1; fi\n\
                     sleep 0.5\n\
                   done\n\
                   export FOO_BROKER_SOCKET=\"$sock\"\n\
                 fi\n",
                foo = shell_quote(&broker.foo.display().to_string()),
                sock = shell_quote(&broker.socket.display().to_string()),
            ),
            format!(
                "if command -v yay >/dev/null 2>&1; then printf '%s\\n' \"$ yay -S --needed --noconfirm -- $name\"; \
                 yay -S --needed --noconfirm --sudo \"$foo\" -- \"$name\"; \
                 elif command -v paru >/dev/null 2>&1; then printf '%s\\n' \"$ paru -S --needed --noconfirm -- $name\"; \
                 paru -S --needed --noconfirm --sudo \"$foo\" -- \"$name\"; \
                 else echo {needs_helper}; false; fi"
            ),
            // Se apaga el ayudante pase lo que pase (y si no, se apaga solo a los 30 minutos).
            "if [ -n \"$helper\" ]; then \"$foo\" package broker-done \"$sock\" >/dev/null 2>&1; \
             wait \"$helper\" 2>/dev/null; fi\n"
                .to_string(),
        ),
    };
    background(name, log, &texts, &setup, &install, &teardown)
}

/// Lo que dicen las notificaciones de un trabajo en segundo plano (instalar o quitar).
struct Texts {
    starting: String,
    starting_body: String,
    finished: String,
    finished_body: String,
    failed: String,
    see_log: String,
}

/// El script de un trabajo en segundo plano: avisa al empezar, corre `job` (con `setup` antes y
/// `teardown` después) dejando la salida en `log`, y avisa al terminar. Deja el estado en el archivo
/// de [`state_path`] (`running <pid>`, y al final `done`, `failed` o `cancelled`) para que el
/// lanzador muestre el avance ([`job_status`]).
fn background(name: &str, log: &Path, texts: &Texts, setup: &str, job: &str, teardown: &str) -> String {
    let state = shell_quote(&state_path(log).display().to_string());
    let log = shell_quote(&log.display().to_string());
    let name_q = shell_quote(name);
    let q = |text: &str| shell_quote(text);
    format!(
        "name={name_q}; log={log}; state={state}; mkdir -p \"$(dirname \"$log\")\"; : >\"$log\"\n\
         finish() {{ echo \"$1\" >\"$state\"; }}\n\
         echo \"running $$\" >\"$state\"\n\
         notify() {{\n\
           if command -v notify-send >/dev/null 2>&1; then notify-send -a foo -i package-x-generic \"$1\" \"$2\"\n\
           else busctl --user call org.freedesktop.Notifications /org/freedesktop/Notifications \
             org.freedesktop.Notifications Notify susssasa{{sv}}i foo 0 package-x-generic \"$1\" \"$2\" 0 0 6000 \
             >/dev/null 2>&1; fi\n\
         }}\n\
         job() {{ {job}; }}\n\
         notify {starting} {starting_body}\n\
         {setup}\
         job >>\"$log\" 2>&1; rc=$?\n\
         {teardown}\
         if [ \"$rc\" -eq 0 ]; then finish done; notify {finished} {finished_body}\n\
         else if [ \"$rc\" -eq 126 ] || [ \"$rc\" -eq 127 ]; then finish cancelled; else finish failed; fi\n\
           notify {failed} {see_log}; exit 1; fi",
        starting = q(&texts.starting),
        starting_body = q(&texts.starting_body),
        finished = q(&texts.finished),
        finished_body = q(&texts.finished_body),
        failed = q(&texts.failed),
        see_log = q(&texts.see_log),
    )
}

/// El comando del gestor `manager` que quita `name` (ya entre comillas), sin `pkexec` y sin preguntar.
/// No quita dependencias ni archivos de configuración: solo el paquete.
fn native_remove(manager: Manager, name: &str) -> String {
    match manager {
        Manager::Pacman => format!("pacman -R --noconfirm -- {name}"),
        Manager::Apt => format!("env DEBIAN_FRONTEND=noninteractive apt-get remove -y -- {name}"),
        Manager::Dnf => format!("dnf remove -y -- {name}"),
        Manager::Zypper => format!("zypper --non-interactive remove -- {name}"),
    }
}

/// El comando de `sh` que **quita** `name` en segundo plano («Quitar» en el lanzador): como
/// [`install_background_script`], con `pkexec` (o `flatpak uninstall`, que pide la autorización a
/// polkit por su cuenta). Un paquete del AUR instalado es un paquete más de pacman.
pub fn remove_background_script(name: &str, origin: Origin, log: &Path) -> String {
    let log_path = log.display().to_string();
    let texts = Texts {
        starting: t!("apps-remove-removing-title", name = name),
        starting_body: t!("apps-install-may-ask-password"),
        finished: t!("apps-remove-removed-title", name = name),
        finished_body: t!("apps-remove-done"),
        failed: t!("apps-remove-failed-title", name = name),
        see_log: t!("apps-install-see-log", path = log_path.as_str()),
    };
    let job = match origin {
        Origin::Native(manager) => format!(
            "printf '%s\\n' \"$ pkexec {shown}\"; pkexec {run}",
            shown = native_remove(manager, "$name"),
            run = native_remove(manager, "\"$name\"")
        ),
        Origin::Aur => format!(
            "printf '%s\\n' \"$ pkexec {shown}\"; pkexec {run}",
            shown = native_remove(Manager::Pacman, "$name"),
            run = native_remove(Manager::Pacman, "\"$name\"")
        ),
        Origin::Flatpak => {
            "printf '%s\\n' \"$ flatpak uninstall -y -- $name\"; flatpak uninstall -y -- \"$name\""
                .to_string()
        }
    };
    background(name, log, &texts, "", &job, "")
}

/// Un trabajo en segundo plano: instalar o quitar.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Job {
    Install,
    Remove,
}

/// Cómo va un trabajo en segundo plano.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum JobState {
    /// No hay registro de ninguno.
    None,
    Running,
    Done,
    Failed,
    /// No se autorizó (se canceló el pedido de contraseña).
    Cancelled,
}

/// El estado de un trabajo (`foo package status`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct JobStatus {
    pub name: String,
    pub job: Job,
    pub state: JobState,
    /// Una estimación del avance, de 0 a 100 (100 al terminar bien).
    pub progress: u8,
    /// Las últimas líneas del registro. La primera de todas es el comando (`$ pkexec pacman …`).
    pub lines: Vec<String>,
    pub log: PathBuf,
}

/// El registro de un trabajo: `install-<nombre>.log` o `remove-<nombre>.log`.
pub fn job_log_path(job: Job, name: &str) -> PathBuf {
    match job {
        Job::Install => install_log_path(name),
        Job::Remove => {
            let state = crate::history::path();
            state.parent().unwrap_or(Path::new(".")).join(format!("remove-{name}.log"))
        }
    }
}

/// El archivo con el estado del trabajo cuyo registro es `log` (`install-<nombre>.state`).
pub fn state_path(log: &Path) -> PathBuf {
    log.with_extension("state")
}

/// Deja el trabajo como «empezando» antes de lanzarlo, así quien pregunte enseguida no ve el
/// resultado de una vez anterior.
pub fn begin_job(log: &Path) -> std::io::Result<()> {
    if let Some(dir) = log.parent() {
        std::fs::create_dir_all(dir)?;
    }
    std::fs::write(log, "")?;
    std::fs::write(state_path(log), "starting\n")
}

/// Cómo va el trabajo `job` del paquete `name`.
pub fn job_status(job: Job, name: &str) -> JobStatus {
    let log = job_log_path(job, name);
    status_from(job, name, &log)
}

fn status_from(job: Job, name: &str, log: &Path) -> JobStatus {
    let raw_state = std::fs::read_to_string(state_path(log)).unwrap_or_default();
    let text = std::fs::read_to_string(log).unwrap_or_default();
    let mut words = raw_state.split_whitespace();
    let state = match words.next() {
        None => JobState::None,
        Some("done") => JobState::Done,
        Some("failed") => JobState::Failed,
        Some("cancelled") => JobState::Cancelled,
        // Corriendo, si el proceso sigue vivo (si lo mataron, falló).
        Some("running") => match words.next() {
            Some(pid) if Path::new("/proc").join(pid).exists() => JobState::Running,
            _ => JobState::Failed,
        },
        // Recién lanzado: el script todavía no anotó su proceso. Si pasa mucho, no arrancó.
        Some(_) => {
            let fresh = std::fs::metadata(state_path(log))
                .and_then(|m| m.modified())
                .ok()
                .and_then(|t| t.elapsed().ok())
                .is_some_and(|age| age < Duration::from_secs(30));
            if fresh {
                JobState::Running
            } else {
                JobState::Failed
            }
        }
    };
    let progress = if state == JobState::Done { 100 } else { estimate_progress(&text) };
    JobStatus {
        name: name.to_string(),
        job,
        state,
        progress,
        lines: last_lines(&text, 6),
        log: log.to_path_buf(),
    }
}

/// Las últimas `count` líneas con algo escrito. De una línea que se reescribe con `\r` (las barras
/// de avance) queda lo último.
fn last_lines(text: &str, count: usize) -> Vec<String> {
    let lines: Vec<String> = text
        .lines()
        .map(|line| line.rsplit('\r').next().unwrap_or("").trim_end().to_string())
        .filter(|line| !line.trim().is_empty())
        .collect();
    lines[lines.len().saturating_sub(count)..].to_vec()
}

/// Cuánto avanzó, de 0 a 99, mirando la salida de pacman (que con `pkexec` sale en inglés: `pkexec`
/// limpia el idioma). Las etapas de pacman cuentan `(1/3) …`, `(2/3) …` y vuelven a empezar en cada
/// una (claves, integridad, archivos, conflictos, espacio, instalar, hooks); antes de eso se
/// descargan los paquetes. Con otra herramienta (yay, flatpak) avanza por la cantidad de líneas.
pub fn estimate_progress(text: &str) -> u8 {
    const STAGES: f64 = 7.0;
    let lines: Vec<&str> = text.lines().map(|l| l.rsplit('\r').next().unwrap_or("").trim()).collect();
    let written = lines.iter().filter(|l| !l.is_empty()).count();
    if written == 0 {
        return 0;
    }
    let mut stage = 0usize;
    let mut fraction = 0.0;
    let mut total_packages = 0usize;
    let mut downloaded = 0usize;
    for line in &lines {
        if let Some(rest) = line.strip_prefix("Packages (").or_else(|| line.strip_prefix("Package (")) {
            total_packages = rest.split(')').next().and_then(|n| n.trim().parse().ok()).unwrap_or(0);
        }
        if line.contains("downloading") {
            downloaded += 1;
        }
        if let Some((i, n)) = step(line) {
            if i == 1 || stage == 0 {
                stage += 1;
            }
            fraction = i as f64 / n.max(1) as f64;
        }
    }
    let by_stage = if stage > 0 {
        45.0 + 50.0 * (((stage - 1) as f64 + fraction) / STAGES).min(1.0)
    } else if total_packages > 0 {
        15.0 + 30.0 * (downloaded as f64 / total_packages as f64).min(1.0)
    } else {
        0.0
    };
    let by_lines = (5 + 2 * written).min(60) as f64;
    by_stage.max(by_lines).min(99.0) as u8
}

/// `(2/5) installing kitty` → `(2, 5)`.
fn step(line: &str) -> Option<(usize, usize)> {
    let inner = line.strip_prefix('(')?.split(')').next()?;
    let (i, n) = inner.split_once('/')?;
    Some((i.trim().parse().ok()?, n.trim().parse().ok()?))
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
    fn ranks_cachyos_then_official_repos_then_aur() {
        let pkg = |name: &str, repo: &str, description: &str| Package {
            name: name.into(),
            repo: repo.into(),
            version: "1".into(),
            description: description.into(),
            installed: false,
            source: if repo == "aur" { Source::Aur } else { Source::Repo },
        };
        // Salida real de `foo package search steam`: antes `steamdeck-dsp` (cachyos) quedaba
        // detrás de todo el AUR por tener el nombre más largo.
        let packages = vec![
            pkg("steamie", "aur", "x"),
            pkg("steam-tui", "aur", "x"),
            pkg("steamdeck-dsp", "aur", "x"),
            pkg("steam-devices", "multilib", "x"),
            pkg("steamdeck-dsp", "cachyos", "x"),
            pkg("steam", "multilib", "x"),
            pkg("steamfoo", "cachyos-v3", "x"),
            pkg("steamlink", "aur", "x"),
            // Solo en la descripción: va detrás aunque sea de CachyOS.
            pkg("zzz", "cachyos", "juegos de steam"),
        ];
        let ranked = rank("steam", packages);
        let order: Vec<_> = ranked.iter().map(|p| format!("{}@{}", p.name, p.repo)).collect();
        assert_eq!(
            order,
            [
                // Nombre exacto.
                "steam@multilib",
                // Empiezan con la palabra: CachyOS, después los repositorios, después el AUR.
                "steamfoo@cachyos-v3",
                "steamdeck-dsp@cachyos",
                "steam-devices@multilib",
                "steamie@aur",
                "steam-tui@aur",
                "steamlink@aur",
                "steamdeck-dsp@aur",
                // Solo la descripción.
                "zzz@cachyos",
            ]
        );
    }

    #[test]
    fn aur_helper_gets_the_terms_unescaped() {
        // Con `\-` `paru -Ssa` no encuentra nada: `android-studio` no aparecía en el lanzador.
        let tokens = vec!["android-studio".to_string(), "c++".to_string()];
        assert_eq!(helper_search_args(&tokens), ["-Ssa", "--", "android-studio", "c++"]);
        // `pacman -Ss`, en cambio, sí toma regex.
        assert_eq!(regex_escape("android-studio"), r"android\-studio");
    }

    #[test]
    fn a_cachyos_repo_is_recognized_by_its_name() {
        for repo in
            ["cachyos", "cachyos-v3", "cachyos-v4", "cachyos-core-v3", "cachyos-extra-znver4", "CachyOS"]
        {
            assert!(is_cachyos_repo(repo), "{repo}");
        }
        for repo in ["core", "extra", "multilib", "aur", "chaotic-aur", "foo", "mycachyos", "cachyosfoo"] {
            assert!(!is_cachyos_repo(repo), "{repo}");
        }
    }

    fn indexed(items: &[(&str, &str, &str)]) -> RepoIndex {
        let packages = items
            .iter()
            .map(|(name, repo, description)| Package {
                name: (*name).into(),
                repo: (*repo).into(),
                version: "1".into(),
                description: (*description).into(),
                installed: false,
                source: Source::Repo,
            })
            .collect();
        RepoIndex::from_packages(packages, PathBuf::from("/nonexistent"), vec![])
    }

    #[test]
    fn the_index_finds_what_pacman_ss_would_and_ranks_the_same() {
        let index = indexed(&[
            ("kitty", "extra", "A modern terminal emulator"),
            ("hyperkitty", "extra", "A web interface to access GNU Mailman v3 archives"),
            ("kitty-terminfo", "cachyos", "Terminfo for kitty"),
            ("alacritty", "extra", "Terminal emulator, GPU accelerated"),
            ("sin-relacion", "core", "otra cosa"),
        ]);
        assert_eq!(index.len(), 5);
        let names = |tokens: &[&str]| {
            let mut found: Vec<String> = index.search(tokens).into_iter().map(|p| p.name).collect();
            found.sort();
            found
        };
        // El nombre, la descripción y el medio de una palabra cuentan, sin distinguir mayúsculas.
        assert_eq!(names(&["KITTY"]), ["hyperkitty", "kitty", "kitty-terminfo"]);
        assert_eq!(names(&["terminal"]), ["alacritty", "kitty"]);
        // Todas las palabras tienen que estar (en el nombre o en la descripción).
        assert_eq!(names(&["kitty", "terminal"]), ["kitty"]);
        assert_eq!(names(&["kitty", "zzz"]), Vec::<String>::new());
        // Los acentos cuentan, como en `pacman -Ss`: `ótra` no encuentra «otra».
        assert_eq!(names(&["ótra"]), Vec::<String>::new());
        // Después del filtro, `rank` ordena igual que con la salida de `pacman -Ss`.
        let ranked: Vec<String> =
            rank("kitty", index.search(&["kitty"])).into_iter().map(|p| p.name).collect();
        assert_eq!(ranked, ["kitty", "kitty-terminfo", "hyperkitty"]);
    }

    #[test]
    fn a_search_through_the_index_does_not_run_pacman() {
        let index = indexed(&[("kitty", "extra", "terminal"), ("firefox", "extra", "browser")]);
        let options = SearchOptions { aur: false, flatpak: false, min_chars: 2 };
        // Un `pacman` de mentira que anota cómo lo llamaron.
        let (path, calls) = fake_bin("index-only", &["pacman"]);
        let found = search_with_index("kitty", 10, std::slice::from_ref(&path), &options, Some(&index));
        assert_eq!(names(&found.packages), ["kitty"]);
        assert!(found.notes.is_empty());
        // No se lanzó `pacman`: no quedó ninguna llamada anotada.
        assert!(std::fs::read_to_string(&calls).unwrap_or_default().is_empty());
        // Sin índice sí lo lanza (con `-Ss`), así que el control anda.
        let _ = search_with_index("kitty", 10, &[path], &options, None);
        assert!(std::fs::read_to_string(&calls).unwrap_or_default().contains("-Ss"));
    }

    /// Contra el `pacman` y las bases reales de esta máquina: lo que da el índice, ordenado con
    /// `rank`, es igual a la salida de `pacman -Ss`, ordenada con `rank`. Se corre con
    /// `cargo test -p foo-apps -- --ignored` (necesita Arch o derivadas).
    #[test]
    #[ignore = "necesita pacman y sus bases reales"]
    fn the_index_gives_the_same_results_as_pacman_ss_on_this_machine() {
        let path: Vec<PathBuf> = std::env::split_paths(&std::env::var_os("PATH").unwrap()).collect();
        let index = RepoIndex::build(&path).expect("pacman y sus bases");
        assert!(index.len() > 100);
        let queries = [
            "steam",
            "firefox",
            "kitty",
            "vlc",
            "gimp",
            "telegram",
            "neovim",
            "python-numpy",
            "lib32 gcc",
            "terminal emulator",
            "c++",
            "gtk4.0",
            "ab",
            "lib",
            "android",
            "ñu",
        ];
        for query in queries {
            let tokens: Vec<&str> = query.split_whitespace().collect();
            let mut argv = vec!["-Ss".to_string()];
            argv.extend(tokens.iter().map(|t| regex_escape(t)));
            let from_pacman =
                rank(query, parse_listing(&capture(&path, "pacman", &argv, INDEX_TIMEOUT).unwrap()));
            let from_index = rank(query, index.search(&tokens));
            let key = |packages: &[Package]| -> Vec<String> {
                packages.iter().map(|p| format!("{}/{}", p.repo, p.name)).collect()
            };
            assert_eq!(key(&from_index), key(&from_pacman), "{query}");
        }
    }

    #[test]
    fn the_stamp_changes_with_the_databases_and_an_empty_folder_is_not_indexed() {
        use std::time::Duration;
        let root = std::env::temp_dir().join(format!("foo-index-test-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        // Sin `local` ni `sync` no hay con qué armar el índice.
        std::fs::create_dir_all(&root).unwrap();
        assert!(!stamp_is_usable(&db_stamp(&root)));
        assert!(RepoIndex::build_in(&root, &[]).is_none());

        std::fs::create_dir_all(root.join("local")).unwrap();
        std::fs::create_dir_all(root.join("sync")).unwrap();
        std::fs::write(root.join("sync/extra.db"), "x").unwrap();
        std::fs::write(root.join("sync/readme.txt"), "x").unwrap();
        let before = db_stamp(&root);
        assert!(stamp_is_usable(&before));
        // Solo las `.db` entran en la marca (más `local`).
        assert_eq!(before.len(), 2);

        let index = RepoIndex::from_packages(vec![], root.clone(), before.clone());
        assert!(index.is_current());
        assert!(index.is_empty());

        // Instalar o quitar un paquete cambia la carpeta `local`; `pacman -Sy`, la `.db`.
        let later = SystemTime::now() + Duration::from_secs(60);
        std::fs::File::open(root.join("local")).unwrap().set_modified(later).unwrap();
        assert!(!index.is_current());

        let index = RepoIndex::from_packages(vec![], root.clone(), db_stamp(&root));
        assert!(index.is_current());
        std::fs::OpenOptions::new()
            .write(true)
            .open(root.join("sync/extra.db"))
            .unwrap()
            .set_modified(later)
            .unwrap();
        assert!(!index.is_current());
        let _ = std::fs::remove_dir_all(&root);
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
    fn aur_install_with_the_broker_asks_pkexec_once_and_runs_yay_with_foo_as_sudo() {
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
        assert!(
            short.packages.is_empty() && short.notes[0].contains("al menos 2 letras"),
            "{:?}",
            short.notes
        );
        let missing = search("kitty", 10, &path);
        assert!(missing.packages.is_empty() && missing.notes[0].contains("gestor de paquetes"));
        // `launcher.packages.min_chars`.
        let options = SearchOptions { min_chars: 4, ..SearchOptions::default() };
        assert!(search_with("kit", 10, &path, &options).notes[0].contains("al menos 4 letras"));
        let one = SearchOptions { min_chars: 1, ..SearchOptions::default() };
        assert!(search_with("k", 10, &path, &one).notes[0].contains("gestor de paquetes"));
    }

    #[test]
    fn the_aur_and_flatpak_can_be_left_out() {
        foo_i18n::set_language("es");
        let (dir, calls) = fake_bin("opts", &["pacman", "yay", "flatpak"]);
        let path = vec![dir];
        let none = SearchOptions { aur: false, flatpak: false, min_chars: 2 };
        let found = search_with("kitty", 10, &path, &none);
        let called = std::fs::read_to_string(&calls).unwrap_or_default();
        assert!(called.contains("pacman -Ss"), "{called}");
        assert!(!called.contains("yay") && !called.contains("flatpak"), "{called}");
        // Sin el AUR pedido no se avisa que falta yay.
        assert!(found.notes.iter().all(|n| !n.contains("AUR")), "{:?}", found.notes);
    }

    #[test]
    fn background_jobs_leave_their_state_and_the_command_first() {
        foo_i18n::set_language("es");
        let (dir, calls) = fake_bin("state", &["pkexec", "pacman", "busctl"]);
        let log = dir.join("install-kitty.log");
        let run = |script: &str, fail: &str| {
            Command::new("/bin/sh")
                .args(["-c", script])
                .env("PATH", &dir)
                .env("FAKE_FAIL", fail)
                .stdin(Stdio::null())
                .status()
                .unwrap()
        };
        let script = install_background_script("kitty", Origin::Native(Manager::Pacman), &log, None);
        assert!(run(&script, "").success());
        let status = status_from(Job::Install, "kitty", &log);
        assert_eq!(status.state, JobState::Done);
        assert_eq!(status.progress, 100);
        assert_eq!(status.lines[0], "$ pkexec pacman -S --needed --noconfirm -- kitty");
        assert!(!run(&script, "1").success());
        assert_eq!(status_from(Job::Install, "kitty", &log).state, JobState::Failed);
        // Quitar: con pkexec y sin preguntar, y avisa con sus propios textos.
        let remove_log = dir.join("remove-kitty.log");
        let remove = remove_background_script("kitty", Origin::Native(Manager::Pacman), &remove_log);
        assert!(run(&remove, "").success());
        let called = std::fs::read_to_string(&calls).unwrap();
        assert!(called.contains("pkexec pacman -R --noconfirm -- kitty"), "{called}");
        assert!(called.contains("kitty quitado"), "{called}");
        assert_eq!(status_from(Job::Remove, "kitty", &remove_log).state, JobState::Done);
        assert!(remove_background_script("org.x.Y", Origin::Flatpak, &remove_log)
            .contains("flatpak uninstall -y --"));
        // Recién lanzado (antes de que el script anote su proceso) cuenta como corriendo.
        begin_job(&log).unwrap();
        let fresh = status_from(Job::Install, "kitty", &log);
        assert_eq!((fresh.state, fresh.progress, fresh.lines.len()), (JobState::Running, 0, 0));
        // Si el proceso anotado ya no existe, falló.
        std::fs::write(state_path(&log), "running 999999999\n").unwrap();
        assert_eq!(status_from(Job::Install, "kitty", &log).state, JobState::Failed);
        // Sin nada anotado no hay trabajo.
        assert_eq!(status_from(Job::Install, "x", &dir.join("nada.log")).state, JobState::None);
        assert!(job_log_path(Job::Remove, "kitty").ends_with("remove-kitty.log"));
    }

    #[test]
    fn progress_follows_the_pacman_stages() {
        assert_eq!(estimate_progress(""), 0);
        let start = "$ pkexec pacman -S --needed --noconfirm -- kitty\nresolving dependencies...\n";
        let early = estimate_progress(start);
        assert!(early > 0 && early < 20, "{early}");
        let download = format!("{start}looking for conflicting packages...\n\nPackages (2) a-1  b-1\n\n:: Retrieving packages...\n a-1 downloading...\n");
        let mid = estimate_progress(&download);
        assert!(mid > early && mid < 45, "{mid}");
        let installing = format!("{download} b-1 downloading...\n(1/2) checking keys in keyring\n(2/2) checking keys in keyring\n(1/2) checking package integrity\n(2/2) checking package integrity\n(1/2) loading package files\n(1/2) checking for file conflicts\n(1/2) checking available disk space\n(1/2) installing a\n(2/2) installing b\n");
        let late = estimate_progress(&installing);
        assert!(late > mid && late < 100, "{late}");
        // Una barra que se reescribe con \r cuenta como una línea, con lo último.
        assert_eq!(last_lines("uno\r dos\n\ntres\n", 5), [" dos", "tres"]);
    }
}
