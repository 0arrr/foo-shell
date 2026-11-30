//! El fondo de pantalla de foo: qué imágenes hay en una carpeta y cuál sigue.
//!
//! foo dibuja el fondo (la UI, con una ventana en la capa de fondo) y de la imagen salen los colores
//! del tema (`theme.auto`). Decisiones: `docs/adr/0026-fondo-y-colores-automaticos.md`.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use foo_i18n::t;
use serde::Serialize;

use crate::theme::{cache_key, Env};
use crate::{Error, Result};

/// Extensiones de imágenes (con `gif`, que se anima).
pub const EXTENSIONS: [&str; 6] = ["jpg", "jpeg", "png", "webp", "bmp", "gif"];

/// Extensiones de video (necesitan `qt6-multimedia`; los colores y las miniaturas, `ffmpeg`).
pub const VIDEO_EXTENSIONS: [&str; 4] = ["mp4", "webm", "mkv", "mov"];

/// Qué tipo de fondo es un archivo.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Kind {
    /// Una imagen quieta.
    Image,
    /// Un GIF.
    Animated,
    /// Un video (se repite, sin sonido).
    Video,
}

/// El tipo de fondo de un archivo, por la extensión; `None` si no sirve de fondo.
pub fn kind_of(path: &Path) -> Option<Kind> {
    let ext = path.extension()?.to_str()?.to_ascii_lowercase();
    if ext == "gif" {
        Some(Kind::Animated)
    } else if EXTENSIONS.contains(&ext.as_str()) {
        Some(Kind::Image)
    } else if VIDEO_EXTENSIONS.contains(&ext.as_str()) {
        Some(Kind::Video)
    } else {
        None
    }
}

/// ¿Sirve de fondo? (imagen, GIF o video, por la extensión)
pub fn is_image(path: &Path) -> bool {
    kind_of(path).is_some()
}

/// Todas las extensiones que se aceptan, para los mensajes.
pub fn accepted() -> String {
    EXTENSIONS.iter().chain(VIDEO_EXTENSIONS.iter()).copied().collect::<Vec<_>>().join(", ")
}

/// La carpeta de fondos: la elegida o, si no hay, la de la imagen actual. `None` si no hay ninguna.
pub fn folder_of(wallpaper: &crate::Wallpaper) -> Option<PathBuf> {
    let dir = if wallpaper.dir.is_empty() {
        Path::new(&wallpaper.image).parent().map(Path::to_path_buf).unwrap_or_default()
    } else {
        PathBuf::from(&wallpaper.dir)
    };
    (!dir.as_os_str().is_empty()).then_some(dir)
}

/// El fondo que sigue cuando cambia solo (`wallpaper.interval`), según `wallpaper.order`. `seed` es
/// el azar (se pasa de afuera para poder probarlo).
pub fn auto_next(wallpaper: &crate::Wallpaper, seed: u64) -> Option<PathBuf> {
    let dir = folder_of(wallpaper)?;
    let current = Path::new(&wallpaper.image);
    match wallpaper.order {
        crate::WallpaperOrder::Sequential => step(&dir, current, 1),
        crate::WallpaperOrder::Random => random(&dir, current, seed),
    }
}

/// El primer cuadro de un video como PNG, para sacarle los colores y mostrar su miniatura. Se
/// guarda en el caché (por ruta, tamaño y fecha del video): la primera vez corre `ffmpeg`.
pub fn poster(env: &Env, video: &Path) -> Result<PathBuf> {
    let meta = fs::metadata(video).map_err(|e| {
        let (path, reason) = (video.display().to_string(), e.to_string());
        Error::Invalid(t!("config-video-unreadable", path = path, reason = reason))
    })?;
    let modified = meta
        .modified()
        .ok()
        .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
        .map_or(0, |d| d.as_secs());
    let out = env.posters_dir().join(format!("{}.png", cache_key(video, meta.len(), modified, "poster", "")));
    if out.metadata().is_ok_and(|m| m.len() > 0) {
        return Ok(out);
    }
    fs::create_dir_all(env.posters_dir()).map_err(|e| {
        let (path, reason) = (env.posters_dir().display().to_string(), e.to_string());
        Error::Invalid(t!("config-dir-create-failed", path = path, reason = reason))
    })?;
    // Un segundo adentro suele evitar el cuadro negro del principio; si el video es más corto, el
    // primero.
    for seek in [Some("1"), None] {
        let mut command = Command::new(&env.ffmpeg);
        command.args(["-y", "-loglevel", "error"]);
        if let Some(at) = seek {
            command.args(["-ss", at]);
        }
        command.arg("-i").arg(video).args(["-frames:v", "1", "-vf", "scale=640:-2"]).arg(&out);
        command.stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null());
        match command.status() {
            Ok(status) if status.success() && out.metadata().is_ok_and(|m| m.len() > 0) => return Ok(out),
            Ok(_) => continue,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
                return Err(Error::Invalid(t!("config-ffmpeg-not-installed")))
            }
            Err(e) => return Err(Error::Invalid(t!("config-ffmpeg-run-failed", reason = e.to_string()))),
        }
    }
    let _ = fs::remove_file(&out);
    Err(Error::Invalid(t!("config-ffmpeg-no-frame", path = video.display().to_string())))
}

/// El grupo de color de un color RGB: `red`, `orange`, `yellow`, `green`, `cyan`, `blue`, `purple`,
/// `pink`, y los que casi no tienen color: `dark`, `light` y `gray`.
pub fn tint_of(r: u8, g: u8, b: u8) -> &'static str {
    let (r, g, b) = (f64::from(r) / 255.0, f64::from(g) / 255.0, f64::from(b) / 255.0);
    let max = r.max(g).max(b);
    let min = r.min(g).min(b);
    let delta = max - min;
    let saturation = if max == 0.0 { 0.0 } else { delta / max };
    if max < 0.2 {
        return "dark";
    }
    if saturation < 0.18 {
        return if max > 0.8 { "light" } else { "gray" };
    }
    let hue = if max == r {
        60.0 * (((g - b) / delta).rem_euclid(6.0))
    } else if max == g {
        60.0 * ((b - r) / delta + 2.0)
    } else {
        60.0 * ((r - g) / delta + 4.0)
    };
    match hue {
        h if !(15.0..345.0).contains(&h) => "red",
        h if h < 45.0 => "orange",
        h if h < 70.0 => "yellow",
        h if h < 165.0 => "green",
        h if h < 200.0 => "cyan",
        h if h < 260.0 => "blue",
        h if h < 300.0 => "purple",
        _ => "pink",
    }
}

/// El grupo de color de una imagen (o de la portada de un video), según su color promedio, que saca
/// `ffmpeg` achicándola a un píxel. Se guarda en el caché (por ruta, tamaño y fecha): la primera vez
/// corre `ffmpeg` y después sale de un archivo chico. Sin `ffmpeg`, o si falla, es `None`.
pub fn tint(env: &Env, file: &Path) -> Option<&'static str> {
    const NAMES: [&str; 11] =
        ["red", "orange", "yellow", "green", "cyan", "blue", "purple", "pink", "dark", "light", "gray"];
    let meta = fs::metadata(file).ok()?;
    let modified = meta.modified().ok()?.duration_since(std::time::UNIX_EPOCH).ok()?.as_secs();
    let cached = env.tints_dir().join(cache_key(file, meta.len(), modified, "tint", ""));
    if let Some(name) =
        fs::read_to_string(&cached).ok().and_then(|t| NAMES.into_iter().find(|n| *n == t.trim()))
    {
        return Some(name);
    }
    // De un video, la portada.
    let source =
        if kind_of(file) == Some(Kind::Video) { poster(env, file).ok()? } else { file.to_path_buf() };
    let output = Command::new(&env.ffmpeg)
        .args(["-loglevel", "error", "-i"])
        .arg(&source)
        .args(["-frames:v", "1", "-vf", "scale=1:1", "-f", "rawvideo", "-pix_fmt", "rgb24", "-"])
        .stdin(Stdio::null())
        .stderr(Stdio::null())
        .output()
        .ok()?;
    let [r, g, b] = output.stdout[..] else { return None };
    if !output.status.success() {
        return None;
    }
    let name = tint_of(r, g, b);
    if fs::create_dir_all(env.tints_dir()).is_ok() {
        let _ = fs::write(&cached, name);
    }
    Some(name)
}

/// Las imágenes de una carpeta (sin entrar en subcarpetas), ordenadas por nombre sin mayúsculas.
pub fn images_in(dir: &Path) -> Vec<PathBuf> {
    let mut images: Vec<PathBuf> = fs::read_dir(dir)
        .map(|entries| entries.flatten().map(|e| e.path()).filter(|p| p.is_file() && is_image(p)).collect())
        .unwrap_or_default();
    images.sort_by_key(|p| p.file_name().map(|n| n.to_string_lossy().to_lowercase()));
    images
}

/// La imagen que sigue (`delta` = 1) o la anterior (`delta` = -1) a `current` en la carpeta, dando la
/// vuelta. Si `current` no está en la carpeta, la primera (o la última, hacia atrás).
pub fn step(dir: &Path, current: &Path, delta: i32) -> Option<PathBuf> {
    let images = images_in(dir);
    if images.is_empty() {
        return None;
    }
    let len = images.len() as i64;
    let next = match images.iter().position(|p| p == current) {
        Some(i) => (i as i64 + i64::from(delta)).rem_euclid(len),
        None if delta < 0 => len - 1,
        None => 0,
    };
    images.into_iter().nth(next as usize)
}

/// Una imagen cualquiera de la carpeta, distinta de `current` si hay más de una. `seed` es el azar
/// (se pasa de afuera para poder probarlo).
pub fn random(dir: &Path, current: &Path, seed: u64) -> Option<PathBuf> {
    let images: Vec<PathBuf> = images_in(dir);
    let others: Vec<&PathBuf> = images.iter().filter(|p| p.as_path() != current).collect();
    let pool: Vec<&PathBuf> = if others.is_empty() { images.iter().collect() } else { others };
    // Una mezcla simple: sobra para elegir un fondo.
    let mixed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407) >> 33;
    pool.get((mixed % pool.len().max(1) as u64) as usize).map(|p| (*p).clone())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn folder(name: &str, files: &[&str]) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("foo-wall-test-{}-{name}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(dir.join("sub.png")).unwrap(); // una carpeta con nombre de imagen
        for f in files {
            fs::write(dir.join(f), b"x").unwrap();
        }
        dir
    }

    #[test]
    fn colors_fall_in_the_expected_groups() {
        for (rgb, name) in [
            ((200, 30, 30), "red"),
            ((230, 120, 20), "orange"),
            ((230, 210, 40), "yellow"),
            ((40, 170, 80), "green"),
            ((30, 190, 200), "cyan"),
            ((40, 100, 190), "blue"),
            ((140, 70, 170), "purple"),
            ((220, 80, 160), "pink"),
            ((250, 20, 100), "pink"),
            ((10, 12, 14), "dark"),
            ((128, 128, 130), "gray"),
            ((240, 240, 238), "light"),
        ] {
            assert_eq!(tint_of(rgb.0, rgb.1, rgb.2), name, "{rgb:?}");
        }
        // El borde entre rojo y rosa pasa por el 0: un rojo con un poco de azul sigue siendo rojo.
        assert_eq!(tint_of(255, 0, 10), "red");
    }

    #[test]
    fn only_known_image_extensions_count() {
        for ok in
            ["a.jpg", "a.JPEG", "b.PNG", "c.webp", "d.bmp", "e.gif", "f.mp4", "g.WEBM", "h.mkv", "i.mov"]
        {
            assert!(is_image(Path::new(ok)), "{ok}");
        }
        for bad in ["a.txt", "a", "a.jpg.bak", "a.avi", ".png", "a.tiff"] {
            assert!(!is_image(Path::new(bad)), "{bad}");
        }
        assert_eq!(kind_of(Path::new("a.jpg")), Some(Kind::Image));
        assert_eq!(kind_of(Path::new("a.GIF")), Some(Kind::Animated));
        assert_eq!(kind_of(Path::new("a.mp4")), Some(Kind::Video));
        assert_eq!(kind_of(Path::new("a")), None);
    }

    #[test]
    fn lists_only_files_sorted_ignoring_case() {
        let dir = folder("list", &["b.png", "A.jpg", "c.txt", "C.webp"]);
        let names: Vec<String> =
            images_in(&dir).iter().map(|p| p.file_name().unwrap().to_string_lossy().into()).collect();
        assert_eq!(names, ["A.jpg", "b.png", "C.webp"]);
        assert!(images_in(&dir.join("no-existe")).is_empty());
    }

    #[test]
    fn the_folder_is_the_chosen_one_or_the_one_of_the_current_image() {
        let w = |dir: &str, image: &str| crate::Wallpaper {
            dir: dir.into(),
            image: image.into(),
            ..Default::default()
        };
        assert_eq!(folder_of(&w("/fondos", "/otra/a.png")), Some(PathBuf::from("/fondos")));
        assert_eq!(folder_of(&w("", "/otra/a.png")), Some(PathBuf::from("/otra")));
        assert_eq!(folder_of(&w("", "")), None);
    }

    #[test]
    fn the_automatic_change_follows_the_order() {
        let dir = folder("auto", &["a.png", "b.png", "c.png"]);
        let current = dir.join("a.png").display().to_string();
        let mut w = crate::Wallpaper { dir: dir.display().to_string(), image: current, ..Default::default() };
        // En orden: la que sigue, y da la vuelta.
        assert_eq!(auto_next(&w, 1), Some(dir.join("b.png")));
        w.image = dir.join("c.png").display().to_string();
        assert_eq!(auto_next(&w, 1), Some(dir.join("a.png")));
        // Al azar: una distinta de la actual.
        w.order = crate::WallpaperOrder::Random;
        for seed in 0..50 {
            assert_ne!(auto_next(&w, seed), Some(dir.join("c.png")));
        }
        // Sin carpeta con imágenes: nada.
        w.dir = folder("auto-vacia", &[]).display().to_string();
        assert_eq!(auto_next(&w, 1), None);
    }

    #[test]
    fn next_and_previous_wrap_around() {
        let dir = folder("step", &["a.png", "b.png", "c.png"]);
        let p = |n: &str| dir.join(n);
        assert_eq!(step(&dir, &p("a.png"), 1), Some(p("b.png")));
        assert_eq!(step(&dir, &p("c.png"), 1), Some(p("a.png")), "da la vuelta");
        assert_eq!(step(&dir, &p("a.png"), -1), Some(p("c.png")));
        assert_eq!(step(&dir, &p("b.png"), -1), Some(p("a.png")));
        // Si la actual ya no está: la primera hacia adelante, la última hacia atrás.
        assert_eq!(step(&dir, &p("borrada.png"), 1), Some(p("a.png")));
        assert_eq!(step(&dir, &p("borrada.png"), -1), Some(p("c.png")));
        assert_eq!(step(&folder("empty", &[]), &p("a.png"), 1), None);
        // Con una sola imagen, siempre esa.
        let one = folder("one", &["x.png"]);
        assert_eq!(step(&one, &one.join("x.png"), 1), Some(one.join("x.png")));
    }

    #[test]
    fn random_avoids_the_current_one_when_it_can() {
        let dir = folder("rand", &["a.png", "b.png", "c.png"]);
        let current = dir.join("b.png");
        for seed in 0..200 {
            let pick = random(&dir, &current, seed).unwrap();
            assert_ne!(pick, current, "seed {seed}");
        }
        let seen: std::collections::HashSet<_> = (0..200).filter_map(|s| random(&dir, &current, s)).collect();
        assert_eq!(seen.len(), 2, "sale cualquiera de las otras");
        let one = folder("rand-one", &["x.png"]);
        assert_eq!(random(&one, &one.join("x.png"), 1), Some(one.join("x.png")), "no hay otra");
        assert_eq!(random(&folder("rand-empty", &[]), &current, 1), None);
    }
}
