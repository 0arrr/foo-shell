//! Capturas de pantalla (`foo screenshot region|window|screen`): qué se captura y cómo lo hace cada
//! compositor. Decisión: docs/adr/0018-dock-screenshots-lock.md; para personas: docs/screenshots.md.
//!
//! - **niri** tiene las suyas (`screenshot`, `screenshot-screen`, `screenshot-window`, con `path`): la
//!   región se elige con la interfaz de niri y niri mismo copia la imagen al portapapeles. Son
//!   asíncronas: la acción vuelve enseguida y el archivo aparece después ([`Delivery::Pending`]).
//! - **Los demás** (Hyprland y cualquier compositor con `wlr-screencopy`): `grim` captura, `slurp` elige
//!   la región y `wl-copy` la copia. La ventana necesita saber dónde está: solo Hyprland lo dice.

use std::path::Path;
use std::process::{Command, Stdio};

use foo_i18n::t;
use serde::{Deserialize, Serialize};

use crate::{Error, Result};

/// Qué se captura.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Target {
    /// Una región que se elige con el mouse.
    Region,
    /// La ventana enfocada.
    Window,
    /// El monitor enfocado entero.
    Screen,
}

impl Target {
    pub fn from_name(name: &str) -> Option<Target> {
        match name {
            "region" | "area" => Some(Target::Region),
            "window" => Some(Target::Window),
            "screen" | "full" | "output" => Some(Target::Screen),
            _ => None,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Target::Region => "region",
            Target::Window => "window",
            Target::Screen => "screen",
        }
    }
}

/// Cómo quedó la captura.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Delivery {
    /// El archivo ya está escrito; copiarlo al portapapeles es cosa de quien llamó.
    Written,
    /// El compositor la va a escribir y a copiar al portapapeles por su cuenta (niri): el archivo
    /// aparece cuando termina (si se cancela, nunca).
    Pending,
}

/// Una región `x,y wxh` para `grim -g`, a partir de posición y tamaño.
pub fn geometry(x: i64, y: i64, width: i64, height: i64) -> Option<String> {
    (width > 0 && height > 0).then(|| format!("{x},{y} {width}x{height}"))
}

/// Los argumentos de `grim` para escribir `file` (una región o un monitor; nada es todo).
pub fn grim_args(region: Option<&str>, output: Option<&str>, file: &Path) -> Vec<String> {
    let mut args = Vec::new();
    if let Some(region) = region {
        args.extend(["-g".to_string(), region.to_string()]);
    } else if let Some(output) = output {
        args.extend(["-o".to_string(), output.to_string()]);
    }
    args.extend(["-t".to_string(), "png".to_string(), file.display().to_string()]);
    args
}

fn missing(program: &str) -> Error {
    Error::Protocol(t!("compositor-screenshot-tool-missing", program = program))
}

/// Corre `program args` y devuelve lo que escribió en la salida estándar (sin espacios al final).
/// `cancelled` es lo que se devuelve si el programa sale con error sin decir nada (Esc en `slurp`).
fn run(program: &str, args: &[String]) -> Result<String> {
    let out = Command::new(program).args(args).stdin(Stdio::null()).output().map_err(|e| {
        if e.kind() == std::io::ErrorKind::NotFound {
            missing(program)
        } else {
            e.into()
        }
    })?;
    if out.status.success() {
        return Ok(String::from_utf8_lossy(&out.stdout).trim().to_string());
    }
    let stderr = String::from_utf8_lossy(&out.stderr).trim().to_string();
    if stderr.is_empty() || stderr.contains("cancelled") {
        return Err(Error::Protocol(t!("compositor-screenshot-cancelled")));
    }
    Err(Error::Protocol(t!("compositor-screenshot-failed", program = program, reason = stderr)))
}

/// Elige una región con `slurp`.
pub fn slurp() -> Result<String> {
    run("slurp", &[])
}

/// Captura con `grim` (una región o un monitor) y escribe `file`.
pub fn grim(region: Option<&str>, output: Option<&str>, file: &Path) -> Result<()> {
    run("grim", &grim_args(region, output, file)).map(|_| ())
}

/// Lo que hace un compositor sin capturas propias: `slurp` + `grim` para la región, `grim -o` para el
/// monitor enfocado. La ventana necesita su posición: `window` la da (o `None` si no se sabe).
pub fn with_grim(
    target: Target,
    output: Option<&str>,
    window: Option<String>,
    file: &Path,
) -> Result<Delivery> {
    match target {
        Target::Region => {
            let region = slurp()?;
            grim(Some(&region), None, file)?;
        }
        Target::Screen => grim(None, output, file)?,
        Target::Window => {
            let region = window.ok_or_else(|| Error::Protocol(t!("compositor-screenshot-no-window")))?;
            grim(Some(&region), None, file)?;
        }
    }
    Ok(Delivery::Written)
}

/// Copia un PNG al portapapeles con `wl-copy`.
pub fn copy_png(file: &Path) -> Result<()> {
    let input = std::fs::File::open(file)?;
    let status = Command::new("wl-copy")
        .args(["--type", "image/png"])
        .stdin(input)
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .map_err(|e| if e.kind() == std::io::ErrorKind::NotFound { missing("wl-copy") } else { e.into() })?;
    if status.success() {
        Ok(())
    } else {
        Err(Error::Protocol(t!(
            "compositor-screenshot-failed",
            program = "wl-copy",
            reason = status.to_string()
        )))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn targets_have_stable_names_and_aliases() {
        for target in [Target::Region, Target::Window, Target::Screen] {
            assert_eq!(Target::from_name(target.name()), Some(target));
        }
        assert_eq!(Target::from_name("area"), Some(Target::Region));
        assert_eq!(Target::from_name("full"), Some(Target::Screen));
        assert_eq!(Target::from_name("todo"), None);
        assert_eq!(serde_json::to_string(&Target::Window).unwrap(), "\"window\"");
    }

    #[test]
    fn grim_gets_a_region_or_an_output() {
        let file = Path::new("/tmp/a.png");
        assert_eq!(
            grim_args(Some("10,20 30x40"), Some("DP-1"), file),
            ["-g", "10,20 30x40", "-t", "png", "/tmp/a.png"]
        );
        assert_eq!(grim_args(None, Some("DP-1"), file), ["-o", "DP-1", "-t", "png", "/tmp/a.png"]);
        assert_eq!(grim_args(None, None, file), ["-t", "png", "/tmp/a.png"]);
        assert_eq!(geometry(10, 20, 30, 40).as_deref(), Some("10,20 30x40"));
        assert_eq!(geometry(0, 0, 0, 40), None);
    }

    #[test]
    fn a_window_without_position_is_an_error() {
        foo_i18n::set_language("es");
        let err = with_grim(Target::Window, None, None, Path::new("/nonexistent/x.png")).unwrap_err();
        assert!(err.to_string().contains("ventana"), "{err}");
    }
}
