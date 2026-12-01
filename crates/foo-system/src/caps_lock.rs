//! Bloq Mayús: si está activado, de las luces del teclado en `/sys/class/leds` (la interfaz del
//! kernel). El compositor prende la luz `inputN::capslock` de cada teclado cuando se activa, así que
//! alcanza con mirar si alguna está prendida; no hace falta hablar con el compositor.
//!
//! Lo usa el OSD (el cartel «Bloq Mayús activado»). La ruta se puede cambiar con `FOO_LEDS_DIR`, que
//! sirve para probar con un árbol simulado.

use std::fs;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct CapsLock {
    /// Hay al menos un teclado con luz de Bloq Mayús.
    pub available: bool,
    /// Bloq Mayús está activado (la luz de algún teclado está prendida).
    pub on: bool,
}

fn root() -> PathBuf {
    std::env::var_os("FOO_LEDS_DIR").map(PathBuf::from).unwrap_or_else(|| PathBuf::from("/sys/class/leds"))
}

/// Lee el estado. Nunca falla: sin luces de Bloq Mayús queda como no disponible.
pub fn read() -> CapsLock {
    read_from(&root())
}

fn read_from(dir: &Path) -> CapsLock {
    let Ok(entries) = fs::read_dir(dir) else { return CapsLock::default() };
    let mut caps = CapsLock::default();
    for entry in entries.flatten() {
        if !entry.file_name().to_string_lossy().ends_with("::capslock") {
            continue;
        }
        let Ok(text) = fs::read_to_string(entry.path().join("brightness")) else { continue };
        caps.available = true;
        if text.trim().parse::<u32>().is_ok_and(|n| n > 0) {
            caps.on = true;
        }
    }
    caps
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tree(name: &str, leds: &[(&str, &str)]) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("foo-leds-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        for (led, value) in leds {
            fs::create_dir_all(dir.join(led)).unwrap();
            fs::write(dir.join(led).join("brightness"), value).unwrap();
        }
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn any_lit_capslock_led_means_on() {
        let off = tree("off", &[("input6::capslock", "0\n"), ("input6::numlock", "1\n")]);
        assert_eq!(read_from(&off), CapsLock { available: true, on: false });
        let on = tree("on", &[("input6::capslock", "0\n"), ("input7::capslock", "1\n")]);
        assert_eq!(read_from(&on), CapsLock { available: true, on: true });
    }

    #[test]
    fn without_capslock_leds_it_is_unavailable() {
        let none = tree("none", &[("enp9s0-0::lan", "1\n"), ("input6::numlock", "1\n")]);
        assert_eq!(read_from(&none), CapsLock::default());
        assert_eq!(read_from(Path::new("/no/existe")), CapsLock::default());
    }
}
