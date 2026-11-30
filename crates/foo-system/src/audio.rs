//! Audio vía PipeWire (`wpctl`), sobre la salida predeterminada.

use serde::{Deserialize, Serialize};

use std::time::Duration;

use crate::exec::{run, run_checked};
use crate::Result;

const SINK: &str = "@DEFAULT_AUDIO_SINK@";
/// Límite de tiempo de las escrituras.
const WRITE_TIMEOUT: Duration = Duration::from_secs(3);
/// Tope de volumen que acepta `wpctl` (150 %).
const LIMIT: &str = "1.5";

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Audio {
    /// Hay un servidor de audio que responde.
    pub available: bool,
    /// Volumen en porcentaje (puede pasar de 100).
    pub volume: u32,
    pub muted: bool,
    /// Nombre de la salida predeterminada (por ejemplo `JBL Flip 6`).
    pub device: Option<String>,
}

/// Lee volumen y silencio. `None` si no hay servidor de audio.
pub fn read_volume() -> Option<(u32, bool)> {
    parse_volume(&run("wpctl", &["get-volume", SINK])?)
}

/// Nombre de la salida predeterminada.
pub fn read_device() -> Option<String> {
    parse_description(&run("wpctl", &["inspect", SINK])?)
}

pub fn read() -> Audio {
    match read_volume() {
        Some((volume, muted)) => Audio { available: true, volume, muted, device: read_device() },
        None => Audio::default(),
    }
}

/// Fija el volumen en porcentaje (0 a 150).
pub fn set_volume(percent: u32) -> Result<()> {
    let value = format!("{}%", percent.min(150));
    wpctl(&["set-volume", "-l", LIMIT, SINK, &value])
}

/// Sube (`delta` positivo) o baja el volumen esa cantidad de puntos porcentuales.
pub fn change_volume(delta: i32) -> Result<()> {
    let value = format!("{}%{}", delta.unsigned_abs(), if delta >= 0 { '+' } else { '-' });
    wpctl(&["set-volume", "-l", LIMIT, SINK, &value])
}

/// `Some(true)` silencia, `Some(false)` quita el silencio, `None` alterna.
pub fn set_muted(muted: Option<bool>) -> Result<()> {
    let value = match muted {
        Some(true) => "1",
        Some(false) => "0",
        None => "toggle",
    };
    wpctl(&["set-mute", SINK, value])
}

fn wpctl(args: &[&str]) -> Result<()> {
    run_checked("wpctl", args, WRITE_TIMEOUT).map(|_| ()).map_err(|e| e.into_error("wpctl", "PipeWire"))
}

/// `Volume: 0.45` o `Volume: 0.45 [MUTED]`.
pub fn parse_volume(text: &str) -> Option<(u32, bool)> {
    let rest = text.trim().strip_prefix("Volume:")?.trim();
    let number = rest.split_whitespace().next()?;
    let volume = (number.parse::<f64>().ok()? * 100.0).round();
    if !(0.0..=1000.0).contains(&volume) {
        return None;
    }
    Some((volume as u32, rest.contains("[MUTED]")))
}

/// Descripción del nodo en la salida de `wpctl inspect`.
pub fn parse_description(text: &str) -> Option<String> {
    for key in ["node.description", "node.nick", "node.name"] {
        for line in text.lines() {
            let line = line.trim().trim_start_matches('*').trim();
            if let Some(value) = line.strip_prefix(key).and_then(|r| r.trim().strip_prefix('=')) {
                let value = value.trim().trim_matches('"');
                if !value.is_empty() {
                    return Some(value.to_string());
                }
            }
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_volume() {
        assert_eq!(parse_volume("Volume: 0.45\n"), Some((45, false)));
        assert_eq!(parse_volume("Volume: 0.45 [MUTED]\n"), Some((45, true)));
        assert_eq!(parse_volume("Volume: 1.00"), Some((100, false)));
        assert_eq!(parse_volume("Volume: 1.20"), Some((120, false)));
        assert_eq!(parse_volume("Volume: 0.00 [MUTED]"), Some((0, true)));
        assert_eq!(parse_volume("Volume: 0.333"), Some((33, false)));
    }

    #[test]
    fn rejects_garbage() {
        assert_eq!(parse_volume(""), None);
        assert_eq!(parse_volume("Could not connect to PipeWire"), None);
        assert_eq!(parse_volume("Volume: mucho"), None);
    }

    #[test]
    fn parses_description_from_inspect() {
        // Salida real de `wpctl inspect @DEFAULT_AUDIO_SINK@` (recortada).
        let inspect = "id 93, type PipeWire:Interface:Node\n\
            \x20   audio.channels = \"2\"\n\
            \x20 * media.class = \"Audio/Sink\"\n\
            \x20 * node.description = \"Parlante de prueba\"\n\
            \x20 * node.name = \"bluez_output.00_11_22_33_44_55.1\"\n";
        assert_eq!(parse_description(inspect).as_deref(), Some("Parlante de prueba"));
        let only_name = "  * node.name = \"alsa_output.pci-0000\"\n";
        assert_eq!(parse_description(only_name).as_deref(), Some("alsa_output.pci-0000"));
        assert_eq!(parse_description("nada"), None);
    }
}
