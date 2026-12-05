//! El catálogo de programas del instalador: los grupos de `catalog/apps.conf` (heredado de
//! foo-installer) ya parseados, con qué viene marcado y qué paquetes instala cada opción.
//!
//! El archivo es la fuente de verdad (una línea por programa, `clave|nombre|estado|nota|paquetes`) y se
//! embebe en el binario: el instalador no lo busca en disco. `auto:TAG` marca la opción si el equipo
//! tiene ese hardware (ver [`detect`]).

use std::sync::OnceLock;

/// El catálogo de programas (ver el comentario del archivo para el formato).
pub const APPS: &str = include_str!("../catalog/apps.conf");

/// El `/etc/pacman.conf` de CachyOS, para cuando el live no trae el repositorio `[cachyos]` configurado.
pub const PACMAN_CONF: &str = include_str!("../catalog/pacman.conf");

/// Los paquetes base y los servicios del sistema (`packages.conf`, heredado de foo-installer).
pub const PACKAGES_CONF: &str = include_str!("../catalog/packages.conf");

/// Lo que sale de `packages.conf`: los paquetes que van siempre y los servicios a habilitar.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Packages {
    pub packages: Vec<String>,
    /// Servicios del sistema (`systemctl enable`).
    pub services: Vec<String>,
    /// Servicios de usuario para todos (`systemctl --global enable`).
    pub user_services: Vec<String>,
}

/// Lee un array de bash (`NOMBRE=( ... )`) de a un elemento por línea, sin los comentarios `#`.
fn bash_list(text: &str, name: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut inside = false;
    let start = format!("{name}=(");
    for line in text.lines() {
        let code = line.split('#').next().unwrap_or("").trim();
        if !inside {
            if let Some(rest) = code.strip_prefix(&start) {
                inside = true;
                let rest = rest.trim();
                if let Some(rest) = rest.strip_suffix(')') {
                    out.extend(rest.split_whitespace().map(String::from));
                    return out;
                }
                out.extend(rest.split_whitespace().map(String::from));
            }
            continue;
        }
        if let Some(rest) = code.strip_suffix(')') {
            out.extend(rest.split_whitespace().map(String::from));
            return out;
        }
        out.extend(code.split_whitespace().map(String::from));
    }
    out
}

/// Parsea `packages.conf`.
pub fn parse_packages(text: &str) -> Packages {
    Packages {
        packages: bash_list(text, "PACKAGES"),
        services: bash_list(text, "SERVICES"),
        user_services: bash_list(text, "USER_SERVICES"),
    }
}

/// Lo de `packages.conf`, leído una sola vez.
pub fn packages() -> &'static Packages {
    static PACKAGES: OnceLock<Packages> = OnceLock::new();
    PACKAGES.get_or_init(|| parse_packages(PACKAGES_CONF))
}

/// Si una opción viene marcada de entrada.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum State {
    On,
    Off,
    /// Marcada si el equipo tiene alguno de estos hardware (`gpu-amd`, `cpu-intel`…).
    Auto(Vec<String>),
}

/// Una opción del catálogo.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entry {
    /// Id corto (`firefox`, `amd-gpu`): también es el paquete si no se indica otro.
    pub key: String,
    /// El nombre que se ve (`Firefox`, `AMD Radeon`).
    pub label: String,
    pub state: State,
    /// La nota corta (vacía si no hay).
    pub note: String,
    /// Qué instala: paquetes de pacman, `aur:nombre`, `gh:OWNER/REPO`; vacío si no instala nada (`-`).
    pub packages: Vec<String>,
}

/// Un grupo de opciones (una pantalla del asistente).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Group {
    pub key: String,
    /// El título y la ayuda, sin traducir: el asistente los pide con la clave `installer-catalog-<key>`
    /// y `installer-catalog-<key>-help`. Se guardan para poder mostrarlos tal cual si faltan.
    pub title: String,
    pub help: String,
    /// Una sola opción (menú) en vez de casillas.
    pub single: bool,
    pub entries: Vec<Entry>,
}

/// Saca las comillas de un valor de bash (`"texto"` → `texto`).
fn unquote(value: &str) -> String {
    let value = value.trim();
    let value = value.strip_suffix(',').unwrap_or(value);
    value.strip_prefix('"').and_then(|v| v.strip_suffix('"')).unwrap_or(value).to_string()
}

/// Parsea el estado: `on`, `off` o `auto:TAG,TAG`.
fn parse_state(text: &str) -> State {
    match text.strip_prefix("auto:") {
        Some(tags) => {
            State::Auto(tags.split(',').map(|t| t.trim().to_string()).filter(|t| !t.is_empty()).collect())
        }
        None if text == "on" => State::On,
        _ => State::Off,
    }
}

/// Parsea una entrada `"clave|nombre|estado|nota|paquetes"` (nota y paquetes son opcionales).
fn parse_entry(line: &str) -> Option<Entry> {
    let line = line.trim();
    if !line.starts_with('"') {
        return None;
    }
    let body = unquote(line);
    let parts: Vec<&str> = body.split('|').collect();
    if parts.len() < 3 || parts[0].is_empty() {
        return None;
    }
    let key = parts[0].trim().to_string();
    let packages = match parts.get(4).map(|p| p.trim()).filter(|p| !p.is_empty()) {
        None => vec![key.clone()],
        // `-`: no instala nada (por ejemplo, «Ninguno» del helper del AUR).
        Some("-") => Vec::new(),
        Some(list) => list.split_whitespace().map(String::from).collect(),
    };
    Some(Entry {
        key,
        label: parts[1].trim().to_string(),
        state: parse_state(parts[2].trim()),
        note: parts.get(3).map(|n| n.trim().to_string()).unwrap_or_default(),
        packages,
    })
}

/// Parsea el catálogo. Los grupos salen en el orden de `OPTIONAL_GROUPS`.
pub fn parse(text: &str) -> Vec<Group> {
    use std::collections::HashMap;
    let mut order: Vec<String> = Vec::new();
    let mut titles: HashMap<String, String> = HashMap::new();
    let mut helps: HashMap<String, String> = HashMap::new();
    let mut singles: HashMap<String, bool> = HashMap::new();
    let mut entries: HashMap<String, Vec<Entry>> = HashMap::new();

    let mut lines = text.lines().map(str::trim);
    while let Some(line) = lines.next() {
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        if let Some(rest) = line.strip_prefix("OPTIONAL_GROUPS=(") {
            let rest = rest.trim_end_matches(')');
            order.extend(rest.split_whitespace().map(String::from));
            continue;
        }
        if let Some(rest) = line.strip_prefix("GROUP_TITLE_") {
            if let Some((key, value)) = rest.split_once('=') {
                titles.insert(key.to_string(), unquote(value));
            }
            continue;
        }
        if let Some(rest) = line.strip_prefix("GROUP_HELP_") {
            if let Some((key, value)) = rest.split_once('=') {
                helps.insert(key.to_string(), unquote(value));
            }
            continue;
        }
        if let Some(rest) = line.strip_prefix("GROUP_TYPE_") {
            if let Some((key, value)) = rest.split_once('=') {
                singles.insert(key.to_string(), value.trim() == "single");
            }
            continue;
        }
        if let Some(rest) = line.strip_prefix("GROUP_") {
            let Some((key, _)) = rest.split_once('=') else { continue };
            // El contenido del array: las líneas entre `(` y `)`.
            let mut items = Vec::new();
            for inner in lines.by_ref() {
                if inner.starts_with(')') {
                    break;
                }
                if let Some(entry) = parse_entry(inner) {
                    items.push(entry);
                }
            }
            entries.insert(key.to_string(), items);
        }
    }

    order
        .into_iter()
        .filter_map(|key| {
            let items = entries.remove(&key)?;
            if items.is_empty() {
                return None;
            }
            Some(Group {
                title: titles.remove(&key).unwrap_or_else(|| key.clone()),
                help: helps.remove(&key).unwrap_or_default(),
                single: singles.remove(&key).unwrap_or(false),
                key,
                entries: items,
            })
        })
        .collect()
}

/// El catálogo del binario, parseado una sola vez.
pub fn groups() -> &'static [Group] {
    static GROUPS: OnceLock<Vec<Group>> = OnceLock::new();
    GROUPS.get_or_init(|| parse(APPS))
}

/// Si la opción viene marcada: sí, no, o si el equipo tiene el hardware que pide.
pub fn is_checked(entry: &Entry, detected: &[String]) -> bool {
    match &entry.state {
        State::On => true,
        State::Off => false,
        State::Auto(tags) => tags.iter().any(|tag| detected.iter().any(|d| d == tag)),
    }
}

/// Los tags del hardware de este equipo (`cpu-amd`, `gpu-nvidia`, `net-intel`…), para `auto:`.
pub fn detect() -> Vec<String> {
    let mut tags = Vec::new();
    let cpuinfo = std::fs::read_to_string("/proc/cpuinfo").unwrap_or_default();
    if cpuinfo.contains("AuthenticAMD") {
        tags.push("cpu-amd".to_string());
    }
    if cpuinfo.contains("GenuineIntel") {
        tags.push("cpu-intel".to_string());
    }
    let Ok(out) = std::process::Command::new("lspci").arg("-nn").output() else {
        return tags;
    };
    let pci = String::from_utf8_lossy(&out.stdout);
    // `[0300]: ... [1002:...]` → gpu-amd; `[0200]` → red. Ver `hw_match` de foo-installer.
    for (class, tag) in [("0300", "gpu"), ("0302", "gpu"), ("0380", "gpu"), ("0200", "net"), ("0280", "net")]
    {
        for (vendor, name) in [
            ("1002", "amd"),
            ("8086", "intel"),
            ("10de", "nvidia"),
            ("14c3", "mediatek"),
            ("10ec", "realtek"),
            ("168c", "atheros"),
            ("17cb", "atheros"),
            ("14e4", "broadcom"),
        ] {
            let needle = format!("[{class}]:");
            if pci.lines().any(|l| l.contains(&needle) && l.contains(&format!("[{vendor}:"))) {
                tags.push(format!("{tag}-{name}"));
            }
        }
    }
    tags.sort();
    tags.dedup();
    tags
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_shipped_catalog_parses_every_group() {
        let groups = groups();
        let keys: Vec<&str> = groups.iter().map(|g| g.key.as_str()).collect();
        assert_eq!(
            keys,
            [
                "browsers",
                "filemanagers",
                "media",
                "office",
                "agents",
                "drivers_gpu",
                "drivers_cpu",
                "drivers_firmware",
                "aur_helper"
            ]
        );
        assert!(groups.iter().all(|g| !g.title.is_empty() && !g.entries.is_empty()));
        assert!(
            groups.iter().find(|g| g.key == "aur_helper").unwrap().single,
            "el helper es una sola opción"
        );
    }

    #[test]
    fn an_entry_keeps_its_state_packages_and_note() {
        let browsers = groups().iter().find(|g| g.key == "browsers").unwrap();
        let zen = &browsers.entries[0];
        assert_eq!((zen.key.as_str(), zen.label.as_str()), ("zen-browser-bin", "Zen"));
        assert_eq!(zen.state, State::On);
        assert_eq!(zen.packages, ["zen-browser-bin"]);
        let thunar = groups()
            .iter()
            .find(|g| g.key == "filemanagers")
            .unwrap()
            .entries
            .iter()
            .find(|e| e.key == "thunar")
            .unwrap();
        assert_eq!(thunar.packages, ["thunar", "thunar-archive-plugin", "gvfs", "tumbler"]);
        let firefox = browsers.entries.iter().find(|e| e.key == "firefox").unwrap();
        assert_eq!(firefox.packages, ["firefox"], "sin paquetes, es su clave");
        assert_eq!(firefox.state, State::Off);
    }

    #[test]
    fn aur_github_and_nothing_are_understood() {
        let groups = groups();
        let files = groups.iter().find(|g| g.key == "filemanagers").unwrap();
        let ski = files.entries.iter().find(|e| e.key == "ski").unwrap();
        assert_eq!(ski.packages, ["gh:ilyamiro/Ski"]);
        let office = groups.iter().find(|g| g.key == "office").unwrap();
        assert_eq!(office.entries[0].packages, ["aur:wordcraft-bin"]);
        let helper = groups.iter().find(|g| g.key == "aur_helper").unwrap();
        let none = helper.entries.iter().find(|e| e.key == "none").unwrap();
        assert!(none.packages.is_empty(), "`-` no instala nada");
    }

    #[test]
    fn auto_is_checked_only_with_its_hardware() {
        let gpu = groups().iter().find(|g| g.key == "drivers_gpu").unwrap();
        let amd = gpu.entries.iter().find(|e| e.key == "amd-gpu").unwrap();
        assert_eq!(amd.state, State::Auto(vec!["gpu-amd".into()]));
        assert!(!is_checked(amd, &[]));
        assert!(!is_checked(amd, &["gpu-nvidia".into()]));
        assert!(is_checked(amd, &["gpu-amd".into(), "cpu-intel".into()]));
        let nvidia_32 = gpu.entries.iter().find(|e| e.key == "nvidia-gpu-32").unwrap();
        assert!(!is_checked(nvidia_32, &["gpu-nvidia".into()]), "off no se prende por hardware");
    }

    #[test]
    fn packages_conf_gives_the_base_packages_and_services() {
        let p = packages();
        assert!(p.packages.contains(&"base".to_string()) && p.packages.contains(&"niri".to_string()));
        assert!(p.packages.contains(&"adwaita-fonts".to_string()), "el último de la lista");
        assert_eq!(
            p.services,
            ["NetworkManager.service", "bluetooth.service", "sddm.service", "systemd-timesyncd.service"]
        );
        assert_eq!(p.user_services, ["pipewire.socket", "pipewire-pulse.socket", "wireplumber.service"]);
    }

    #[test]
    fn a_bash_list_ignores_comments_and_blank_lines() {
        let text = "# el encabezado\nPACKAGES=(\n  one   # el primero\n\n  two\n)\nSERVICES=( s.service )\n";
        let p = parse_packages(text);
        assert_eq!(p.packages, ["one", "two"]);
        assert_eq!(p.services, ["s.service"], "un array en una sola línea también");
        assert!(p.user_services.is_empty());
    }

    #[test]
    fn a_small_catalog_parses_in_its_declared_order() {
        let text = r#"
OPTIONAL_GROUPS=( one two )
GROUP_TITLE_one="Uno"
GROUP_HELP_one="La ayuda"
GROUP_one=(
  "a|A|on|la nota|a a-extra"
  "b|B|auto:gpu-amd,net-intel|"
)
GROUP_TITLE_two="Dos"
GROUP_TYPE_two=single
GROUP_two=(
  "c|C|off|nada|-"
)
"#;
        let groups = parse(text);
        assert_eq!(groups.len(), 2);
        assert_eq!(groups[0].entries.len(), 2);
        assert_eq!(groups[0].entries[0].packages, ["a", "a-extra"]);
        assert_eq!(groups[0].entries[1].state, State::Auto(vec!["gpu-amd".into(), "net-intel".into()]));
        assert!(groups[1].single);
        assert!(groups[1].entries[0].packages.is_empty());
        assert_eq!(groups[1].help, "");
    }
}
