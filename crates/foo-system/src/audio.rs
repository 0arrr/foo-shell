//! Audio vía PipeWire (`wpctl`), sobre la salida predeterminada y el micrófono (la entrada
//! predeterminada).

use serde::{Deserialize, Serialize};

use std::time::Duration;

use crate::exec::{run, run_checked};
use crate::Result;

const SINK: &str = "@DEFAULT_AUDIO_SINK@";
const SOURCE: &str = "@DEFAULT_AUDIO_SOURCE@";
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
    /// El micrófono (la entrada predeterminada). Un `food` viejo no lo manda: por eso tiene valor
    /// por defecto.
    #[serde(default)]
    pub mic: Mic,
}

/// El micrófono: la entrada predeterminada de PipeWire.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Mic {
    /// Hay una entrada predeterminada que responde (sin micrófono, `false`).
    pub available: bool,
    /// Volumen en porcentaje (puede pasar de 100).
    pub volume: u32,
    pub muted: bool,
}

/// A qué nodo de PipeWire se le habla.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Target {
    /// La salida predeterminada (parlantes, auriculares).
    Output,
    /// La entrada predeterminada (el micrófono).
    Mic,
}

impl Target {
    fn node(self) -> &'static str {
        match self {
            Target::Output => SINK,
            Target::Mic => SOURCE,
        }
    }
}

/// Lee volumen y silencio. `None` si no hay servidor de audio.
pub fn read_volume() -> Option<(u32, bool)> {
    parse_volume(&run("wpctl", &["get-volume", SINK])?)
}

/// Nombre de la salida predeterminada.
pub fn read_device() -> Option<String> {
    parse_description(&run("wpctl", &["inspect", SINK])?)
}

/// Lee volumen y silencio del micrófono. Sin entrada predeterminada (no hay micrófono), no
/// disponible.
pub fn read_mic() -> Mic {
    match run("wpctl", &["get-volume", SOURCE]).as_deref().and_then(parse_volume) {
        Some((volume, muted)) => Mic { available: true, volume, muted },
        None => Mic::default(),
    }
}

pub fn read() -> Audio {
    let mic = read_mic();
    match read_volume() {
        Some((volume, muted)) => Audio { available: true, volume, muted, device: read_device(), mic },
        None => Audio { mic, ..Audio::default() },
    }
}

/// Fija el volumen de la salida en porcentaje (0 a 150).
pub fn set_volume(percent: u32) -> Result<()> {
    set_volume_of(Target::Output, percent)
}

/// Sube (`delta` positivo) o baja el volumen de la salida esa cantidad de puntos porcentuales.
pub fn change_volume(delta: i32) -> Result<()> {
    change_volume_of(Target::Output, delta)
}

/// Silencia la salida: `Some(true)` silencia, `Some(false)` quita el silencio, `None` alterna.
pub fn set_muted(muted: Option<bool>) -> Result<()> {
    set_muted_of(Target::Output, muted)
}

/// Fija el volumen de `target` en porcentaje (0 a 150).
pub fn set_volume_of(target: Target, percent: u32) -> Result<()> {
    wpctl(&set_volume_args(target, percent))
}

/// Sube (`delta` positivo) o baja el volumen de `target` esa cantidad de puntos porcentuales.
pub fn change_volume_of(target: Target, delta: i32) -> Result<()> {
    wpctl(&change_volume_args(target, delta))
}

/// Silencia `target`: `Some(true)` silencia, `Some(false)` quita el silencio, `None` alterna.
pub fn set_muted_of(target: Target, muted: Option<bool>) -> Result<()> {
    wpctl(&set_muted_args(target, muted))
}

/// Los argumentos de `wpctl` para fijar el volumen (con el tope de 150 %).
pub fn set_volume_args(target: Target, percent: u32) -> Vec<String> {
    let value = format!("{}%", percent.min(150));
    ["set-volume", "-l", LIMIT, target.node(), &value].map(String::from).to_vec()
}

/// Los argumentos de `wpctl` para subir o bajar el volumen (`5%+`, `5%-`).
pub fn change_volume_args(target: Target, delta: i32) -> Vec<String> {
    let value = format!("{}%{}", delta.unsigned_abs(), if delta >= 0 { '+' } else { '-' });
    ["set-volume", "-l", LIMIT, target.node(), &value].map(String::from).to_vec()
}

/// Los argumentos de `wpctl` para silenciar (`1`), quitar el silencio (`0`) o alternar.
pub fn set_muted_args(target: Target, muted: Option<bool>) -> Vec<String> {
    let value = match muted {
        Some(true) => "1",
        Some(false) => "0",
        None => "toggle",
    };
    ["set-mute", target.node(), value].map(String::from).to_vec()
}

fn wpctl(args: &[String]) -> Result<()> {
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    run_checked("wpctl", &args, WRITE_TIMEOUT).map(|_| ()).map_err(|e| e.into_error("wpctl", "PipeWire"))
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
    fn wpctl_arguments_for_output_and_mic() {
        assert_eq!(
            set_volume_args(Target::Output, 40),
            ["set-volume", "-l", "1.5", "@DEFAULT_AUDIO_SINK@", "40%"]
        );
        assert_eq!(
            set_volume_args(Target::Mic, 300),
            ["set-volume", "-l", "1.5", "@DEFAULT_AUDIO_SOURCE@", "150%"],
            "con tope"
        );
        assert_eq!(
            change_volume_args(Target::Mic, 5),
            ["set-volume", "-l", "1.5", "@DEFAULT_AUDIO_SOURCE@", "5%+"]
        );
        assert_eq!(
            change_volume_args(Target::Mic, -10),
            ["set-volume", "-l", "1.5", "@DEFAULT_AUDIO_SOURCE@", "10%-"]
        );
        assert_eq!(set_muted_args(Target::Mic, None), ["set-mute", "@DEFAULT_AUDIO_SOURCE@", "toggle"]);
        assert_eq!(set_muted_args(Target::Output, Some(true)), ["set-mute", "@DEFAULT_AUDIO_SINK@", "1"]);
        assert_eq!(set_muted_args(Target::Mic, Some(false)), ["set-mute", "@DEFAULT_AUDIO_SOURCE@", "0"]);
    }

    #[test]
    fn json_shape_adds_the_mic() {
        let audio = Audio {
            available: true,
            volume: 45,
            muted: false,
            device: None,
            mic: Mic { available: true, volume: 80, muted: true },
        };
        assert_eq!(
            serde_json::to_string(&audio).unwrap(),
            r#"{"available":true,"volume":45,"muted":false,"device":null,"mic":{"available":true,"volume":80,"muted":true}}"#
        );
        // Lo que manda un `food` viejo, sin micrófono.
        let old: Audio =
            serde_json::from_str(r#"{"available":true,"volume":45,"muted":false,"device":null}"#).unwrap();
        assert_eq!(old.mic, Mic::default());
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
