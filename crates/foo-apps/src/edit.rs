//! `foo edit copy|paste|cut`: copiar, pegar y cortar en la ventana con foco, con los atajos de foo
//! (`Mod+C`, `Mod+V`, `Mod+X`).
//!
//! foo le manda a la aplicación las teclas de siempre con `wtype` (el protocolo de teclado virtual
//! de Wayland): `Ctrl+C`, `Ctrl+V` y `Ctrl+X`. En los terminales esas teclas son otra cosa
//! (`Ctrl+C` interrumpe el programa), así que ahí van con `Shift`: `Ctrl+Shift+C`, `Ctrl+Shift+V` y
//! `Ctrl+Shift+X`.

use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

use foo_i18n::t;

use crate::{Error, Result};

/// Qué se hace con la selección.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EditKey {
    Copy,
    Paste,
    Cut,
}

impl EditKey {
    /// `copy`, `paste` o `cut`.
    pub fn from_name(name: &str) -> Option<EditKey> {
        match name {
            "copy" => Some(EditKey::Copy),
            "paste" => Some(EditKey::Paste),
            "cut" => Some(EditKey::Cut),
            _ => None,
        }
    }

    /// La tecla que va con `Ctrl`.
    fn letter(self) -> &'static str {
        match self {
            EditKey::Copy => "c",
            EditKey::Paste => "v",
            EditKey::Cut => "x",
        }
    }
}

/// Los `app_id` de los terminales conocidos, en minúsculas.
const TERMINAL_APP_IDS: &[&str] = &[
    "foot",
    "footclient",
    "kitty",
    "alacritty",
    "org.wezfurlong.wezterm",
    "com.mitchellh.ghostty",
    "org.gnome.console",
    "org.gnome.terminal",
    "gnome-terminal-server",
    "org.kde.konsole",
    "konsole",
    "xterm",
    "com.gexperts.tilix",
    "terminator",
    "io.elementary.terminal",
    "st",
    "st-256color",
];

/// La ventana con ese `app_id` es un terminal.
pub fn is_terminal(app_id: &str) -> bool {
    let id = app_id.to_ascii_lowercase();
    TERMINAL_APP_IDS.contains(&id.as_str())
}

/// Los argumentos de `wtype`: aprieta los modificadores, la letra y los suelta.
pub fn wtype_args(key: EditKey, terminal: bool) -> Vec<&'static str> {
    if terminal {
        vec!["-M", "ctrl", "-M", "shift", key.letter(), "-m", "shift", "-m", "ctrl"]
    } else {
        vec!["-M", "ctrl", key.letter(), "-m", "ctrl"]
    }
}

/// Manda `key` a la ventana con foco; `terminal` dice si es un terminal (ver [`is_terminal`]).
pub fn send(key: EditKey, terminal: bool, path: &[PathBuf]) -> Result<()> {
    let wtype = path
        .iter()
        .map(|dir| dir.join("wtype"))
        .find(|p| is_executable(p))
        .ok_or_else(|| Error::Launch(t!("apps-edit-no-wtype")))?;
    let mut child = crate::spawn(
        Command::new(&wtype)
            .args(wtype_args(key, terminal))
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null()),
    )
    .map_err(|e| Error::Launch(t!("apps-emoji-run-failed", program = "wtype", error = e.to_string())))?;
    let deadline = Instant::now() + Duration::from_secs(3);
    loop {
        match child.try_wait() {
            Ok(Some(status)) if status.success() => return Ok(()),
            Ok(Some(_)) => return Err(Error::Launch(t!("apps-edit-wtype-failed"))),
            Ok(None) if Instant::now() < deadline => std::thread::sleep(Duration::from_millis(10)),
            _ => {
                let _ = child.kill();
                return Err(Error::Launch(t!("apps-edit-wtype-failed")));
            }
        }
    }
}

fn is_executable(path: &Path) -> bool {
    use std::os::unix::fs::PermissionsExt;
    std::fs::metadata(path).is_ok_and(|m| m.is_file() && m.permissions().mode() & 0o111 != 0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn terminals_get_shift() {
        assert_eq!(wtype_args(EditKey::Copy, false), ["-M", "ctrl", "c", "-m", "ctrl"]);
        assert_eq!(
            wtype_args(EditKey::Paste, true),
            ["-M", "ctrl", "-M", "shift", "v", "-m", "shift", "-m", "ctrl"]
        );
        assert_eq!(wtype_args(EditKey::Cut, false)[2], "x");
    }

    #[test]
    fn knows_the_terminals() {
        assert!(is_terminal("kitty"));
        assert!(is_terminal("Alacritty"));
        assert!(is_terminal("org.wezfurlong.wezterm"));
        assert!(!is_terminal("firefox"));
        assert!(!is_terminal("org.gnome.Nautilus"));
    }

    #[test]
    fn reads_the_names() {
        assert_eq!(EditKey::from_name("cut"), Some(EditKey::Cut));
        assert_eq!(EditKey::from_name("delete"), None);
    }

    #[test]
    fn without_wtype_it_says_so() {
        let dir = std::env::temp_dir().join(format!("foo-edit-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        assert!(matches!(send(EditKey::Copy, false, std::slice::from_ref(&dir)), Err(Error::Launch(_))));
        let _ = std::fs::remove_dir_all(&dir);
    }
}
