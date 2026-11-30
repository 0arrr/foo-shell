//! Qué distribución es: se lee `/etc/os-release`.

use std::fs;
use std::path::Path;

/// Las distribuciones que `fooos` sabe instalar.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Distro {
    Arch,
    CachyOs,
    /// Derivada de Arch (EndeavourOS, Manjaro...): usa `pacman` y los mismos paquetes, pero no se
    /// probó.
    ArchBased(String),
}

impl Distro {
    pub fn name(&self) -> String {
        match self {
            Distro::Arch => "Arch Linux".into(),
            Distro::CachyOs => "CachyOS".into(),
            Distro::ArchBased(id) => t!("installer-distro-arch-based", id = id),
        }
    }
}

/// El valor de `clave` en un archivo `os-release` (con o sin comillas).
fn value<'a>(text: &'a str, key: &str) -> Option<&'a str> {
    text.lines().find_map(|line| {
        let (k, v) = line.trim().split_once('=')?;
        (k == key).then(|| v.trim().trim_matches(|c| c == '"' || c == '\''))
    })
}

/// La distribución según el contenido de `os-release`, o `None` si no es de la familia de Arch.
pub fn parse_os_release(text: &str) -> Option<Distro> {
    let id = value(text, "ID").unwrap_or("").to_lowercase();
    match id.as_str() {
        "arch" => Some(Distro::Arch),
        "cachyos" => Some(Distro::CachyOs),
        _ => {
            let like = value(text, "ID_LIKE").unwrap_or("").to_lowercase();
            like.split_whitespace().any(|w| w == "arch").then_some(Distro::ArchBased(id))
        }
    }
}

/// Lee `os-release` de `path` y dice qué distribución es; el error explica por qué no se puede.
pub fn detect(path: &Path) -> Result<Distro, String> {
    let text = fs::read_to_string(path)
        .map_err(|e| t!("installer-cannot-read", path = path.display().to_string(), error = e.to_string()))?;
    parse_os_release(&text).ok_or_else(|| {
        let name = match value(&text, "PRETTY_NAME").or_else(|| value(&text, "ID")) {
            Some(name) => name.to_string(),
            None => t!("installer-distro-unknown"),
        };
        t!("installer-distro-unsupported", name = name)
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn arch_and_cachyos_are_recognized_with_or_without_quotes() {
        assert_eq!(parse_os_release("NAME=\"Arch Linux\"\nID=arch\n"), Some(Distro::Arch));
        assert_eq!(parse_os_release("ID=\"cachyos\"\nID_LIKE=\"arch\"\n"), Some(Distro::CachyOs));
        assert_eq!(parse_os_release("ID=CachyOS\n"), Some(Distro::CachyOs));
    }

    #[test]
    fn derivatives_of_arch_are_accepted_by_their_id_like() {
        assert_eq!(
            parse_os_release("ID=endeavouros\nID_LIKE=arch\n"),
            Some(Distro::ArchBased("endeavouros".into()))
        );
        assert_eq!(
            parse_os_release("ID=manjaro\nID_LIKE='arch linux'\n"),
            Some(Distro::ArchBased("manjaro".into()))
        );
    }

    #[test]
    fn other_distributions_are_refused_with_their_name() {
        foo_i18n::set_language("es");
        assert_eq!(parse_os_release("ID=debian\nID_LIKE=\n"), None);
        assert_eq!(parse_os_release("ID=ubuntu\nID_LIKE=debian\n"), None);
        assert_eq!(parse_os_release(""), None);
        // «archlinux-arm» no es «arch» entre las palabras de ID_LIKE, pero «arch» sí.
        assert_eq!(parse_os_release("ID=x\nID_LIKE=archlinux\n"), None);
        let dir = std::env::temp_dir().join(format!("fooos-distro-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let file = dir.join("os-release");
        std::fs::write(&file, "PRETTY_NAME=\"Debian GNU/Linux 12\"\nID=debian\n").unwrap();
        let error = detect(&file).unwrap_err();
        assert!(error.contains("Debian GNU/Linux 12") && error.contains("solo instala ahí"), "{error}");
        assert!(detect(&dir.join("no-existe")).unwrap_err().contains("no pude leer"));
        std::fs::write(&file, "ID=arch\n").unwrap();
        assert_eq!(detect(&file), Ok(Distro::Arch));
    }
}
