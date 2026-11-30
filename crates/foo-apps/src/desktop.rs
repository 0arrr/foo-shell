//! Lectura de las entradas `.desktop` según la Desktop Entry Specification.

use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

/// Una aplicación del menú.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct App {
    /// Identificador del archivo (`org.mozilla.firefox.desktop`).
    pub id: String,
    pub name: String,
    pub generic_name: Option<String>,
    pub comment: Option<String>,
    /// Nombre de ícono del tema, o una ruta absoluta.
    pub icon: Option<String>,
    /// Línea `Exec=` tal como está en el archivo.
    pub exec: String,
    /// Hay que correrla dentro de un terminal.
    pub terminal: bool,
    #[serde(skip)]
    pub keywords: Vec<String>,
    #[serde(skip)]
    pub working_dir: Option<String>,
    #[serde(skip)]
    pub file: Option<PathBuf>,
}

/// De dónde se leen las aplicaciones y cómo se filtran.
#[derive(Debug, Clone, Default)]
pub struct Sources {
    /// Carpetas `applications`, de mayor a menor prioridad.
    pub dirs: Vec<PathBuf>,
    /// Variantes del idioma, de la más a la menos específica (`es_AR`, `es`).
    pub locales: Vec<String>,
    /// Escritorios actuales (`XDG_CURRENT_DESKTOP`), para `OnlyShowIn` y `NotShowIn`.
    pub desktops: Vec<String>,
    /// Carpetas del `PATH`, para `TryExec`.
    pub path: Vec<PathBuf>,
}

impl Sources {
    pub fn from_env() -> Self {
        let home = std::env::var_os("HOME").map(PathBuf::from).unwrap_or_default();
        let data_home = std::env::var_os("XDG_DATA_HOME")
            .map(PathBuf::from)
            .filter(|p| !p.as_os_str().is_empty())
            .unwrap_or_else(|| home.join(".local/share"));
        let data_dirs = std::env::var("XDG_DATA_DIRS")
            .ok()
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| "/usr/local/share:/usr/share".into());

        let mut bases = vec![data_home];
        bases.extend(data_dirs.split(':').filter(|s| !s.is_empty()).map(PathBuf::from));
        // Flatpak exporta sus aplicaciones acá; normalmente ya están en XDG_DATA_DIRS.
        for extra in
            [home.join(".local/share/flatpak/exports/share"), PathBuf::from("/var/lib/flatpak/exports/share")]
        {
            if !bases.contains(&extra) {
                bases.push(extra);
            }
        }

        Self {
            dirs: bases.into_iter().map(|b| b.join("applications")).collect(),
            locales: locale_candidates(
                &["LANGUAGE", "LC_ALL", "LC_MESSAGES", "LANG"]
                    .iter()
                    .filter_map(|v| std::env::var(v).ok())
                    .find(|v| !v.is_empty())
                    .unwrap_or_default(),
            ),
            desktops: std::env::var("XDG_CURRENT_DESKTOP")
                .unwrap_or_default()
                .split(':')
                .filter(|s| !s.is_empty())
                .map(str::to_string)
                .collect(),
            path: std::env::var_os("PATH").map(|p| std::env::split_paths(&p).collect()).unwrap_or_default(),
        }
    }
}

/// Variantes de un idioma en el orden de la especificación: `es_AR.UTF-8@euro` da
/// `es_AR@euro`, `es_AR`, `es@euro` y `es`. Con varios idiomas separados por `:` (`LANGUAGE`)
/// se concatenan en orden. `C` y `POSIX` no dan ninguna.
pub fn locale_candidates(value: &str) -> Vec<String> {
    let mut out = Vec::new();
    for lang in value.split(':').filter(|s| !s.is_empty()) {
        let (rest, modifier) = match lang.split_once('@') {
            Some((r, m)) => (r, Some(m)),
            None => (lang, None),
        };
        let rest = rest.split_once('.').map_or(rest, |(r, _)| r);
        if rest == "C" || rest == "POSIX" {
            continue;
        }
        let (language, country) = match rest.split_once('_') {
            Some((l, c)) => (l, Some(c)),
            None => (rest, None),
        };
        let mut push = |s: String| {
            if !out.contains(&s) {
                out.push(s);
            }
        };
        if let (Some(c), Some(m)) = (country, modifier) {
            push(format!("{language}_{c}@{m}"));
        }
        if let Some(c) = country {
            push(format!("{language}_{c}"));
        }
        if let Some(m) = modifier {
            push(format!("{language}@{m}"));
        }
        push(language.to_string());
    }
    out
}

/// Carga todas las aplicaciones visibles, ordenadas por nombre. Un archivo de una carpeta de
/// mayor prioridad tapa al del mismo identificador de una de menor prioridad.
pub fn load(sources: &Sources) -> Vec<App> {
    let mut seen = HashSet::new();
    let mut apps = Vec::new();
    for dir in &sources.dirs {
        let mut files = Vec::new();
        walk(dir, "", &mut files);
        files.sort();
        for (id, path) in files {
            if !seen.insert(id.clone()) {
                continue;
            }
            if let Some(app) =
                fs::read_to_string(&path).ok().and_then(|t| parse(&id, &t, sources, Some(path)))
            {
                apps.push(app);
            }
        }
    }
    apps.sort_by_key(|a| a.name.to_lowercase());
    apps
}

/// Marca de cambio de las carpetas: sirve para saber si hay que volver a cargar. Suma las
/// fechas de modificación de cada carpeta de `applications` y de sus subcarpetas.
pub fn fingerprint(sources: &Sources) -> u64 {
    fn visit(dir: &Path, acc: &mut u64) {
        let Ok(meta) = fs::metadata(dir) else { return };
        if let Some(time) = meta.modified().ok().and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok()) {
            *acc = acc.wrapping_mul(31).wrapping_add(time.as_nanos() as u64);
        }
        if let Ok(entries) = fs::read_dir(dir) {
            let mut subdirs: Vec<_> = entries.flatten().map(|e| e.path()).filter(|p| p.is_dir()).collect();
            subdirs.sort();
            for sub in subdirs {
                visit(&sub, acc);
            }
        }
    }
    let mut acc = 0u64;
    for dir in &sources.dirs {
        visit(dir, &mut acc);
    }
    acc
}

/// Lista los `.desktop` de `dir` (con subcarpetas: `a/b.desktop` es `a-b.desktop`).
fn walk(dir: &Path, prefix: &str, out: &mut Vec<(String, PathBuf)>) {
    let Ok(entries) = fs::read_dir(dir) else { return };
    for entry in entries.flatten() {
        let path = entry.path();
        let name = entry.file_name().to_string_lossy().to_string();
        if path.is_dir() {
            walk(&path, &format!("{prefix}{name}-"), out);
        } else if name.ends_with(".desktop") {
            out.push((format!("{prefix}{name}"), path));
        }
    }
}

/// Interpreta un `.desktop`. `None` si no es una aplicación que se deba mostrar.
pub fn parse(id: &str, text: &str, sources: &Sources, file: Option<PathBuf>) -> Option<App> {
    let mut in_entry = false;
    let mut entries: Vec<(String, String)> = Vec::new();
    for line in text.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        if line.starts_with('[') {
            in_entry = line == "[Desktop Entry]";
            continue;
        }
        if in_entry {
            if let Some((key, value)) = line.split_once('=') {
                entries.push((key.trim().to_string(), value.trim().to_string()));
            }
        }
    }

    let raw = |key: &str| entries.iter().find(|(k, _)| k == key).map(|(_, v)| v.as_str());
    // Con idioma: `Name[es_AR]`, `Name[es]`... y si no hay, `Name`.
    let localized = |key: &str| {
        sources
            .locales
            .iter()
            .find_map(|l| raw(&format!("{key}[{l}]")))
            .or_else(|| raw(key))
            .map(unescape)
            .filter(|s| !s.is_empty())
    };
    let boolean = |key: &str| raw(key) == Some("true");

    if raw("Type") != Some("Application") || boolean("Hidden") || boolean("NoDisplay") {
        return None;
    }
    let list = |key: &str| raw(key).map(split_list).unwrap_or_default();
    let only = list("OnlyShowIn");
    let not = list("NotShowIn");
    if !only.is_empty() && !only.iter().any(|d| sources.desktops.contains(d)) {
        return None;
    }
    if not.iter().any(|d| sources.desktops.contains(d)) {
        return None;
    }
    if let Some(try_exec) = raw("TryExec").map(unescape) {
        if !try_exec.is_empty() && !is_executable(&try_exec, &sources.path) {
            return None;
        }
    }

    let exec = raw("Exec").map(unescape).filter(|e| !e.trim().is_empty())?;
    let keywords = localized("Keywords").map(|k| split_list(&k)).unwrap_or_default();
    Some(App {
        id: id.to_string(),
        name: localized("Name")?,
        generic_name: localized("GenericName"),
        comment: localized("Comment"),
        icon: raw("Icon").map(unescape).filter(|s| !s.is_empty()),
        exec,
        terminal: boolean("Terminal"),
        keywords,
        working_dir: raw("Path").map(unescape).filter(|s| !s.is_empty()),
        file,
    })
}

/// Secuencias de escape de los valores de texto: `\s` espacio, `\n`, `\t`, `\r` y `\\`.
pub fn unescape(value: &str) -> String {
    let mut out = String::with_capacity(value.len());
    let mut chars = value.chars();
    while let Some(c) = chars.next() {
        if c != '\\' {
            out.push(c);
            continue;
        }
        match chars.next() {
            Some('s') => out.push(' '),
            Some('n') => out.push('\n'),
            Some('t') => out.push('\t'),
            Some('r') => out.push('\r'),
            Some('\\') => out.push('\\'),
            Some(other) => {
                out.push('\\');
                out.push(other);
            }
            None => out.push('\\'),
        }
    }
    out
}

/// Parte una lista separada por `;`. Un `\;` es un punto y coma de verdad.
pub fn split_list(value: &str) -> Vec<String> {
    let mut items = vec![String::new()];
    let mut chars = value.chars().peekable();
    while let Some(c) = chars.next() {
        match c {
            '\\' if chars.peek() == Some(&';') => {
                chars.next();
                items.last_mut().expect("siempre hay un elemento").push(';');
            }
            '\\' => {
                items.last_mut().expect("siempre hay un elemento").push('\\');
                if let Some(next) = chars.next() {
                    items.last_mut().expect("siempre hay un elemento").push(next);
                }
            }
            ';' => items.push(String::new()),
            _ => items.last_mut().expect("siempre hay un elemento").push(c),
        }
    }
    items.into_iter().map(|s| unescape(&s)).filter(|s| !s.is_empty()).collect()
}

fn is_executable(command: &str, path: &[PathBuf]) -> bool {
    use std::os::unix::fs::PermissionsExt;
    let ok = |p: &Path| fs::metadata(p).is_ok_and(|m| m.is_file() && m.permissions().mode() & 0o111 != 0);
    if command.contains('/') {
        ok(Path::new(command))
    } else {
        path.iter().any(|dir| ok(&dir.join(command)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sources() -> Sources {
        Sources {
            dirs: vec![],
            locales: locale_candidates("es_AR.UTF-8"),
            desktops: vec!["niri".into()],
            path: vec![PathBuf::from("/usr/bin"), PathBuf::from("/bin")],
        }
    }

    const FIREFOX: &str = "[Desktop Entry]\n\
        Version=1.0\n\
        Type=Application\n\
        Name=Firefox\n\
        Name[es]=Firefox (navegador)\n\
        GenericName=Web Browser\n\
        GenericName[es]=Navegador web\n\
        Comment=Browse the Web\n\
        Keywords=internet;www;browser;\n\
        Keywords[es]=internet;web;navegador;\n\
        Exec=firefox %u\n\
        Icon=firefox\n\
        Terminal=false\n\
        \n\
        [Desktop Action new-window]\n\
        Name=New Window\n\
        Exec=firefox --new-window\n";

    #[test]
    fn locale_order_follows_the_spec() {
        assert_eq!(locale_candidates("es_AR.UTF-8"), ["es_AR", "es"]);
        assert_eq!(locale_candidates("sr_YU@Latn"), ["sr_YU@Latn", "sr_YU", "sr@Latn", "sr"]);
        assert_eq!(locale_candidates("es_AR:en_US"), ["es_AR", "es", "en_US", "en"]);
        assert!(locale_candidates("C").is_empty());
        assert!(locale_candidates("POSIX").is_empty());
        assert!(locale_candidates("").is_empty());
    }

    #[test]
    fn parses_an_application_with_the_localized_fields() {
        let app = parse("firefox.desktop", FIREFOX, &sources(), None).unwrap();
        assert_eq!(app.name, "Firefox (navegador)");
        assert_eq!(app.generic_name.as_deref(), Some("Navegador web"));
        assert_eq!(app.comment.as_deref(), Some("Browse the Web"));
        assert_eq!(app.keywords, ["internet", "web", "navegador"]);
        assert_eq!(
            (app.exec.as_str(), app.icon.as_deref(), app.terminal),
            ("firefox %u", Some("firefox"), false)
        );
        // Sin idioma se usan los valores base, y no se mezclan los de las acciones.
        let en = parse("firefox.desktop", FIREFOX, &Sources { locales: vec![], ..sources() }, None).unwrap();
        assert_eq!(en.name, "Firefox");
        assert_eq!(en.keywords, ["internet", "www", "browser"]);
    }

    #[test]
    fn hides_what_should_not_be_shown() {
        let base = |extra: &str| format!("[Desktop Entry]\nType=Application\nName=X\nExec=x\n{extra}\n");
        let s = sources();
        assert!(parse("x.desktop", &base(""), &s, None).is_some());
        assert!(parse("x.desktop", &base("NoDisplay=true"), &s, None).is_none());
        assert!(parse("x.desktop", &base("Hidden=true"), &s, None).is_none());
        // Otro escritorio.
        assert!(parse("x.desktop", &base("OnlyShowIn=GNOME;KDE;"), &s, None).is_none());
        assert!(parse("x.desktop", &base("OnlyShowIn=GNOME;niri;"), &s, None).is_some());
        assert!(parse("x.desktop", &base("NotShowIn=niri;"), &s, None).is_none());
        // TryExec que no existe.
        assert!(parse("x.desktop", &base("TryExec=/no/existe/nunca"), &s, None).is_none());
        assert!(parse("x.desktop", &base("TryExec=sh"), &s, None).is_some());
        // No es una aplicación, o le falta el nombre o el comando.
        assert!(parse("x.desktop", "[Desktop Entry]\nType=Link\nName=X\nURL=http://x\n", &s, None).is_none());
        assert!(parse("x.desktop", "[Desktop Entry]\nType=Application\nName=X\n", &s, None).is_none());
        assert!(parse("x.desktop", "[Desktop Entry]\nType=Application\nExec=x\n", &s, None).is_none());
    }

    #[test]
    fn unescapes_values_and_lists() {
        assert_eq!(unescape(r"a\sb\\c\n"), "a b\\c\n");
        assert_eq!(split_list(r"uno;dos\;tres;;cuatro;"), ["uno", "dos;tres", "cuatro"]);
        assert!(split_list("").is_empty());
    }

    #[test]
    fn loads_from_directories_with_priority_and_subfolders() {
        let root = std::env::temp_dir().join(format!("foo-apps-test-{}-carga", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        let (user, system) = (root.join("user"), root.join("system"));
        fs::create_dir_all(system.join("sub")).unwrap();
        fs::create_dir_all(&user).unwrap();
        let entry = |name: &str, extra: &str| {
            format!("[Desktop Entry]\nType=Application\nName={name}\nExec=x\n{extra}\n")
        };
        fs::write(system.join("zeta.desktop"), entry("Zeta", "")).unwrap();
        fs::write(system.join("editor.desktop"), entry("Editor del sistema", "")).unwrap();
        fs::write(system.join("oculta.desktop"), entry("Oculta del sistema", "")).unwrap();
        fs::write(system.join("sub/visor.desktop"), entry("Visor", "")).unwrap();
        fs::write(system.join("README"), "no soy un desktop").unwrap();
        // El usuario cambia una, y esconde otra con Hidden (que no debe reaparecer desde el sistema).
        fs::write(user.join("editor.desktop"), entry("Mi editor", "")).unwrap();
        fs::write(user.join("oculta.desktop"), entry("Oculta", "Hidden=true")).unwrap();

        let s = Sources { dirs: vec![user, system], ..sources() };
        let names: Vec<_> = load(&s).into_iter().map(|a| (a.id, a.name)).collect();
        assert_eq!(
            names,
            [
                ("editor.desktop".to_string(), "Mi editor".to_string()),
                ("sub-visor.desktop".to_string(), "Visor".to_string()),
                ("zeta.desktop".to_string(), "Zeta".to_string()),
            ]
        );
        // La marca cambia cuando cambia una carpeta.
        let before = fingerprint(&s);
        std::thread::sleep(std::time::Duration::from_millis(20));
        fs::write(s.dirs[0].join("nueva.desktop"), entry("Nueva", "")).unwrap();
        assert_ne!(fingerprint(&s), before);
    }
}
