//! El historial del portapapeles, para la pestaña Portapapeles del lanzador (artboard
//! «LauncherInstall», ADR 0016). Lo guarda `cliphist`: foo solo lo lee, copia una entrada de vuelta
//! al portapapeles (`cliphist decode | wl-copy`) o la borra (`cliphist delete`).
//!
//! `cliphist list` da una línea por entrada, la más nueva primero: `<id>\t<vista previa>`. Las
//! imágenes vienen como `[[ binary data 241 KiB png 1920x1080 ]]`. `cliphist` **no guarda cuándo** se
//! copió cada cosa, así que no hay hora para mostrar.

use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::Duration;

use foo_i18n::t;
use serde::{Deserialize, Serialize};

use crate::packages::{capture, in_path};
use crate::search::fold;
use crate::{Error, Result};

const LIST_TIMEOUT: Duration = Duration::from_secs(3);

/// Qué hay en una entrada: decide el ícono, el color de su cuadradito y si se ve en monoespaciada.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ClipKind {
    /// Texto común.
    Text,
    /// Algo que se lee mejor en monoespaciada: un comando, una dirección, una ruta.
    Code,
    /// Un color (`#D0BCFF`, `rgb(…)`).
    Color,
    /// Una imagen.
    Image,
}

/// Una entrada del historial.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Clip {
    /// El número de `cliphist` (lo que usan `copy` y `delete`).
    pub id: String,
    pub kind: ClipKind,
    /// La vista previa: el texto (recortado por `cliphist`) o, en una imagen, lo que dice `cliphist`.
    pub preview: String,
    /// En una imagen: el formato (`png`), el tamaño (`241 KiB`) y las medidas (`1920x1080`).
    pub format: Option<String>,
    pub size: Option<String>,
    pub dimensions: Option<String>,
}

/// Interpreta la salida de `cliphist list`. `executable` dice si una palabra es un programa (para
/// reconocer un comando copiado de un terminal).
pub fn parse_list(text: &str, executable: &dyn Fn(&str) -> bool) -> Vec<Clip> {
    text.lines()
        .filter_map(|line| {
            let (id, preview) = line.split_once('\t')?;
            if id.is_empty() || !id.chars().all(|c| c.is_ascii_digit()) {
                return None;
            }
            Some(classify(id, preview, executable))
        })
        .collect()
}

fn classify(id: &str, preview: &str, executable: &dyn Fn(&str) -> bool) -> Clip {
    let mut clip = Clip {
        id: id.to_string(),
        kind: ClipKind::Text,
        preview: preview.trim().to_string(),
        format: None,
        size: None,
        dimensions: None,
    };
    if let Some(inner) = preview.trim().strip_prefix("[[ binary data ").and_then(|r| r.strip_suffix(" ]]")) {
        // `241 KiB png 1920x1080`: el tamaño son dos palabras; después el formato y, si es imagen, las medidas.
        let words: Vec<&str> = inner.split_whitespace().collect();
        if words.len() >= 3 {
            clip.size = Some(format!("{} {}", words[0], words[1]));
            clip.format = Some(words[2].to_string());
            clip.dimensions = words.get(3).filter(|d| d.contains('x')).map(|d| d.to_string());
        }
        clip.kind = ClipKind::Image;
        return clip;
    }
    let text = clip.preview.as_str();
    clip.kind = if is_color(text) {
        ClipKind::Color
    } else if is_code(text, executable) {
        ClipKind::Code
    } else {
        ClipKind::Text
    };
    clip
}

/// `#rgb`, `#rgba`, `#rrggbb`, `#rrggbbaa`, o `rgb(…)`/`rgba(…)`/`hsl(…)`.
fn is_color(text: &str) -> bool {
    if let Some(hex) = text.strip_prefix('#') {
        return matches!(hex.len(), 3 | 4 | 6 | 8) && hex.chars().all(|c| c.is_ascii_hexdigit());
    }
    let lower = text.to_ascii_lowercase();
    ["rgb(", "rgba(", "hsl(", "hsla("].iter().any(|p| lower.starts_with(p)) && lower.ends_with(')')
}

/// Una dirección, una ruta, o una línea que empieza con un programa (`git clone …`, `sudo …`).
fn is_code(text: &str, executable: &dyn Fn(&str) -> bool) -> bool {
    if text.contains("://") || text.starts_with('/') || text.starts_with("~/") || text.starts_with("$ ") {
        return true;
    }
    let Some(first) = text.split_whitespace().next() else { return false };
    // Una palabra sola («Hola») puede ser un programa por casualidad: hace falta algo más.
    text.split_whitespace().nth(1).is_some()
        && first.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || matches!(c, '-' | '_' | '.'))
        && executable(first)
}

/// Las entradas cuya vista previa coincide con `query` (cada palabra, sin distinguir mayúsculas ni
/// acentos), en el orden de `cliphist` (la más nueva primero). Vacío: todas.
pub fn filter(clips: Vec<Clip>, query: &str, limit: usize) -> Vec<Clip> {
    let words: Vec<String> = fold(query).split_whitespace().map(str::to_string).collect();
    clips
        .into_iter()
        .filter(|clip| {
            let text = fold(&clip.preview);
            words.iter().all(|w| text.contains(w.as_str()))
        })
        .take(limit)
        .collect()
}

/// ¿Está `cliphist`?
pub fn available(path: &[PathBuf]) -> bool {
    in_path("cliphist", path)
}

/// El historial, o `None` si no hay `cliphist` o falló.
pub fn list(path: &[PathBuf]) -> Option<Vec<Clip>> {
    if !available(path) {
        return None;
    }
    let text = capture(path, "cliphist", &["list".to_string()], LIST_TIMEOUT)?;
    Some(parse_list(&text, &|word| in_path(word, path)))
}

fn program(path: &[PathBuf], name: &str) -> PathBuf {
    path.iter()
        .map(|dir| dir.join(name))
        .find(|p| p.is_file())
        .unwrap_or_else(|| Path::new(name).to_path_buf())
}

fn valid_id(id: &str) -> Result<()> {
    if !id.is_empty() && id.len() <= 20 && id.chars().all(|c| c.is_ascii_digit()) {
        Ok(())
    } else {
        Err(Error::Invalid(t!("apps-clipboard-invalid-id", id = id)))
    }
}

/// Vuelve a poner la entrada `id` en el portapapeles: `cliphist decode <id> | wl-copy`.
pub fn copy(id: &str, path: &[PathBuf]) -> Result<()> {
    valid_id(id)?;
    if !available(path) {
        return Err(Error::Launch(t!("apps-clipboard-no-cliphist")));
    }
    if !in_path("wl-copy", path) {
        return Err(Error::Launch(t!("apps-emoji-no-wl-copy")));
    }
    let decoded = Command::new(program(path, "cliphist"))
        .args(["decode", id])
        .stdin(Stdio::null())
        .stderr(Stdio::null())
        .output()
        .map_err(|e| Error::Launch(t!("apps-clipboard-failed", error = e.to_string())))?;
    if !decoded.status.success() {
        return Err(Error::NotFound(t!("apps-clipboard-not-found", id = id)));
    }
    // `wl-copy` se queda corriendo para servir el portapapeles: no se espera a que termine.
    let mut child = crate::spawn(
        Command::new(program(path, "wl-copy"))
            .stdin(Stdio::piped())
            .stdout(Stdio::null())
            .stderr(Stdio::null()),
    )
    .map_err(|e| Error::Launch(t!("apps-clipboard-failed", error = e.to_string())))?;
    if let Some(mut stdin) = child.stdin.take() {
        stdin
            .write_all(&decoded.stdout)
            .map_err(|e| Error::Launch(t!("apps-clipboard-failed", error = e.to_string())))?;
    }
    Ok(())
}

/// Borra la entrada `id` del historial: `cliphist delete` lee la línea (`<id>\t…`) de la entrada.
pub fn delete(id: &str, path: &[PathBuf]) -> Result<()> {
    valid_id(id)?;
    if !available(path) {
        return Err(Error::Launch(t!("apps-clipboard-no-cliphist")));
    }
    let mut child = crate::spawn(
        Command::new(program(path, "cliphist"))
            .arg("delete")
            .stdin(Stdio::piped())
            .stdout(Stdio::null())
            .stderr(Stdio::null()),
    )
    .map_err(|e| Error::Launch(t!("apps-clipboard-failed", error = e.to_string())))?;
    if let Some(mut stdin) = child.stdin.take() {
        let _ = writeln!(stdin, "{id}\t");
    }
    let status =
        child.wait().map_err(|e| Error::Launch(t!("apps-clipboard-failed", error = e.to_string())))?;
    if status.success() {
        Ok(())
    } else {
        Err(Error::Launch(t!("apps-clipboard-failed", error = status.to_string())))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // Como la daría `cliphist list` (la más nueva primero).
    const LIST: &str = "41\tgit clone https://github.com/usuario/m3-shell.git\n\
        40\t[[ binary data 241 KiB png 1920x1080 ]]\n\
        39\tReunión del lunes a las 10:00\n\
        38\t#D0BCFF\n\
        37\tsudo systemctl enable --now bluetooth\n\
        36\tHola\n\
        línea rota sin tab\n";

    fn programs(word: &str) -> bool {
        matches!(word, "git" | "sudo" | "hola")
    }

    #[test]
    fn parses_and_classifies_the_history() {
        let clips = parse_list(LIST, &programs);
        let kinds: Vec<ClipKind> = clips.iter().map(|c| c.kind).collect();
        assert_eq!(
            kinds,
            [
                ClipKind::Code,
                ClipKind::Image,
                ClipKind::Text,
                ClipKind::Color,
                ClipKind::Code,
                ClipKind::Text
            ]
        );
        assert_eq!(clips[0].id, "41");
        assert_eq!(clips[1].format.as_deref(), Some("png"));
        assert_eq!(clips[1].size.as_deref(), Some("241 KiB"));
        assert_eq!(clips[1].dimensions.as_deref(), Some("1920x1080"));
        // Una palabra sola no es un comando aunque exista un programa con ese nombre.
        assert_eq!(clips[5].kind, ClipKind::Text);
    }

    #[test]
    fn colors_and_code_are_recognized() {
        assert!(is_color("#fff") && is_color("#D0BCFF") && is_color("rgba(1, 2, 3, 0.5)"));
        assert!(!is_color("#hola") && !is_color("#12345"));
        let none = |_: &str| false;
        assert!(is_code("https://example.com", &none));
        assert!(is_code("~/Documentos/x.txt", &none));
        assert!(!is_code("Reunión del lunes", &none));
    }

    #[test]
    fn filters_by_words_without_accents() {
        let clips = parse_list(LIST, &programs);
        let found = filter(clips.clone(), "reunion LUNES", 10);
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].id, "39");
        assert_eq!(filter(clips.clone(), "", 3).len(), 3);
        assert!(filter(clips, "nada que ver", 10).is_empty());
    }

    #[test]
    fn ids_are_only_numbers() {
        assert!(valid_id("12").is_ok());
        assert!(valid_id("1;rm").is_err() && valid_id("").is_err());
    }

    #[test]
    fn copy_and_delete_go_through_cliphist() {
        use std::os::unix::fs::PermissionsExt;
        let dir = std::env::temp_dir().join(format!("foo-clipboard-test-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let log = dir.join("calls");
        let script = |name: &str, body: &str| {
            let file = dir.join(name);
            std::fs::write(&file, format!("#!/bin/sh\n{body}\n")).unwrap();
            std::fs::set_permissions(&file, std::fs::Permissions::from_mode(0o755)).unwrap();
        };
        script(
            "cliphist",
            &format!(
                "case \"$1\" in decode) printf 'texto %s' \"$2\";; delete) read l; echo \"delete $l\" >>{log};; \
                 list) printf '7\\thola\\n';; esac",
                log = log.display()
            ),
        );
        script("wl-copy", &format!("cat >>{}", log.display()));
        let path = vec![dir.clone()];
        assert_eq!(list(&path).unwrap()[0].preview, "hola");
        copy("7", &path).unwrap();
        delete("7", &path).unwrap();
        // `wl-copy` corre aparte: se espera un poco a que escriba.
        for _ in 0..100 {
            let text = std::fs::read_to_string(&log).unwrap_or_default();
            if text.contains("texto 7") && text.contains("delete 7") {
                break;
            }
            std::thread::sleep(Duration::from_millis(20));
        }
        let text = std::fs::read_to_string(&log).unwrap();
        assert!(text.contains("texto 7"), "{text}");
        assert!(text.contains("delete 7"), "{text}");
        assert!(copy("x", &path).is_err());
        assert!(list(&[]).is_none());
        let _ = std::fs::remove_dir_all(&dir);
    }
}
