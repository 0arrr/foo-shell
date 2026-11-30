//! Qué ISO bajar: la última de Arch Linux o de CachyOS, con su suma de verificación y su firma.
//!
//! Arch publica todo en `geo.mirror.pkgbuild.com/iso/latest/` (la ISO, `sha256sums.txt` y el `.sig`).
//! CachyOS, en `iso.cachyos.org/desktop/<fecha>/` (la ISO, `.sha256` y `.sig`), sin listado de
//! carpetas: la fecha más nueva se saca de la página de descargas. La suma viene del mismo servidor
//! que la ISO, así que solo protege de una descarga rota; **la autenticidad la da la firma**, que se
//! verifica contra una clave cuya huella está fijada acá (ver `verify.rs`).

use crate::runner::{Cmd, Runner};

pub const ARCH_SUMS_URL: &str = "https://geo.mirror.pkgbuild.com/iso/latest/sha256sums.txt";
pub const ARCH_BASE_URL: &str = "https://geo.mirror.pkgbuild.com/iso/latest/";
pub const CACHYOS_PAGE_URL: &str = "https://cachyos.org/download/";
pub const CACHYOS_BASE_URL: &str = "https://iso.cachyos.org/desktop/";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Flavor {
    Arch,
    CachyOs,
}

impl Flavor {
    pub fn parse(text: &str) -> Option<Flavor> {
        match text.trim().to_lowercase().as_str() {
            "arch" | "archlinux" | "arch-linux" => Some(Flavor::Arch),
            "cachy" | "cachyos" => Some(Flavor::CachyOs),
            _ => None,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Flavor::Arch => "Arch Linux",
            Flavor::CachyOs => "CachyOS",
        }
    }

    /// La huella de la clave que firma las ISO. Arch: Pierre Schmitz, de `archlinux-keyring`.
    /// CachyOS: «CachyOS <admin@cachyos.org>», de `cachyos-keyring`.
    pub fn fingerprint(self) -> &'static str {
        match self {
            Flavor::Arch => "3E80CA1A8B89F69CBA57D98A76A5EF9054449A5C",
            Flavor::CachyOs => "882DCFE48E2051D48E2562ABF3B607488DB35A47",
        }
    }

    /// La clave pública (armada en el repositorio, `keys/`): no se confía en lo que diga la red.
    pub fn key(self) -> &'static str {
        match self {
            Flavor::Arch => include_str!("../keys/arch.asc"),
            Flavor::CachyOs => include_str!("../keys/cachyos.asc"),
        }
    }
}

/// Una ISO lista para bajar.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Release {
    pub flavor: Flavor,
    pub version: String,
    /// El nombre del archivo (`archlinux-2026.11.01-x86_64.iso`).
    pub file: String,
    pub url: String,
    /// La suma SHA-256 que publica el servidor.
    pub sha256: String,
    pub sig_url: String,
}

/// La suma de `file` en un archivo de sumas (`<64 hex>  nombre`, con `*` si es binario).
pub fn parse_sha256sums(text: &str, file: &str) -> Option<String> {
    text.lines().find_map(|line| {
        let mut parts = line.split_whitespace();
        let (hash, name) = (parts.next()?, parts.next()?);
        let ok = hash.len() == 64 && hash.chars().all(|c| c.is_ascii_hexdigit());
        (ok && name.trim_start_matches('*') == file && parts.next().is_none()).then(|| hash.to_lowercase())
    })
}

/// `AAAA.MM.DD`.
fn is_arch_date(text: &str) -> bool {
    let b = text.as_bytes();
    b.len() == 10
        && b.iter().enumerate().all(|(i, c)| if i == 4 || i == 7 { *c == b'.' } else { c.is_ascii_digit() })
}

/// La última ISO de Arch según `sha256sums.txt` (la de fecha más alta; no la de nombre fijo
/// `archlinux-x86_64.iso`, que cambia de contenido).
pub fn arch_release(sums: &str) -> Result<Release, String> {
    let version = sums
        .lines()
        .filter_map(|l| l.split_whitespace().nth(1))
        .filter_map(|name| {
            name.trim_start_matches('*').strip_prefix("archlinux-")?.strip_suffix("-x86_64.iso")
        })
        .filter(|v| is_arch_date(v))
        .max()
        .ok_or_else(|| t!("installer-iso-arch-not-found"))?
        .to_string();
    let file = format!("archlinux-{version}-x86_64.iso");
    let sha256 = parse_sha256sums(sums, &file).ok_or_else(|| t!("installer-iso-arch-no-sum"))?;
    let url = format!("{ARCH_BASE_URL}{file}");
    Ok(Release { flavor: Flavor::Arch, version, sig_url: format!("{url}.sig"), file, url, sha256 })
}

/// La fecha (`261123`) de la ISO de escritorio de CachyOS más nueva que nombra la página de
/// descargas: busca `desktop/<n>/cachyos-desktop-linux-<n>.iso`.
pub fn cachyos_latest(page: &str) -> Option<String> {
    const MARK: &str = "/desktop/";
    let mut best: Option<String> = None;
    let mut rest = page;
    while let Some(at) = rest.find(MARK) {
        rest = &rest[at + MARK.len()..];
        let digits: String = rest.chars().take_while(char::is_ascii_digit).collect();
        if digits.is_empty() || digits.len() > 10 {
            continue;
        }
        let expected = format!("{digits}/cachyos-desktop-linux-{digits}.iso");
        // Se compara como número (`99` es menos que `1000`), no como texto.
        let number = |text: &str| text.parse::<u64>().unwrap_or(0);
        let newer = best.as_deref().map_or(true, |b| number(&digits) > number(b));
        if rest.starts_with(&expected) && newer {
            best = Some(digits);
        }
    }
    best
}

/// La ISO de CachyOS de esa fecha, con la suma que publica su archivo `.sha256`.
pub fn cachyos_release(version: &str, sha256_file: &str) -> Result<Release, String> {
    let file = format!("cachyos-desktop-linux-{version}.iso");
    let sha256 = parse_sha256sums(sha256_file, &file).ok_or_else(|| t!("installer-iso-cachyos-no-sum"))?;
    let url = format!("{CACHYOS_BASE_URL}{version}/{file}");
    Ok(Release {
        flavor: Flavor::CachyOs,
        version: version.into(),
        sig_url: format!("{url}.sig"),
        file,
        url,
        sha256,
    })
}

/// Lee un texto chico de la red (con `curl`).
fn fetch(runner: &mut dyn Runner, url: &str) -> Result<String, String> {
    let cmd = Cmd::new("curl", &["-fsSL", "--max-time", "60", url]);
    match runner.output(&cmd) {
        Ok((0, text)) => Ok(text),
        Ok((code, _)) => Err(t!("installer-iso-download-failed", url = url, code = code)),
        Err(e) => Err(t!("installer-curl-cannot-run", error = e.to_string())),
    }
}

/// Averigua cuál es la última ISO.
pub fn latest(runner: &mut dyn Runner, flavor: Flavor) -> Result<Release, String> {
    match flavor {
        Flavor::Arch => arch_release(&fetch(runner, ARCH_SUMS_URL)?),
        Flavor::CachyOs => {
            let page = fetch(runner, CACHYOS_PAGE_URL)?;
            let version = cachyos_latest(&page).ok_or_else(|| t!("installer-iso-cachyos-not-found"))?;
            let file = format!("cachyos-desktop-linux-{version}.iso");
            let sha = fetch(runner, &format!("{CACHYOS_BASE_URL}{version}/{file}.sha256"))?;
            cachyos_release(&version, &sha)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SUMS: &str = "01bcdcf01af2f7d58f2794899c834770d25c9bfc945bd092b32bb66672a4a216  archlinux-2026.11.01-x86_64.iso
01bcdcf01af2f7d58f2794899c834770d25c9bfc945bd092b32bb66672a4a216  archlinux-x86_64.iso
655bc99849b80859173fa39338a6c910185e952173f6a1a61526cfa34ab8339c  archlinux-bootstrap-2026.11.01-x86_64.tar.zst
";

    #[test]
    fn the_newest_dated_arch_iso_is_chosen_with_its_hash() {
        let r = arch_release(SUMS).unwrap();
        assert_eq!(r.file, "archlinux-2026.11.01-x86_64.iso");
        assert_eq!(r.version, "2026.11.01");
        assert_eq!(r.sha256, "01bcdcf01af2f7d58f2794899c834770d25c9bfc945bd092b32bb66672a4a216");
        assert_eq!(r.url, "https://geo.mirror.pkgbuild.com/iso/latest/archlinux-2026.11.01-x86_64.iso");
        assert_eq!(r.sig_url, format!("{}.sig", r.url));
        // Con dos fechas, la más alta; el bootstrap y el nombre fijo no cuentan.
        let two = format!("{}{}", SUMS, "ffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff  archlinux-2026.12.01-x86_64.iso\n");
        assert_eq!(arch_release(&two).unwrap().version, "2026.12.01");
        assert!(arch_release("").is_err());
        assert!(arch_release("01bc  archlinux-x86_64.iso\n").is_err());
        assert!(
            arch_release("zz  archlinux-2026.11.01-x86_64.iso\n").is_err(),
            "una suma que no es una suma"
        );
    }

    #[test]
    fn sums_are_read_only_for_the_exact_file_and_valid_hashes() {
        let hash = "a".repeat(64);
        let text = format!("{hash}  uno.iso\n{hash} *dos.iso\nnohex  tres.iso\n{hash}  cuatro.iso extra\n");
        assert_eq!(parse_sha256sums(&text, "uno.iso"), Some(hash.clone()));
        assert_eq!(parse_sha256sums(&text, "dos.iso"), Some(hash));
        assert_eq!(parse_sha256sums(&text, "tres.iso"), None);
        assert_eq!(parse_sha256sums(&text, "cuatro.iso"), None);
        assert_eq!(parse_sha256sums(&text, "uno"), None);
        assert_eq!(
            parse_sha256sums(&text.to_uppercase(), "UNO.ISO"),
            Some("a".repeat(64)),
            "se normaliza a minúsculas"
        );
    }

    #[test]
    fn the_cachyos_page_gives_the_newest_desktop_iso() {
        let page = "x https://iso.cachyos.org/desktop/261123/cachyos-desktop-linux-261123.iso&quot;],&quot;srcforge_url\
            y https://iso.cachyos.org/handheld/260628/cachyos-handheld-linux-260628.iso z \
            https://cdn77.cachyos.org/ISO/desktop/260901/cachyos-desktop-linux-260901.iso \
            https://iso.cachyos.org/desktop/261201/cachyos-desktop-linux-999999.iso";
        assert_eq!(
            cachyos_latest(page).as_deref(),
            Some("261123"),
            "el que no coincide consigo mismo no cuenta"
        );
        assert_eq!(cachyos_latest("nada"), None);
        assert_eq!(cachyos_latest("/desktop//cachyos"), None);
        // Se compara como número, no como texto.
        let page = "/desktop/99/cachyos-desktop-linux-99.iso /desktop/1000/cachyos-desktop-linux-1000.iso";
        assert_eq!(cachyos_latest(page).as_deref(), Some("1000"));
        let hash = "b".repeat(64);
        let r = cachyos_release("261123", &format!("{hash}  cachyos-desktop-linux-261123.iso\n")).unwrap();
        assert_eq!(r.url, "https://iso.cachyos.org/desktop/261123/cachyos-desktop-linux-261123.iso");
        assert_eq!((r.sha256, r.sig_url), (hash, format!("{}.sig", r.url)));
        assert!(cachyos_release("261123", "").is_err());
    }

    #[test]
    fn flavors_parse_and_carry_a_matching_pinned_key() {
        assert_eq!(Flavor::parse("Arch"), Some(Flavor::Arch));
        assert_eq!(Flavor::parse("cachy"), Some(Flavor::CachyOs));
        assert_eq!(Flavor::parse("ubuntu"), None);
        for f in [Flavor::Arch, Flavor::CachyOs] {
            assert_eq!(f.fingerprint().len(), 40);
            assert!(f.key().contains("BEGIN PGP PUBLIC KEY BLOCK"));
        }
        assert_ne!(Flavor::Arch.fingerprint(), Flavor::CachyOs.fingerprint());
    }
}
