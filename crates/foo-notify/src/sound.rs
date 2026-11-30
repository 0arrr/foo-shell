//! El sonido de las notificaciones (los hints `sound-name` y `sound-file` de la especificación).
//!
//! foo no trae un reproductor: usa el que haya instalado (`pw-play`, `paplay` o `canberra-gtk-play`).
//! Si no hay ninguno, la notificación se muestra igual, en silencio. Nunca se pasa nada por una
//! `shell`: se arma una lista de argumentos. Decisiones: `docs/adr/0027-notificaciones-mas.md`.

use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::thread;

/// Qué sonar.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Sound {
    /// Un nombre del tema de sonidos de freedesktop (`message-new-instant`, `dialog-warning`...).
    Name(String),
    /// Un archivo de audio (ruta completa).
    File(PathBuf),
}

/// Extensiones de audio que se aceptan.
const EXTENSIONS: [&str; 5] = ["oga", "ogg", "wav", "flac", "mp3"];

/// Un nombre de sonido válido: letras, números, `-`, `_` y `.`, sin rutas.
pub fn clean_name(name: &str) -> Option<Sound> {
    let ok = !name.is_empty()
        && name.len() <= 64
        && !name.starts_with('.')
        && name.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.'));
    ok.then(|| Sound::Name(name.to_string()))
}

/// Un archivo de audio válido: ruta completa, de una extensión conocida y que existe.
pub fn clean_file(path: &str) -> Option<Sound> {
    let path = Path::new(path.strip_prefix("file://").unwrap_or(path));
    let known = path
        .extension()
        .and_then(|e| e.to_str())
        .is_some_and(|e| EXTENSIONS.contains(&e.to_ascii_lowercase().as_str()));
    (path.is_absolute() && path.as_os_str().len() <= 1000 && known && path.is_file())
        .then(|| Sound::File(path.to_path_buf()))
}

/// Dónde buscar programas y sonidos.
#[derive(Debug, Clone, Default)]
pub struct Env {
    /// Carpetas con programas (el `PATH`).
    pub bin_dirs: Vec<PathBuf>,
    /// Carpetas `sounds` (`$XDG_DATA_HOME/sounds` y las de `$XDG_DATA_DIRS`).
    pub sound_dirs: Vec<PathBuf>,
}

impl Env {
    pub fn system() -> Env {
        let bin_dirs =
            std::env::var_os("PATH").map(|p| std::env::split_paths(&p).collect()).unwrap_or_default();
        let mut sound_dirs = Vec::new();
        let data_home = std::env::var_os("XDG_DATA_HOME")
            .map(PathBuf::from)
            .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".local/share")));
        sound_dirs.extend(data_home.map(|d| d.join("sounds")));
        let data_dirs =
            std::env::var("XDG_DATA_DIRS").unwrap_or_else(|_| "/usr/local/share:/usr/share".to_string());
        sound_dirs
            .extend(data_dirs.split(':').filter(|d| !d.is_empty()).map(|d| PathBuf::from(d).join("sounds")));
        Env { bin_dirs, sound_dirs }
    }

    fn program(&self, name: &str) -> Option<PathBuf> {
        self.bin_dirs.iter().map(|d| d.join(name)).find(|p| p.is_file())
    }

    /// El archivo de un sonido del tema: `<sounds>/<tema>/stereo/<nombre>.<ext>`, con `freedesktop`
    /// primero.
    fn themed_file(&self, name: &str) -> Option<PathBuf> {
        for dir in &self.sound_dirs {
            let mut themes: Vec<PathBuf> = std::fs::read_dir(dir)
                .map(|entries| entries.flatten().map(|e| e.path()).filter(|p| p.is_dir()).collect())
                .unwrap_or_default();
            themes.sort_by_key(|p| (p.file_name().map_or(true, |n| n != "freedesktop"), p.clone()));
            for theme in themes {
                for ext in ["oga", "ogg", "wav"] {
                    let file = theme.join("stereo").join(format!("{name}.{ext}"));
                    if file.is_file() {
                        return Some(file);
                    }
                }
            }
        }
        None
    }
}

/// El programa y sus argumentos para sonar `sound` al `volume` por ciento (0 a 100), o `None` si
/// no hay con qué o el volumen es 0. Al 100 no se pasa ningún argumento de volumen.
pub fn command(sound: &Sound, env: &Env, volume: u8) -> Option<Vec<String>> {
    let volume = volume.min(100);
    if volume == 0 {
        return None;
    }
    let level = f64::from(volume) / 100.0;
    let text = |p: &Path| p.display().to_string();
    let file_player = |file: &Path| {
        // Cada reproductor pide el volumen a su manera: `pw-play` de 0 a 1, `paplay` de 0 a 65536
        // y `canberra-gtk-play` en decibeles.
        if let Some(program) = env.program("pw-play") {
            let mut argv = vec![text(&program)];
            if volume < 100 {
                argv.push(format!("--volume={level:.2}"));
            }
            argv.push(text(file));
            return Some(argv);
        }
        if let Some(program) = env.program("paplay") {
            let mut argv = vec![text(&program)];
            if volume < 100 {
                argv.push(format!("--volume={}", (level * 65536.0).round() as u32));
            }
            argv.push(text(file));
            return Some(argv);
        }
        env.program("canberra-gtk-play").map(|p| {
            let mut argv = vec![text(&p)];
            if volume < 100 {
                argv.push(format!("--volume={:.1}", 20.0 * level.log10()));
            }
            argv.extend(["-f".to_string(), text(file)]);
            argv
        })
    };
    match sound {
        Sound::File(file) => file_player(file),
        Sound::Name(name) => match env.themed_file(name) {
            Some(file) => file_player(&file),
            None => env.program("canberra-gtk-play").map(|p| {
                let mut argv = vec![text(&p)];
                if volume < 100 {
                    argv.push(format!("--volume={:.1}", 20.0 * level.log10()));
                }
                argv.extend(["-i".to_string(), name.clone()]);
                argv
            }),
        },
    }
}

/// Cuántos sonidos suenan a la vez como máximo: una ráfaga de avisos no llena el sistema de
/// procesos.
const MAX_AT_ONCE: usize = 3;

static PLAYING: AtomicUsize = AtomicUsize::new(0);

/// Suena `sound` sin esperar. Si no hay reproductor, o ya suenan muchos, no hace nada.
pub fn play(sound: &Sound, env: &Env, volume: u8) {
    let Some(argv) = command(sound, env, volume) else { return };
    if PLAYING.fetch_add(1, Ordering::SeqCst) >= MAX_AT_ONCE {
        PLAYING.fetch_sub(1, Ordering::SeqCst);
        return;
    }
    let spawned = Command::new(&argv[0])
        .args(&argv[1..])
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn();
    match spawned {
        Ok(mut child) => {
            // Se espera en un hilo aparte para no dejar procesos zombi.
            thread::spawn(move || {
                let _ = child.wait();
                PLAYING.fetch_sub(1, Ordering::SeqCst);
            });
        }
        Err(_) => {
            PLAYING.fetch_sub(1, Ordering::SeqCst);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    fn temp(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("foo-sound-test-{}-{name}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn touch(path: &Path) {
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, b"x").unwrap();
    }

    #[test]
    fn only_plain_names_and_real_audio_files_are_accepted() {
        assert_eq!(clean_name("message-new-instant"), Some(Sound::Name("message-new-instant".into())));
        for bad in ["", "../x", "a/b", "a b", ".oculto", "a;rm", &"a".repeat(65)] {
            assert_eq!(clean_name(bad), None, "{bad:?}");
        }
        let dir = temp("clean");
        let ogg = dir.join("a.OGG");
        touch(&ogg);
        touch(&dir.join("b.txt"));
        assert_eq!(clean_file(ogg.to_str().unwrap()), Some(Sound::File(ogg.clone())));
        assert_eq!(clean_file(&format!("file://{}", ogg.display())), Some(Sound::File(ogg)));
        for bad in [dir.join("b.txt"), dir.join("no-existe.ogg"), dir.clone()] {
            assert_eq!(clean_file(bad.to_str().unwrap()), None, "{bad:?}");
        }
        assert_eq!(clean_file("relativo.ogg"), None);
    }

    #[test]
    fn a_named_sound_is_looked_up_in_the_theme_and_played_with_what_is_installed() {
        let root = temp("themed");
        let (bin, data) = (root.join("bin"), root.join("share"));
        touch(&data.join("sounds/freedesktop/stereo/message.oga"));
        touch(&data.join("sounds/otro/stereo/message.oga"));
        touch(&data.join("sounds/otro/stereo/solo-otro.wav"));
        let env = Env { bin_dirs: vec![bin.clone()], sound_dirs: vec![data.join("sounds")] };
        // Sin ningún reproductor: en silencio.
        assert_eq!(command(&Sound::Name("message".into()), &env, 100), None);
        // Con canberra solo, un nombre sin archivo se pide por nombre.
        touch(&bin.join("canberra-gtk-play"));
        let canberra = bin.join("canberra-gtk-play").display().to_string();
        let themed = data.join("sounds/freedesktop/stereo/message.oga").display().to_string();
        assert_eq!(
            command(&Sound::Name("message".into()), &env, 100),
            Some(vec![canberra.clone(), "-f".into(), themed.clone()])
        );
        assert_eq!(
            command(&Sound::Name("no-hay".into()), &env, 100),
            Some(vec![canberra.clone(), "-i".into(), "no-hay".into()])
        );
        // Con paplay y pw-play, gana pw-play; y el tema `freedesktop` va primero.
        touch(&bin.join("paplay"));
        let paplay = bin.join("paplay").display().to_string();
        assert_eq!(
            command(&Sound::Name("message".into()), &env, 100),
            Some(vec![paplay.clone(), themed.clone()])
        );
        touch(&bin.join("pw-play"));
        let pw = bin.join("pw-play").display().to_string();
        assert_eq!(command(&Sound::Name("message".into()), &env, 100), Some(vec![pw.clone(), themed]));
        // Un sonido que solo está en otro tema se encuentra igual.
        let other = data.join("sounds/otro/stereo/solo-otro.wav").display().to_string();
        assert_eq!(command(&Sound::Name("solo-otro".into()), &env, 100), Some(vec![pw, other]));
        // Un archivo se toca tal cual.
        let file = root.join("a.wav");
        touch(&file);
        assert_eq!(
            command(&Sound::File(file.clone()), &env, 100).unwrap().last().unwrap(),
            &file.display().to_string()
        );
    }

    #[test]
    fn the_volume_is_passed_the_way_each_player_wants_it() {
        let root = temp("volume");
        let (bin, data) = (root.join("bin"), root.join("share"));
        touch(&data.join("sounds/freedesktop/stereo/message.oga"));
        let themed = data.join("sounds/freedesktop/stereo/message.oga").display().to_string();
        let env = Env { bin_dirs: vec![bin.clone()], sound_dirs: vec![data.join("sounds")] };
        let name = Sound::Name("message".into());
        let dir = |n: &str| bin.join(n).display().to_string();
        // pw-play: de 0 a 1. Al 100 % no se pasa nada; al 0 no suena.
        touch(&bin.join("pw-play"));
        assert_eq!(
            command(&name, &env, 50),
            Some(vec![dir("pw-play"), "--volume=0.50".into(), themed.clone()])
        );
        assert_eq!(command(&name, &env, 100), Some(vec![dir("pw-play"), themed.clone()]));
        assert_eq!(command(&name, &env, 0), None);
        assert_eq!(command(&name, &env, 250), Some(vec![dir("pw-play"), themed.clone()]), "se acota a 100");
        // paplay: de 0 a 65536.
        fs::remove_file(bin.join("pw-play")).unwrap();
        touch(&bin.join("paplay"));
        assert_eq!(
            command(&name, &env, 25),
            Some(vec![dir("paplay"), "--volume=16384".into(), themed.clone()])
        );
        // canberra: decibeles (la mitad del volumen son unos -6 dB).
        fs::remove_file(bin.join("paplay")).unwrap();
        touch(&bin.join("canberra-gtk-play"));
        assert_eq!(
            command(&name, &env, 50),
            Some(vec![dir("canberra-gtk-play"), "--volume=-6.0".into(), "-f".into(), themed])
        );
        assert_eq!(
            command(&Sound::Name("no-hay".into()), &env, 50),
            Some(vec![dir("canberra-gtk-play"), "--volume=-6.0".into(), "-i".into(), "no-hay".into()])
        );
    }

    #[test]
    fn playing_without_a_player_does_nothing_and_does_not_leak_slots() {
        let env = Env::default();
        for _ in 0..10 {
            play(&Sound::Name("x".into()), &env, 100);
        }
        assert_eq!(PLAYING.load(Ordering::SeqCst), 0);
    }
}
