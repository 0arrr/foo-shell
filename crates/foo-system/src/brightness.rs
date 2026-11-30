//! Brillo de la pantalla, de `/sys/class/backlight` (la interfaz del kernel).
//!
//! Se lee directo de `sysfs`. Cambiarlo necesita permisos que un usuario común no tiene sobre
//! `/sys`, así que se le pide a `logind` (`SetBrightness` de la sesión, por `busctl`: es lo que
//! usan `brightnessctl` y los escritorios y no necesita ser root). Si `logind` no puede, se prueba
//! escribir directo en `sysfs` (sirve con una regla de `udev` o si el usuario está en el grupo que la
//! da).
//!
//! La ruta se puede cambiar con `FOO_BACKLIGHT_DIR`, que sirve para probar con un árbol simulado;
//! en ese modo se escribe siempre directo, sin tocar `logind`.
//!
//! **Nunca se baja de 1 %**: con 0 muchos paneles se apagan del todo y la persona se queda sin
//! pantalla para volver a subirlo.

use std::fs;
use std::path::{Path, PathBuf};
use std::time::Duration;

use foo_i18n::t;
use serde::{Deserialize, Serialize};

use crate::exec::run_checked;
use crate::{Error, Result};

/// El brillo más bajo que se fija, en porcentaje.
pub const MIN_PERCENT: u32 = 1;

/// Límite de tiempo de la llamada a `logind`.
const LOGIND_TIMEOUT: Duration = Duration::from_secs(3);

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Brightness {
    /// Hay una pantalla con brillo regulable (una notebook, un monitor integrado).
    pub available: bool,
    /// Brillo en porcentaje (1 a 100).
    pub percent: u32,
    /// El dispositivo de `/sys/class/backlight` (por ejemplo `intel_backlight`).
    pub device: Option<String>,
}

fn root() -> (PathBuf, bool) {
    match std::env::var_os("FOO_BACKLIGHT_DIR") {
        Some(dir) => (PathBuf::from(dir), true),
        None => (PathBuf::from("/sys/class/backlight"), false),
    }
}

/// Un dispositivo de retroiluminación.
#[derive(Debug)]
struct Device {
    name: String,
    dir: PathBuf,
    max: u64,
    current: u64,
    /// Cuál conviene más: 0 `raw` (el panel directo), 1 `platform`, 2 `firmware` (ACPI), 3 otro.
    rank: u8,
}

fn number(dir: &Path, name: &str) -> Option<u64> {
    fs::read_to_string(dir.join(name)).ok()?.trim().parse().ok()
}

/// El dispositivo que se usa: si hay varios (es común: `intel_backlight` y `acpi_video0`), el de
/// tipo `raw` primero, después `platform` y al final `firmware`, y a igual tipo el de nombre menor.
fn pick(dir: &Path) -> Option<Device> {
    let mut found: Vec<Device> = fs::read_dir(dir)
        .ok()?
        .flatten()
        .filter_map(|entry| {
            let path = entry.path();
            let max = number(&path, "max_brightness").filter(|m| *m > 0)?;
            // `actual_brightness` es lo que el panel tiene de verdad; si no está, `brightness`.
            let current = number(&path, "actual_brightness").or_else(|| number(&path, "brightness"))?;
            let kind = fs::read_to_string(path.join("type")).unwrap_or_default();
            let rank = match kind.trim() {
                "raw" => 0,
                "platform" => 1,
                "firmware" => 2,
                _ => 3,
            };
            Some(Device {
                name: entry.file_name().to_string_lossy().into_owned(),
                dir: path,
                max,
                current: current.min(max),
                rank,
            })
        })
        .collect();
    found.sort_by(|a, b| a.rank.cmp(&b.rank).then_with(|| a.name.cmp(&b.name)));
    found.into_iter().next()
}

/// El porcentaje (redondeado) de `current` sobre `max`, de 1 a 100.
fn percent_of(current: u64, max: u64) -> u32 {
    (((current * 100 + max / 2) / max) as u32).clamp(MIN_PERCENT, 100)
}

/// El valor crudo de un porcentaje. Nunca 0: ver [`MIN_PERCENT`].
fn raw_of(percent: u32, max: u64) -> u64 {
    ((u64::from(percent.clamp(MIN_PERCENT, 100)) * max + 50) / 100).max(1)
}

pub fn read() -> Brightness {
    read_from(&root().0)
}

/// Lee el árbol de `backlight` en `dir`.
pub fn read_from(dir: &Path) -> Brightness {
    match pick(dir) {
        Some(d) => {
            Brightness { available: true, percent: percent_of(d.current, d.max), device: Some(d.name) }
        }
        None => Brightness::default(),
    }
}

/// Fija el brillo en porcentaje (se acota de 1 a 100).
pub fn set_percent(percent: u32) -> Result<()> {
    let (dir, simulated) = root();
    set_percent_in(&dir, percent, !simulated)
}

/// Sube (`delta` positivo) o baja el brillo esa cantidad de puntos, sin pasar de 1 % ni de 100 %.
pub fn change(delta: i32) -> Result<()> {
    let (dir, simulated) = root();
    change_in(&dir, delta, !simulated)
}

/// Como [`change`], sobre el árbol de `dir`.
pub fn change_in(dir: &Path, delta: i32, logind: bool) -> Result<()> {
    let device = pick(dir).ok_or_else(no_device)?;
    let now = i64::from(percent_of(device.current, device.max));
    let next = (now + i64::from(delta)).clamp(i64::from(MIN_PERCENT), 100) as u32;
    set_percent_in(dir, next, logind)
}

fn no_device() -> Error {
    Error::Unavailable(t!("system-brightness-no-device"))
}

/// Fija el brillo del dispositivo elegido en `dir`. Con `logind`, se lo pide primero a `logind`.
pub fn set_percent_in(dir: &Path, percent: u32, logind: bool) -> Result<()> {
    let device = pick(dir).ok_or_else(no_device)?;
    let raw = raw_of(percent, device.max);

    let mut logind_error = None;
    if logind {
        let value = raw.to_string();
        let args = [
            "--system",
            "call",
            "org.freedesktop.login1",
            "/org/freedesktop/login1/session/auto",
            "org.freedesktop.login1.Session",
            "SetBrightness",
            "ssu",
            "backlight",
            &device.name,
            &value,
        ];
        match run_checked("busctl", &args, LOGIND_TIMEOUT) {
            Ok(_) => return Ok(()),
            Err(e) => logind_error = Some(e.into_error("busctl", "systemd-logind").to_string()),
        }
    }
    // Escribir directo: sirve con una regla de udev o en el modo de pruebas.
    let file = device.dir.join("brightness");
    fs::write(&file, raw.to_string()).map_err(|e| {
        let (path, error) = (file.display().to_string(), e.to_string());
        let Some(logind) = logind_error else {
            return Error::Failed(t!("system-brightness-write-failed", path = path, error = error));
        };
        Error::Failed(t!("system-brightness-both-failed", logind_error = logind, path = path, error = error))
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicUsize, Ordering};

    /// Un árbol de `backlight` simulado: `(nombre, tipo, brillo, máximo)`.
    fn tree(devices: &[(&str, &str, u64, u64)]) -> PathBuf {
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        let n = NEXT.fetch_add(1, Ordering::SeqCst);
        let dir = std::env::temp_dir().join(format!("foo-brightness-test-{}-{n}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        for (name, kind, now, max) in devices {
            let d = dir.join(name);
            fs::create_dir_all(&d).unwrap();
            fs::write(d.join("type"), format!("{kind}\n")).unwrap();
            fs::write(d.join("brightness"), format!("{now}\n")).unwrap();
            fs::write(d.join("max_brightness"), format!("{max}\n")).unwrap();
        }
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn raw(dir: &Path, name: &str) -> String {
        fs::read_to_string(dir.join(name).join("brightness")).unwrap().trim().to_string()
    }

    #[test]
    fn reads_the_percent_of_the_only_device() {
        let dir = tree(&[("intel_backlight", "raw", 48000, 96000)]);
        let b = read_from(&dir);
        assert_eq!(b, Brightness { available: true, percent: 50, device: Some("intel_backlight".into()) });
    }

    #[test]
    fn no_devices_means_not_available() {
        assert_eq!(read_from(&tree(&[])), Brightness::default());
        assert_eq!(read_from(Path::new("/no/existe/backlight")), Brightness::default());
        // Un dispositivo sin máximo o ilegible no cuenta.
        let dir = tree(&[("roto", "raw", 5, 0)]);
        assert!(!read_from(&dir).available);
        fs::create_dir_all(dir.join("vacio")).unwrap();
        assert!(!read_from(&dir).available);
    }

    #[test]
    fn prefers_the_raw_panel_over_platform_and_firmware() {
        let dir = tree(&[
            ("acpi_video0", "firmware", 10, 20),
            ("nvidia_wmi_ec_backlight", "platform", 5, 100),
            ("intel_backlight", "raw", 30, 100),
        ]);
        assert_eq!(read_from(&dir).device.as_deref(), Some("intel_backlight"));
        // Sin raw, platform; sin platform, firmware.
        let dir = tree(&[("acpi_video0", "firmware", 10, 20), ("x", "platform", 5, 100)]);
        assert_eq!(read_from(&dir).device.as_deref(), Some("x"));
        let dir = tree(&[("acpi_video0", "firmware", 10, 20)]);
        assert_eq!(read_from(&dir).device.as_deref(), Some("acpi_video0"));
        // A igual tipo, el nombre menor (el resultado no depende del orden del disco).
        let dir = tree(&[("b_bl", "raw", 1, 10), ("a_bl", "raw", 2, 10)]);
        assert_eq!(read_from(&dir).device.as_deref(), Some("a_bl"));
    }

    #[test]
    fn actual_brightness_wins_over_the_requested_one() {
        // Algunos paneles tardan en llegar al valor pedido: `actual_brightness` es la verdad.
        let dir = tree(&[("bl", "raw", 100, 100)]);
        fs::write(dir.join("bl").join("actual_brightness"), "40\n").unwrap();
        assert_eq!(read_from(&dir).percent, 40);
    }

    #[test]
    fn percent_rounds_and_never_leaves_one_to_one_hundred() {
        assert_eq!(percent_of(0, 100), 1, "0 se muestra como el mínimo, no como apagado");
        assert_eq!(percent_of(1, 255), 1);
        assert_eq!(percent_of(128, 255), 50);
        assert_eq!(percent_of(255, 255), 100);
        assert_eq!(percent_of(300, 255), 100, "un valor por encima del máximo se acota");
        assert_eq!(percent_of(7, 7), 100);
    }

    #[test]
    fn raw_values_are_never_zero() {
        assert_eq!(raw_of(1, 100), 1);
        assert_eq!(raw_of(1, 7), 1, "con un máximo chico el 1 % igual no es 0");
        assert_eq!(raw_of(0, 255), 3, "0 se sube al mínimo (1 %)");
        assert_eq!(raw_of(100, 255), 255);
        assert_eq!(raw_of(500, 255), 255, "más de 100 se acota");
        assert_eq!(raw_of(50, 96000), 48000);
    }

    #[test]
    fn setting_writes_the_raw_value_directly_without_logind() {
        let dir = tree(&[("intel_backlight", "raw", 10, 1000)]);
        set_percent_in(&dir, 25, false).unwrap();
        assert_eq!(raw(&dir, "intel_backlight"), "250");
        assert_eq!(read_from(&dir).percent, 25);
        // Nunca 0.
        set_percent_in(&dir, 0, false).unwrap();
        assert_eq!(raw(&dir, "intel_backlight"), "10");
        set_percent_in(&dir, 100, false).unwrap();
        assert_eq!(raw(&dir, "intel_backlight"), "1000");
    }

    #[test]
    fn setting_without_a_device_is_an_unavailable_error() {
        foo_i18n::set_language("es");
        let err = set_percent_in(&tree(&[]), 50, false).unwrap_err();
        assert!(matches!(err, Error::Unavailable(_)), "{err}");
        assert!(err.to_string().contains("brillo regulable"));
    }

    #[test]
    fn a_device_that_cannot_be_written_explains_why() {
        let dir = tree(&[("bl", "raw", 10, 100)]);
        // Un directorio en lugar del archivo: escribir falla en cualquier usuario, también root.
        fs::remove_file(dir.join("bl").join("brightness")).unwrap();
        fs::create_dir(dir.join("bl").join("brightness")).unwrap();
        fs::write(dir.join("bl").join("actual_brightness"), "10\n").unwrap();
        foo_i18n::set_language("es");
        let err = set_percent_in(&dir, 50, false).unwrap_err();
        assert!(matches!(err, Error::Failed(_)));
        assert!(err.to_string().contains("no pude cambiar el brillo"), "{err}");
    }

    #[test]
    fn relative_changes_clamp_at_both_ends() {
        let dir = tree(&[("bl", "raw", 50, 100)]);
        let change = |delta| change_in(&dir, delta, false).unwrap();
        change(10);
        assert_eq!(raw(&dir, "bl"), "60");
        change(-5);
        assert_eq!(raw(&dir, "bl"), "55");
        change(500);
        assert_eq!(raw(&dir, "bl"), "100", "no pasa de 100");
        change(5);
        assert_eq!(raw(&dir, "bl"), "100", "seguir subiendo en el tope no es un error");
        change(-500);
        assert_eq!(raw(&dir, "bl"), "1", "no baja de 1 %: la pantalla no se apaga");
        change(-5);
        assert_eq!(raw(&dir, "bl"), "1");
    }
}
