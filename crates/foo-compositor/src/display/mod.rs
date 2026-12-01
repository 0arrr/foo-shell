//! Los monitores para la página «Pantalla» de Ajustes: modos, escala, rotación y posición de cada
//! uno, y cómo cambiarlos en caliente.
//!
//! Es un modelo aparte de [`crate::Output`] (que sigue siendo el chico de siempre, el del
//! `Snapshot` y los eventos): este se pide solo cuando hace falta, con `foo display`. Los
//! adaptadores lo arman desde lo que da cada compositor ([`niri`], [`hyprland`]) y aplican los
//! cambios con [`crate::Compositor::configure_output`]. Decisiones:
//! docs/adr/0012-display-settings-and-night-light.md.

pub mod hyprland;
pub mod niri;

use std::fmt;

use foo_i18n::t;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

use crate::{Error, Result};

/// Un monitor con todo lo que muestra la página «Pantalla».
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DisplayOutput {
    /// Nombre del conector (`DP-1`).
    pub name: String,
    pub make: Option<String>,
    pub model: Option<String>,
    /// Marca y modelo juntos, para mostrar.
    pub description: Option<String>,
    pub enabled: bool,
    /// Posición en el espacio lógico (el de las ventanas), en píxeles lógicos.
    pub x: i32,
    pub y: i32,
    /// Tamaño lógico: el del modo dividido por la escala, con ancho y alto cambiados si está rotado
    /// 90° o 270°. Es lo que ocupa en el dibujo de la distribución. `0` si está apagado.
    pub width: u32,
    pub height: u32,
    /// Frecuencia del modo actual, en Hz (`0` si está apagado).
    pub refresh: f64,
    pub scale: f64,
    pub transform: Transform,
    /// El principal: el encendido que está en el origen (0, 0) o, si ninguno, el primero de arriba a
    /// la izquierda. Ningún compositor lo define: es una convención de foo.
    pub primary: bool,
    /// Es el monitor enfocado.
    pub focused: bool,
    pub modes: Vec<Mode>,
}

/// Un modo de video (resolución y frecuencia).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Mode {
    /// En píxeles físicos.
    pub width: u32,
    pub height: u32,
    /// En Hz, con tres decimales como mucho (`143.981`).
    pub refresh: f64,
    pub preferred: bool,
    pub current: bool,
}

impl Mode {
    /// `1920x1080@60.000`: la forma que entienden `niri msg output … mode` y Hyprland.
    pub fn spec(&self) -> String {
        format!("{}x{}@{:.3}", self.width, self.height, self.refresh)
    }
}

/// Rotación (y espejado) de un monitor. En JSON: `"normal"`, `"90"`, `"180"`, `"270"`, `"flipped"`,
/// `"flipped-90"`, `"flipped-180"`, `"flipped-270"`, los mismos nombres que `niri msg output`.
/// Como en niri y Hyprland, se gira en sentido antihorario.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum Transform {
    #[default]
    #[serde(rename = "normal")]
    Normal,
    #[serde(rename = "90")]
    Rotate90,
    #[serde(rename = "180")]
    Rotate180,
    #[serde(rename = "270")]
    Rotate270,
    #[serde(rename = "flipped")]
    Flipped,
    #[serde(rename = "flipped-90")]
    Flipped90,
    #[serde(rename = "flipped-180")]
    Flipped180,
    #[serde(rename = "flipped-270")]
    Flipped270,
}

impl Transform {
    /// En el orden de Hyprland (`transform, 0..7`).
    pub const ALL: [Transform; 8] = [
        Transform::Normal,
        Transform::Rotate90,
        Transform::Rotate180,
        Transform::Rotate270,
        Transform::Flipped,
        Transform::Flipped90,
        Transform::Flipped180,
        Transform::Flipped270,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Transform::Normal => "normal",
            Transform::Rotate90 => "90",
            Transform::Rotate180 => "180",
            Transform::Rotate270 => "270",
            Transform::Flipped => "flipped",
            Transform::Flipped90 => "flipped-90",
            Transform::Flipped180 => "flipped-180",
            Transform::Flipped270 => "flipped-270",
        }
    }

    /// Acepta los nombres de foo y de `niri msg output`, y los del JSON de niri (`Normal`, `_90`,
    /// `Flipped180`), sin importar mayúsculas.
    pub fn from_name(name: &str) -> Option<Transform> {
        let clean: String =
            name.trim().to_ascii_lowercase().chars().filter(|c| !matches!(c, '-' | '_' | ' ')).collect();
        let found = match clean.as_str() {
            "normal" | "0" => Transform::Normal,
            "90" => Transform::Rotate90,
            "180" => Transform::Rotate180,
            "270" => Transform::Rotate270,
            "flipped" => Transform::Flipped,
            "flipped90" => Transform::Flipped90,
            "flipped180" => Transform::Flipped180,
            "flipped270" => Transform::Flipped270,
            _ => return None,
        };
        Some(found)
    }

    /// El número de Hyprland (`transform` en `j/monitors` y en la regla `monitor`).
    pub fn hyprland(self) -> u8 {
        Transform::ALL.iter().position(|t| *t == self).unwrap_or(0) as u8
    }

    pub fn from_hyprland(n: i64) -> Transform {
        usize::try_from(n).ok().and_then(|i| Transform::ALL.get(i).copied()).unwrap_or_default()
    }

    /// Gira 90° o 270°: el ancho y el alto lógicos se cambian.
    pub fn swaps_axes(self) -> bool {
        matches!(
            self,
            Transform::Rotate90 | Transform::Rotate270 | Transform::Flipped90 | Transform::Flipped270
        )
    }
}

impl fmt::Display for Transform {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.name())
    }
}

/// Lo que se pide para un modo: el tamaño y, si se dice, la frecuencia.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ModeRequest {
    pub width: u32,
    pub height: u32,
    pub refresh: Option<f64>,
}

/// Un cambio en un monitor, ya validado contra la lista de ajustes (no contra el monitor: eso es
/// [`resolve`]).
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Change {
    Enabled(bool),
    Scale(f64),
    Mode(ModeRequest),
    Transform(Transform),
    Position(i32, i32),
}

/// Los ajustes que entiende `foo display set`.
pub const SETTINGS: [&str; 5] = ["enabled", "scale", "mode", "transform", "position"];

/// Escalas que se aceptan: las de la página son 1, 1.25, 1.5 y 2; el resto queda para el CLI.
const MIN_SCALE: f64 = 0.5;
const MAX_SCALE: f64 = 4.0;

impl Change {
    /// `setting` es uno de [`SETTINGS`] y `values` lo que sigue en la línea de comandos.
    pub fn parse(setting: &str, values: &[&str]) -> Result<Change> {
        let value = values.join(" ");
        let value = value.as_str();
        let parsed = match (setting, values) {
            ("enabled", [word]) => match word.to_ascii_lowercase().as_str() {
                "on" | "true" | "1" | "yes" => Some(Change::Enabled(true)),
                "off" | "false" | "0" | "no" => Some(Change::Enabled(false)),
                _ => None,
            },
            ("scale", [text]) => parse_scale(text).map(Change::Scale),
            ("mode", [text]) => parse_mode(text).map(Change::Mode),
            ("transform", [text]) => Transform::from_name(text).map(Change::Transform),
            ("position", [x, y]) => match (x.parse::<i32>(), y.parse::<i32>()) {
                (Ok(x), Ok(y)) => Some(Change::Position(x, y)),
                _ => None,
            },
            // También `1920,0` o `1920x0`.
            ("position", [both]) => both
                .split_once([',', 'x'])
                .and_then(|(x, y)| Some(Change::Position(x.trim().parse().ok()?, y.trim().parse().ok()?))),
            ("enabled" | "scale" | "mode" | "transform" | "position", _) => None,
            _ => {
                return Err(Error::InvalidArgument(t!(
                    "compositor-display-setting-unknown",
                    setting = setting,
                    settings = SETTINGS.join(", ")
                )))
            }
        };
        parsed.ok_or_else(|| {
            Error::InvalidArgument(match setting {
                "enabled" => t!("compositor-display-enabled-invalid", value = value),
                "scale" => t!("compositor-display-scale-invalid", value = value),
                "mode" => t!("compositor-display-mode-invalid", value = value),
                "transform" => t!("compositor-display-transform-invalid", value = value),
                _ => t!("compositor-display-position-invalid", value = value),
            })
        })
    }

    /// El nombre del ajuste (uno de [`SETTINGS`]).
    pub fn setting(&self) -> &'static str {
        match self {
            Change::Enabled(_) => "enabled",
            Change::Scale(_) => "scale",
            Change::Mode(_) => "mode",
            Change::Transform(_) => "transform",
            Change::Position(..) => "position",
        }
    }

    /// El valor nuevo, como lo devuelve `--json`.
    pub fn value(&self) -> Value {
        match self {
            Change::Enabled(on) => json!(on),
            Change::Scale(scale) => json!(scale),
            Change::Mode(m) => json!(mode_text(m.width, m.height, m.refresh)),
            Change::Transform(t) => json!(t.name()),
            Change::Position(x, y) => json!({ "x": x, "y": y }),
        }
    }

    /// El valor de este ajuste en `output` (el de antes del cambio), con la misma forma que
    /// [`Change::value`].
    pub fn previous(&self, output: &DisplayOutput) -> Value {
        match self {
            Change::Enabled(_) => json!(output.enabled),
            Change::Scale(_) => json!(output.scale),
            Change::Mode(_) => match output.current_mode() {
                Some(m) => json!(mode_text(m.width, m.height, Some(m.refresh))),
                None => Value::Null,
            },
            Change::Transform(_) => json!(output.transform.name()),
            Change::Position(..) => json!({ "x": output.x, "y": output.y }),
        }
    }
}

/// `1920x1080@60.000`, o `1920x1080` si no hay frecuencia.
fn mode_text(width: u32, height: u32, refresh: Option<f64>) -> String {
    match refresh {
        Some(hz) => format!("{width}x{height}@{hz:.3}"),
        None => format!("{width}x{height}"),
    }
}

/// `1.25`, `125%`.
fn parse_scale(text: &str) -> Option<f64> {
    let text = text.trim();
    let value = match text.strip_suffix('%') {
        Some(percent) => percent.trim().parse::<f64>().ok()? / 100.0,
        None => text.parse::<f64>().ok()?,
    };
    (value.is_finite() && (MIN_SCALE..=MAX_SCALE).contains(&value)).then_some(value)
}

/// `1920x1080`, `1920x1080@60`, `1920x1080@143.981Hz`.
fn parse_mode(text: &str) -> Option<ModeRequest> {
    let text = text.trim();
    let text = text.strip_suffix("Hz").or_else(|| text.strip_suffix("hz")).unwrap_or(text);
    let (size, refresh) = match text.split_once('@') {
        Some((size, hz)) => {
            let hz = hz.trim().parse::<f64>().ok().filter(|hz| hz.is_finite() && *hz > 0.0)?;
            (size, Some(hz))
        }
        None => (text, None),
    };
    let (w, h) = size.split_once('x')?;
    let (width, height) = (w.trim().parse::<u32>().ok()?, h.trim().parse::<u32>().ok()?);
    (width > 0 && height > 0).then_some(ModeRequest { width, height, refresh })
}

impl DisplayOutput {
    pub fn current_mode(&self) -> Option<&Mode> {
        self.modes.iter().find(|m| m.current)
    }
}

/// Redondea a tres decimales (lo que se muestra y lo que se manda).
pub(crate) fn round3(value: f64) -> f64 {
    (value * 1000.0).round() / 1000.0
}

/// Busca el monitor y comprueba que el cambio se puede hacer; devuelve el cambio listo para
/// mandar (un modo, con la frecuencia exacta de la lista del monitor).
///
/// - El monitor tiene que existir.
/// - No se apaga el último monitor encendido: la persona se quedaría sin pantalla.
/// - Un monitor apagado solo se puede encender: los demás ajustes, después.
pub fn resolve(outputs: &[DisplayOutput], name: &str, change: Change) -> Result<Change> {
    let Some(output) = outputs.iter().find(|o| o.name == name) else {
        let names: Vec<&str> = outputs.iter().map(|o| o.name.as_str()).collect();
        return Err(Error::InvalidArgument(t!(
            "compositor-display-output-unknown",
            output = name,
            outputs = names.join(", ")
        )));
    };
    match change {
        Change::Enabled(false) => {
            let others_on = outputs.iter().any(|o| o.enabled && o.name != name);
            if output.enabled && !others_on {
                return Err(Error::InvalidArgument(t!("compositor-display-last-output", output = name)));
            }
            Ok(change)
        }
        Change::Enabled(true) => Ok(change),
        _ if !output.enabled => {
            Err(Error::InvalidArgument(t!("compositor-display-output-disabled", output = name)))
        }
        Change::Mode(request) => pick_mode(output, request).map(|m| {
            Change::Mode(ModeRequest { width: m.width, height: m.height, refresh: Some(m.refresh) })
        }),
        _ => Ok(change),
    }
}

/// El modo de la lista del monitor que corresponde a lo pedido. Con frecuencia: el más cercano a
/// menos de medio Hz. Sin frecuencia: el actual si es de ese tamaño, si no el preferido, si no el
/// de más Hz.
fn pick_mode(output: &DisplayOutput, request: ModeRequest) -> Result<&Mode> {
    let same_size: Vec<&Mode> =
        output.modes.iter().filter(|m| m.width == request.width && m.height == request.height).collect();
    let found = match request.refresh {
        Some(hz) => same_size
            .iter()
            .filter(|m| (m.refresh - hz).abs() < 0.5)
            .min_by(|a, b| (a.refresh - hz).abs().total_cmp(&(b.refresh - hz).abs()))
            .copied(),
        None => same_size
            .iter()
            .find(|m| m.current)
            .or_else(|| same_size.iter().find(|m| m.preferred))
            .or_else(|| same_size.iter().max_by(|a, b| a.refresh.total_cmp(&b.refresh)))
            .copied(),
    };
    found.ok_or_else(|| {
        let modes: Vec<String> = output.modes.iter().map(Mode::spec).collect();
        Error::InvalidArgument(t!(
            "compositor-display-mode-unavailable",
            output = output.name.clone(),
            mode = mode_text(request.width, request.height, request.refresh),
            modes = modes.join(", ")
        ))
    })
}

/// Marca el principal (ver [`DisplayOutput::primary`]).
pub fn mark_primary(outputs: &mut [DisplayOutput]) {
    for o in outputs.iter_mut() {
        o.primary = false;
    }
    let contains_origin = |o: &DisplayOutput| {
        o.enabled && o.x <= 0 && o.y <= 0 && o.x + o.width as i32 > 0 && o.y + o.height as i32 > 0
    };
    let index = outputs.iter().position(contains_origin).or_else(|| {
        outputs.iter().enumerate().filter(|(_, o)| o.enabled).min_by_key(|(_, o)| (o.y, o.x)).map(|(i, _)| i)
    });
    if let Some(i) = index {
        outputs[i].primary = true;
    }
}

/// Los cambios que llevan de `now` a `before` (para `foo display revert`), en un orden que nunca
/// deja la sesión sin pantalla: primero se encienden los que estaban encendidos, después el modo, la
/// escala, la rotación y la posición, y al final se apagan los que estaban apagados. Un monitor que
/// ya no está conectado se saltea.
pub fn revert_plan(before: &[DisplayOutput], now: &[DisplayOutput]) -> Vec<(String, Change)> {
    let mut enable = Vec::new();
    let mut adjust = Vec::new();
    let mut disable = Vec::new();
    for old in before {
        let Some(current) = now.iter().find(|o| o.name == old.name) else { continue };
        let name = old.name.clone();
        if !old.enabled {
            if current.enabled {
                disable.push((name, Change::Enabled(false)));
            }
            continue;
        }
        if !current.enabled {
            enable.push((name.clone(), Change::Enabled(true)));
        }
        if let Some(mode) = old.current_mode() {
            let same = current.current_mode().is_some_and(|m| {
                m.width == mode.width && m.height == mode.height && (m.refresh - mode.refresh).abs() < 0.01
            });
            if !same || !current.enabled {
                let request =
                    ModeRequest { width: mode.width, height: mode.height, refresh: Some(mode.refresh) };
                adjust.push((name.clone(), Change::Mode(request)));
            }
        }
        if (old.scale - current.scale).abs() > 0.0001 || !current.enabled {
            adjust.push((name.clone(), Change::Scale(old.scale)));
        }
        if old.transform != current.transform || !current.enabled {
            adjust.push((name.clone(), Change::Transform(old.transform)));
        }
        if (old.x, old.y) != (current.x, current.y) || !current.enabled {
            adjust.push((name, Change::Position(old.x, old.y)));
        }
    }
    enable.into_iter().chain(adjust).chain(disable).collect()
}

/// `1.25` → `"1.25"`, `2.0` → `"2"`: la escala como texto corto, para los comandos.
pub(crate) fn scale_text(scale: f64) -> String {
    let text = format!("{:.5}", scale);
    text.trim_end_matches('0').trim_end_matches('.').to_string()
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    pub(crate) fn mode(width: u32, height: u32, refresh: f64, preferred: bool, current: bool) -> Mode {
        Mode { width, height, refresh, preferred, current }
    }

    pub(crate) fn output(name: &str, enabled: bool, x: i32, y: i32) -> DisplayOutput {
        DisplayOutput {
            name: name.into(),
            make: None,
            model: None,
            description: None,
            enabled,
            x,
            y,
            width: if enabled { 1920 } else { 0 },
            height: if enabled { 1080 } else { 0 },
            refresh: if enabled { 60.0 } else { 0.0 },
            scale: 1.0,
            transform: Transform::Normal,
            primary: false,
            focused: false,
            modes: vec![
                mode(1920, 1080, 60.0, true, enabled),
                mode(1920, 1080, 143.981, false, false),
                mode(1280, 720, 60.0, false, false),
            ],
        }
    }

    #[test]
    fn transform_names_round_trip() {
        for t in Transform::ALL {
            assert_eq!(Transform::from_name(t.name()), Some(t));
            assert_eq!(Transform::from_hyprland(i64::from(t.hyprland())), t);
            assert_eq!(serde_json::to_value(t).unwrap(), json!(t.name()));
        }
        // Lo que manda niri en su JSON.
        assert_eq!(Transform::from_name("Flipped180"), Some(Transform::Flipped180));
        assert_eq!(Transform::from_name("_90"), Some(Transform::Rotate90));
        assert_eq!(Transform::from_name("Normal"), Some(Transform::Normal));
        assert_eq!(Transform::from_name("sideways"), None);
        assert!(Transform::Rotate270.swaps_axes() && !Transform::Flipped180.swaps_axes());
        assert_eq!(Transform::from_hyprland(42), Transform::Normal);
    }

    #[test]
    fn parses_changes() {
        assert_eq!(Change::parse("enabled", &["off"]).unwrap(), Change::Enabled(false));
        assert_eq!(Change::parse("enabled", &["on"]).unwrap(), Change::Enabled(true));
        assert_eq!(Change::parse("scale", &["125%"]).unwrap(), Change::Scale(1.25));
        assert_eq!(Change::parse("scale", &["1.5"]).unwrap(), Change::Scale(1.5));
        assert_eq!(
            Change::parse("mode", &["2560x1440@143.981Hz"]).unwrap(),
            Change::Mode(ModeRequest { width: 2560, height: 1440, refresh: Some(143.981) })
        );
        assert_eq!(
            Change::parse("mode", &["1280x720"]).unwrap(),
            Change::Mode(ModeRequest { width: 1280, height: 720, refresh: None })
        );
        assert_eq!(
            Change::parse("transform", &["flipped-90"]).unwrap(),
            Change::Transform(Transform::Flipped90)
        );
        assert_eq!(Change::parse("position", &["1920", "-200"]).unwrap(), Change::Position(1920, -200));
        assert_eq!(Change::parse("position", &["1920,0"]).unwrap(), Change::Position(1920, 0));
        for (setting, values) in [
            ("enabled", &["maybe"][..]),
            ("scale", &["9"]),
            ("scale", &["NaN"]),
            ("scale", &["0.1"]),
            ("mode", &["1920"]),
            ("mode", &["0x1080"]),
            ("mode", &["1920x1080@-5"]),
            ("transform", &["45"]),
            ("position", &["a", "b"]),
            ("position", &[]),
            ("brightness", &["5"]),
        ] {
            let err = Change::parse(setting, values).unwrap_err();
            assert_eq!(err.kind(), "invalid_argument", "{setting} {values:?}");
        }
    }

    #[test]
    fn values_and_previous_values_have_the_same_shape() {
        let o = output("DP-1", true, 0, 0);
        let mode = Change::Mode(ModeRequest { width: 1280, height: 720, refresh: Some(60.0) });
        assert_eq!(mode.value(), json!("1280x720@60.000"));
        assert_eq!(mode.previous(&o), json!("1920x1080@60.000"));
        assert_eq!(Change::Scale(1.5).previous(&o), json!(1.0));
        assert_eq!(Change::Transform(Transform::Rotate90).previous(&o), json!("normal"));
        assert_eq!(Change::Position(5, 6).value(), json!({"x": 5, "y": 6}));
        assert_eq!(Change::Enabled(false).previous(&o), json!(true));
    }

    #[test]
    fn never_turns_off_the_last_screen() {
        let outputs = vec![output("DP-1", true, 0, 0), output("HDMI-A-1", false, 0, 0)];
        let err = resolve(&outputs, "DP-1", Change::Enabled(false)).unwrap_err();
        assert_eq!(err.kind(), "invalid_argument");
        // Apagar uno que ya está apagado no deja a nadie sin pantalla.
        assert!(resolve(&outputs, "HDMI-A-1", Change::Enabled(false)).is_ok());
        // Con dos encendidos, sí se puede.
        let two = vec![output("DP-1", true, 0, 0), output("HDMI-A-1", true, 1920, 0)];
        assert!(resolve(&two, "DP-1", Change::Enabled(false)).is_ok());
        assert!(resolve(&two, "DP-9", Change::Scale(1.0)).is_err());
        // Un monitor apagado primero se enciende.
        assert!(resolve(&outputs, "HDMI-A-1", Change::Scale(2.0)).is_err());
        assert!(resolve(&outputs, "HDMI-A-1", Change::Enabled(true)).is_ok());
    }

    #[test]
    fn picks_the_mode_from_the_list() {
        let outputs = vec![output("DP-1", true, 0, 0)];
        let pick = |w, h, hz| {
            resolve(&outputs, "DP-1", Change::Mode(ModeRequest { width: w, height: h, refresh: hz }))
        };
        assert_eq!(
            pick(1920, 1080, Some(144.0)).unwrap(),
            Change::Mode(ModeRequest { width: 1920, height: 1080, refresh: Some(143.981) })
        );
        assert_eq!(
            pick(1920, 1080, None).unwrap(),
            Change::Mode(ModeRequest { width: 1920, height: 1080, refresh: Some(60.0) }),
            "sin frecuencia, el actual"
        );
        assert_eq!(
            pick(1280, 720, None).unwrap(),
            Change::Mode(ModeRequest { width: 1280, height: 720, refresh: Some(60.0) })
        );
        assert!(pick(1920, 1080, Some(75.0)).is_err());
        assert!(pick(3840, 2160, None).is_err());
    }

    #[test]
    fn marks_the_primary() {
        let mut outputs = vec![output("HDMI-A-1", true, 1920, 0), output("DP-1", true, 0, 0)];
        mark_primary(&mut outputs);
        assert!(outputs[1].primary && !outputs[0].primary);

        // Nadie en el origen: el de arriba a la izquierda. Los apagados no cuentan.
        let mut outputs =
            vec![output("A", true, 3000, 0), output("B", true, 500, 200), output("C", false, 0, 0)];
        mark_primary(&mut outputs);
        assert_eq!(outputs.iter().filter(|o| o.primary).map(|o| o.name.as_str()).collect::<Vec<_>>(), ["A"]);
    }

    #[test]
    fn revert_plan_turns_on_first_and_off_last() {
        let before = vec![output("DP-1", true, 0, 0), output("HDMI-A-1", false, 0, 0)];
        let mut now = before.clone();
        // Se apagó DP-1 y se encendió HDMI-A-1 con otra escala y rotación.
        now[0] = output("DP-1", false, 0, 0);
        now[1] = output("HDMI-A-1", true, 0, 0);
        now[1].scale = 2.0;
        let plan = revert_plan(&before, &now);
        assert_eq!(plan.first().unwrap(), &("DP-1".to_string(), Change::Enabled(true)));
        assert_eq!(plan.last().unwrap(), &("HDMI-A-1".to_string(), Change::Enabled(false)));
        assert!(plan.contains(&("DP-1".into(), Change::Scale(1.0))));

        // Un cambio de escala solo vuelve la escala.
        let mut now = before.clone();
        now[0].scale = 1.5;
        assert_eq!(revert_plan(&before, &now), vec![("DP-1".to_string(), Change::Scale(1.0))]);

        // Un cambio de modo, rotación y posición.
        let mut now = before.clone();
        now[0].modes[0].current = false;
        now[0].modes[1].current = true;
        now[0].transform = Transform::Rotate90;
        now[0].x = 100;
        assert_eq!(
            revert_plan(&before, &now),
            vec![
                (
                    "DP-1".to_string(),
                    Change::Mode(ModeRequest { width: 1920, height: 1080, refresh: Some(60.0) })
                ),
                ("DP-1".to_string(), Change::Transform(Transform::Normal)),
                ("DP-1".to_string(), Change::Position(0, 0)),
            ]
        );

        // Nada cambió, o el monitor ya no está: nada que hacer.
        assert!(revert_plan(&before, &before).is_empty());
        assert!(revert_plan(&before, &[]).is_empty());
    }

    #[test]
    fn scale_as_short_text() {
        assert_eq!(scale_text(1.25), "1.25");
        assert_eq!(scale_text(2.0), "2");
        assert_eq!(scale_text(1.333333), "1.33333");
    }
}
