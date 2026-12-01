//! El mezclador: las salidas y entradas de audio (para elegir cuál se usa) y el volumen de cada
//! aplicación que está sonando.
//!
//! Habla con `pactl` (de `libpulse`, que en un escritorio con PipeWire atiende `pipewire-pulse`) y
//! no con `wpctl`, porque `pactl -f json` da todo en un formato estable y `wpctl` solo da texto para
//! personas. El volumen y el silencio de la salida y del micrófono predeterminados siguen en
//! [`crate::audio`] (`wpctl`). Decisión: docs/adr/0011-settings-system-backend.md.

use std::time::Duration;

use foo_i18n::t;
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::exec::{run, run_checked};
use crate::{Error, Result};

const WRITE_TIMEOUT: Duration = Duration::from_secs(3);
/// El volumen de `pactl` que es el 100 %.
const NORM: f64 = 65536.0;

/// Una salida (parlantes, auriculares, HDMI) o una entrada (micrófono).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Device {
    /// El índice de PulseAudio/PipeWire: cambia si el dispositivo se desconecta y vuelve.
    pub id: u32,
    /// El nombre del nodo (`alsa_output.pci-0000_00_1f.3.analog-stereo`): no cambia.
    pub name: String,
    /// El nombre para personas (`Audio interno Estéreo analógico`).
    pub description: String,
    /// Es la predeterminada (la que se usa).
    pub default: bool,
    /// Volumen en porcentaje (el promedio de los canales; puede pasar de 100).
    pub volume: u32,
    pub muted: bool,
}

/// Una aplicación que está sonando (un *sink input*).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct App {
    /// El índice del flujo: es lo que se le pasa a `foo audio app <id> ...`. Cambia cada vez que la
    /// aplicación vuelve a abrir el audio.
    pub id: u32,
    /// El nombre de la aplicación (`Firefox`).
    pub name: String,
    /// El ícono que pide (`firefox`), si lo dice.
    pub icon: Option<String>,
    /// El ejecutable (`firefox`), si se sabe: sirve para buscar un ícono cuando no dice cuál.
    pub binary: Option<String>,
    /// Lo que está sonando (`media.name`), si lo dice.
    pub media: Option<String>,
    /// Volumen en porcentaje (puede pasar de 100).
    pub volume: u32,
    pub muted: bool,
    /// El `id` de la salida por la que suena.
    pub output: Option<u32>,
}

/// Todo el mezclador: `foo audio --json`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Mixer {
    /// `pactl` está y responde.
    pub available: bool,
    pub outputs: Vec<Device>,
    /// Las entradas, sin los «monitores» de las salidas.
    pub inputs: Vec<Device>,
    pub apps: Vec<App>,
}

fn pactl_json(args: &[&str]) -> Option<Value> {
    let mut full = vec!["-f", "json"];
    full.extend_from_slice(args);
    serde_json::from_str(&run("pactl", &full)?).ok()
}

/// Lee el mezclador. Nunca falla: sin `pactl` queda como no disponible.
pub fn read() -> Mixer {
    let Some(info) = pactl_json(&["info"]) else { return Mixer::default() };
    let default = |key: &str| info.get(key).and_then(Value::as_str).unwrap_or("").to_string();
    let list = |what: &str| pactl_json(&["list", what]).unwrap_or(Value::Array(vec![]));
    Mixer {
        available: true,
        outputs: parse_devices(&list("sinks"), &default("default_sink_name")),
        inputs: parse_devices(&list("sources"), &default("default_source_name")),
        apps: parse_apps(&list("sink-inputs")),
    }
}

/// Promedio de los canales de un `volume` de `pactl -f json`, en porcentaje.
fn volume(v: Option<&Value>) -> u32 {
    let Some(channels) = v.and_then(Value::as_object) else { return 0 };
    let values: Vec<f64> = channels
        .values()
        .filter_map(|c| {
            c.get("value").and_then(Value::as_f64).map(|raw| raw / NORM * 100.0).or_else(|| {
                c.get("value_percent")?.as_str()?.trim_end_matches('%').trim().parse::<f64>().ok()
            })
        })
        .collect();
    if values.is_empty() {
        return 0;
    }
    (values.iter().sum::<f64>() / values.len() as f64).round().clamp(0.0, 1000.0) as u32
}

fn text(v: &Value, key: &str) -> Option<String> {
    v.get(key).and_then(Value::as_str).map(str::trim).filter(|s| !s.is_empty()).map(str::to_string)
}

fn property(v: &Value, key: &str) -> Option<String> {
    v.get("properties").and_then(|p| text(p, key))
}

/// Las salidas o entradas de `pactl -f json list sinks|sources`. Las entradas que son el «monitor»
/// de una salida (lo que suena por ella) no son un micrófono y se descartan.
pub fn parse_devices(list: &Value, default_name: &str) -> Vec<Device> {
    list.as_array()
        .into_iter()
        .flatten()
        .filter(|d| property(d, "device.class").as_deref() != Some("monitor"))
        .filter_map(|d| {
            let name = text(d, "name")?;
            if name.ends_with(".monitor") {
                return None;
            }
            Some(Device {
                id: d.get("index")?.as_u64()? as u32,
                description: text(d, "description").unwrap_or_else(|| name.clone()),
                default: name == default_name,
                volume: volume(d.get("volume")),
                muted: d.get("mute").and_then(Value::as_bool).unwrap_or(false),
                name,
            })
        })
        .collect()
}

/// Las aplicaciones de `pactl -f json list sink-inputs`.
pub fn parse_apps(list: &Value) -> Vec<App> {
    list.as_array()
        .into_iter()
        .flatten()
        .filter_map(|s| {
            let id = s.get("index")?.as_u64()? as u32;
            let binary = property(s, "application.process.binary");
            let media = property(s, "media.name");
            let name = property(s, "application.name")
                .or_else(|| binary.clone())
                .or_else(|| media.clone())
                .unwrap_or_else(|| format!("#{id}"));
            Some(App {
                id,
                name,
                icon: property(s, "application.icon_name"),
                binary,
                media,
                volume: volume(s.get("volume")),
                muted: s.get("mute").and_then(Value::as_bool).unwrap_or(false),
                output: s.get("sink").and_then(Value::as_u64).map(|n| n as u32),
            })
        })
        .collect()
}

/// Qué cambiar para usar `target` (un `id` o un `name` de una salida o entrada).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DefaultTarget {
    Output(Device),
    Input(Device),
}

/// Busca la salida o entrada por `id` o por `name`.
pub fn resolve(mixer: &Mixer, target: &str) -> Result<DefaultTarget> {
    let matches = |d: &&Device| d.id.to_string() == target || d.name == target;
    if let Some(d) = mixer.outputs.iter().find(matches) {
        return Ok(DefaultTarget::Output(d.clone()));
    }
    if let Some(d) = mixer.inputs.iter().find(matches) {
        return Ok(DefaultTarget::Input(d.clone()));
    }
    Err(Error::Invalid(t!("system-audio-device-not-found", device = target)))
}

/// Los argumentos de `pactl` para que `target` pase a ser la predeterminada. Va por nombre: el
/// índice puede haber cambiado desde que se leyó.
pub fn default_args(target: &DefaultTarget) -> Vec<&str> {
    match target {
        DefaultTarget::Output(d) => vec!["set-default-sink", &d.name],
        DefaultTarget::Input(d) => vec!["set-default-source", &d.name],
    }
}

/// Usa la salida o entrada `target` (un `id` o un `name`). Las aplicaciones que suenan se mudan
/// solas (PipeWire). Devuelve cuál quedó.
pub fn set_default(target: &str) -> Result<Device> {
    let mixer = read();
    if !mixer.available {
        return Err(Error::Unavailable(t!("system-tool-missing", tool = "pactl", what = "PipeWire")));
    }
    let chosen = resolve(&mixer, target)?;
    pactl(&default_args(&chosen))?;
    Ok(match chosen {
        DefaultTarget::Output(d) | DefaultTarget::Input(d) => Device { default: true, ..d },
    })
}

/// Los argumentos de `pactl` para fijar el volumen de una aplicación (0 a 150 %).
pub fn app_volume_args(id: u32, percent: u32) -> Vec<String> {
    vec!["set-sink-input-volume".into(), id.to_string(), format!("{}%", percent.min(150))]
}

/// Los argumentos de `pactl` para silenciar una aplicación (`Some(true)`), quitarle el silencio o
/// alternar (`None`).
pub fn app_mute_args(id: u32, muted: Option<bool>) -> Vec<String> {
    let value = match muted {
        Some(true) => "1",
        Some(false) => "0",
        None => "toggle",
    };
    vec!["set-sink-input-mute".into(), id.to_string(), value.into()]
}

/// Fija el volumen de una aplicación, en porcentaje (0 a 150).
pub fn set_app_volume(id: u32, percent: u32) -> Result<()> {
    pactl(&app_volume_args(id, percent))
}

/// Silencia una aplicación: `Some(true)` silencia, `Some(false)` quita el silencio, `None` alterna.
pub fn set_app_muted(id: u32, muted: Option<bool>) -> Result<()> {
    pactl(&app_mute_args(id, muted))
}

fn pactl<S: AsRef<str>>(args: &[S]) -> Result<()> {
    let args: Vec<&str> = args.iter().map(AsRef::as_ref).collect();
    run_checked("pactl", &args, WRITE_TIMEOUT).map(|_| ()).map_err(|e| e.into_error("pactl", "PipeWire"))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn vol(percent: f64) -> Value {
        let raw = (percent / 100.0 * NORM).round() as u64;
        serde_json::json!({
            "front-left": { "value": raw, "value_percent": format!("{percent}%"), "db": "0.00 dB" },
            "front-right": { "value": raw, "value_percent": format!("{percent}%"), "db": "0.00 dB" }
        })
    }

    // Forma real de `pactl -f json list sinks` y `list sources` en la máquina de desarrollo (recortada:
    // ahí solo hay la salida de prueba de PipeWire); las demás salidas son inventadas con la misma forma.
    fn sinks() -> Value {
        serde_json::json!([
            {
                "index": 1137, "state": "SUSPENDED", "name": "auto_null", "description": "Dummy Output",
                "mute": false, "volume": vol(100.0), "monitor_source": "auto_null.monitor",
                "properties": { "node.name": "auto_null", "media.class": "Audio/Sink" }
            },
            {
                "index": 58, "state": "RUNNING", "name": "alsa_output.pci-0000_0c_00.6.analog-stereo",
                "description": "Audio interno Estéreo analógico", "mute": true, "volume": vol(45.0),
                "properties": { "media.class": "Audio/Sink" }
            }
        ])
    }

    fn sources() -> Value {
        serde_json::json!([
            {
                "index": 1137, "name": "auto_null.monitor", "description": "Monitor of Dummy Output",
                "mute": false, "volume": vol(100.0),
                "properties": { "media.class": "Audio/Sink", "device.class": "monitor" }
            },
            {
                "index": 60, "name": "alsa_input.usb-Blue_Yeti-00.analog-stereo", "description": "Yeti",
                "mute": false, "volume": vol(80.0), "properties": { "media.class": "Audio/Source" }
            }
        ])
    }

    // Forma de `pactl -f json list sink-inputs` (libpulse 17), inventada.
    fn apps() -> Value {
        serde_json::json!([
            {
                "index": 120, "driver": "PipeWire", "sink": 58, "corked": false, "mute": false,
                "volume": vol(70.0),
                "properties": {
                    "application.name": "Firefox", "application.icon_name": "firefox",
                    "application.process.binary": "firefox", "media.name": "YouTube"
                }
            },
            {
                "index": 121, "sink": 58, "mute": true, "volume": vol(100.0),
                "properties": { "application.process.binary": "spotify" }
            },
            { "index": 122, "sink": 58, "mute": false, "volume": {}, "properties": {} }
        ])
    }

    #[test]
    fn reads_outputs_and_inputs_without_monitors() {
        let outputs = parse_devices(&sinks(), "alsa_output.pci-0000_0c_00.6.analog-stereo");
        assert_eq!(outputs.len(), 2);
        assert_eq!(
            (outputs[0].id, outputs[0].description.as_str(), outputs[0].default),
            (1137, "Dummy Output", false)
        );
        assert_eq!((outputs[1].volume, outputs[1].muted, outputs[1].default), (45, true, true));
        let inputs = parse_devices(&sources(), "@DEFAULT_SOURCE@");
        assert_eq!(inputs.len(), 1, "el monitor no es un micrófono");
        assert_eq!(
            (inputs[0].description.as_str(), inputs[0].volume, inputs[0].default),
            ("Yeti", 80, false)
        );
        assert!(parse_devices(&Value::Null, "").is_empty());
    }

    #[test]
    fn reads_the_apps() {
        let list = parse_apps(&apps());
        assert_eq!(list.len(), 3);
        assert_eq!(
            list[0],
            App {
                id: 120,
                name: "Firefox".into(),
                icon: Some("firefox".into()),
                binary: Some("firefox".into()),
                media: Some("YouTube".into()),
                volume: 70,
                muted: false,
                output: Some(58),
            }
        );
        // Sin nombre: el ejecutable; sin nada: el índice.
        assert_eq!((list[1].name.as_str(), list[1].icon.as_deref(), list[1].muted), ("spotify", None, true));
        assert_eq!((list[2].name.as_str(), list[2].volume), ("#122", 0));
    }

    #[test]
    fn json_shape() {
        let mixer = Mixer {
            available: true,
            outputs: parse_devices(&sinks(), "auto_null")[..1].to_vec(),
            inputs: vec![],
            apps: parse_apps(&apps())[1..2].to_vec(),
        };
        assert_eq!(
            serde_json::to_string(&mixer).unwrap(),
            r#"{"available":true,"outputs":[{"id":1137,"name":"auto_null","description":"Dummy Output","default":true,"volume":100,"muted":false}],"inputs":[],"apps":[{"id":121,"name":"spotify","icon":null,"binary":"spotify","media":null,"volume":100,"muted":true,"output":58}]}"#
        );
    }

    #[test]
    fn chooses_the_default_by_id_or_name() {
        foo_i18n::set_language("es");
        let mixer = Mixer {
            available: true,
            outputs: parse_devices(&sinks(), "auto_null"),
            inputs: parse_devices(&sources(), ""),
            apps: vec![],
        };
        let out = resolve(&mixer, "58").unwrap();
        assert_eq!(default_args(&out), ["set-default-sink", "alsa_output.pci-0000_0c_00.6.analog-stereo"]);
        let input = resolve(&mixer, "alsa_input.usb-Blue_Yeti-00.analog-stereo").unwrap();
        assert_eq!(default_args(&input), ["set-default-source", "alsa_input.usb-Blue_Yeti-00.analog-stereo"]);
        // El monitor no se puede elegir como micrófono.
        assert!(matches!(resolve(&mixer, "auto_null.monitor"), Err(Error::Invalid(_))));
        assert!(resolve(&mixer, "99").is_err());
    }

    #[test]
    fn pactl_arguments_for_apps() {
        assert_eq!(app_volume_args(120, 40), ["set-sink-input-volume", "120", "40%"]);
        assert_eq!(app_volume_args(120, 300), ["set-sink-input-volume", "120", "150%"]);
        assert_eq!(app_mute_args(7, Some(true)), ["set-sink-input-mute", "7", "1"]);
        assert_eq!(app_mute_args(7, Some(false)), ["set-sink-input-mute", "7", "0"]);
        assert_eq!(app_mute_args(7, None), ["set-sink-input-mute", "7", "toggle"]);
    }
}
