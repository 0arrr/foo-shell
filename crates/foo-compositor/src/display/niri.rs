//! Los monitores de niri: el pedido `Outputs` (lo mismo que `niri msg --json outputs`) y los
//! argumentos de `niri msg output <nombre> …` para cambiarlos.

use std::collections::HashMap;

use serde::Deserialize;

use super::{mark_primary, round3, scale_text, Change, DisplayOutput, Mode, Transform};

/// Un monitor en la respuesta de `Outputs` (solo los campos que se usan).
#[derive(Debug, Deserialize)]
pub struct NOutput {
    pub name: String,
    #[serde(default)]
    make: String,
    #[serde(default)]
    model: String,
    #[serde(default)]
    modes: Vec<NMode>,
    /// Índice en `modes`; `null` si está apagado.
    #[serde(default)]
    current_mode: Option<usize>,
    /// `null` si está apagado.
    #[serde(default)]
    logical: Option<NLogical>,
}

#[derive(Debug, Deserialize)]
struct NMode {
    width: u32,
    height: u32,
    /// En milihercios (`143981`).
    refresh_rate: u32,
    #[serde(default)]
    is_preferred: bool,
}

#[derive(Debug, Deserialize)]
struct NLogical {
    x: i32,
    y: i32,
    width: u32,
    height: u32,
    scale: f64,
    /// `"Normal"`, `"_90"`, `"Flipped180"`...
    #[serde(default)]
    transform: String,
}

fn non_empty(text: &str) -> Option<String> {
    let text = text.trim();
    (!text.is_empty()).then(|| text.to_string())
}

/// Convierte la respuesta de `Outputs` (un objeto nombre → monitor) al modelo de foo, ordenada por
/// nombre y con el principal marcado. `focused` es el nombre del monitor enfocado
/// (`FocusedOutput`).
pub fn convert(outputs: HashMap<String, NOutput>, focused: Option<&str>) -> Vec<DisplayOutput> {
    let mut list: Vec<DisplayOutput> = outputs.into_values().map(|o| convert_one(o, focused)).collect();
    list.sort_by(|a, b| a.name.cmp(&b.name));
    mark_primary(&mut list);
    list
}

fn convert_one(o: NOutput, focused: Option<&str>) -> DisplayOutput {
    let current = o.current_mode.filter(|_| o.logical.is_some());
    let modes: Vec<Mode> = o
        .modes
        .iter()
        .enumerate()
        .map(|(i, m)| Mode {
            width: m.width,
            height: m.height,
            refresh: round3(f64::from(m.refresh_rate) / 1000.0),
            preferred: m.is_preferred,
            current: current == Some(i),
        })
        .collect();
    let refresh = modes.iter().find(|m| m.current).map_or(0.0, |m| m.refresh);
    let description = non_empty(&format!("{} {}", o.make, o.model));
    let (x, y, width, height, scale, transform) = match &o.logical {
        Some(l) => {
            (l.x, l.y, l.width, l.height, l.scale, Transform::from_name(&l.transform).unwrap_or_default())
        }
        None => (0, 0, 0, 0, 1.0, Transform::Normal),
    };
    DisplayOutput {
        focused: focused == Some(o.name.as_str()),
        make: non_empty(&o.make),
        model: non_empty(&o.model),
        description,
        enabled: o.logical.is_some(),
        x,
        y,
        width,
        height,
        refresh,
        scale,
        transform,
        primary: false,
        modes,
        name: o.name,
    }
}

/// Los argumentos de `niri msg` para un cambio (sin el programa): `msg output DP-1 scale 1.25`.
pub fn args(name: &str, change: &Change) -> Vec<String> {
    let mut args = vec!["msg".to_string(), "output".to_string(), name.to_string()];
    match change {
        Change::Enabled(true) => args.push("on".into()),
        Change::Enabled(false) => args.push("off".into()),
        Change::Scale(scale) => args.extend(["scale".into(), scale_text(*scale)]),
        Change::Mode(m) => {
            let spec = match m.refresh {
                Some(hz) => format!("{}x{}@{hz:.3}", m.width, m.height),
                None => format!("{}x{}", m.width, m.height),
            };
            args.extend(["mode".into(), spec]);
        }
        Change::Transform(t) => args.extend(["transform".into(), t.name().into()]),
        // `--`: una coordenada negativa (`-1080`) no es una opción.
        Change::Position(x, y) => {
            args.extend(["position".into(), "set".into(), "--".into(), x.to_string(), y.to_string()]);
        }
    }
    args
}

#[cfg(test)]
mod tests {
    use super::super::ModeRequest;
    use super::*;

    fn parse(text: &str) -> HashMap<String, NOutput> {
        serde_json::from_str(text).unwrap()
    }

    /// `niri msg --json outputs` de un niri 26.04 anidado de verdad (backend winit, 2026-11-30).
    #[test]
    fn reads_a_real_nested_niri() {
        let list = convert(parse(include_str!("../../fixtures/display/niri-nested.json")), Some("winit"));
        assert_eq!(list.len(), 1);
        let o = &list[0];
        assert_eq!(o.name, "winit");
        assert_eq!((o.make.as_deref(), o.model.as_deref()), (Some("Smithay"), Some("Winit")));
        assert_eq!(o.description.as_deref(), Some("Smithay Winit"));
        assert!(o.enabled && o.primary && o.focused);
        assert_eq!((o.x, o.y, o.width, o.height), (0, 0, 1280, 2112));
        assert_eq!((o.refresh, o.scale, o.transform), (60.0, 1.0, Transform::Flipped180));
        assert_eq!(o.modes.len(), 1);
        assert!(o.modes[0].current && o.modes[0].preferred);
    }

    /// Dos monitores (uno apagado, uno rotado y con escala) con la forma de niri 26.04.
    #[test]
    fn reads_two_monitors() {
        let list =
            convert(parse(include_str!("../../fixtures/display/niri-two-monitors.json")), Some("DP-1"));
        let names: Vec<&str> = list.iter().map(|o| o.name.as_str()).collect();
        assert_eq!(names, ["DP-1", "HDMI-A-1", "eDP-1"]);

        let dp = &list[0];
        assert!(dp.enabled && dp.primary && dp.focused);
        assert_eq!((dp.width, dp.height, dp.scale), (2048, 1152, 1.25));
        assert_eq!(dp.refresh, 143.981);
        assert_eq!(dp.current_mode().unwrap().spec(), "2560x1440@143.981");
        assert_eq!(dp.modes.iter().filter(|m| m.preferred).count(), 1);

        let hdmi = &list[1];
        assert!(hdmi.enabled && !hdmi.primary && !hdmi.focused);
        assert_eq!((hdmi.x, hdmi.y, hdmi.width, hdmi.height), (2048, 0, 1080, 1920));
        assert_eq!(hdmi.transform, Transform::Rotate90);

        let laptop = &list[2];
        assert!(!laptop.enabled);
        assert_eq!((laptop.width, laptop.height, laptop.refresh), (0, 0, 0.0));
        assert!(laptop.current_mode().is_none());
        assert_eq!(laptop.modes.len(), 2);
    }

    #[test]
    fn builds_niri_msg_arguments() {
        let line = |change: Change| args("DP-1", &change).join(" ");
        assert_eq!(line(Change::Enabled(false)), "msg output DP-1 off");
        assert_eq!(line(Change::Enabled(true)), "msg output DP-1 on");
        assert_eq!(line(Change::Scale(1.25)), "msg output DP-1 scale 1.25");
        assert_eq!(line(Change::Scale(2.0)), "msg output DP-1 scale 2");
        assert_eq!(
            line(Change::Mode(ModeRequest { width: 2560, height: 1440, refresh: Some(143.981) })),
            "msg output DP-1 mode 2560x1440@143.981"
        );
        assert_eq!(line(Change::Transform(Transform::Flipped270)), "msg output DP-1 transform flipped-270");
        assert_eq!(line(Change::Position(-1080, 0)), "msg output DP-1 position set -- -1080 0");
    }
}
