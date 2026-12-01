//! Los monitores de Hyprland: `j/monitors all` (lo mismo que `hyprctl monitors all -j`, que
//! incluye los apagados) y la regla de `keyword monitor` para cambiarlos.
//!
//! Hyprland no tiene un pedido por ajuste: cada cambio manda la regla completa del monitor
//! (`DP-1,2560x1440@143.981,0x0,1.25,transform,0`), armada con lo que tiene ahora y el cambio.

use serde::Deserialize;

use super::{mark_primary, round3, scale_text, Change, DisplayOutput, Mode, Transform};

/// Un monitor de `j/monitors all` (solo los campos que se usan).
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HMonitor {
    pub name: String,
    #[serde(default)]
    description: String,
    #[serde(default)]
    make: String,
    #[serde(default)]
    model: String,
    /// El modo actual, en píxeles físicos.
    #[serde(default)]
    width: u32,
    #[serde(default)]
    height: u32,
    #[serde(default)]
    refresh_rate: f64,
    #[serde(default)]
    x: i32,
    #[serde(default)]
    y: i32,
    #[serde(default = "one")]
    scale: f64,
    #[serde(default)]
    transform: i64,
    #[serde(default)]
    focused: bool,
    #[serde(default)]
    disabled: bool,
    /// `["2560x1440@143.98Hz", ...]`. Hyprland pone primero el preferido.
    #[serde(default)]
    available_modes: Vec<String>,
}

fn one() -> f64 {
    1.0
}

fn non_empty(text: &str) -> Option<String> {
    let text = text.trim();
    (!text.is_empty()).then(|| text.to_string())
}

/// `2560x1440@143.98Hz` → (2560, 1440, 143.98).
fn parse_available(text: &str) -> Option<(u32, u32, f64)> {
    let text = text.trim();
    let text = text.strip_suffix("Hz").unwrap_or(text);
    let (size, hz) = text.split_once('@')?;
    let (w, h) = size.split_once('x')?;
    Some((w.parse().ok()?, h.parse().ok()?, hz.parse().ok()?))
}

/// Convierte `j/monitors all` al modelo de foo, ordenado por nombre y con el principal marcado.
pub fn convert(monitors: Vec<HMonitor>) -> Vec<DisplayOutput> {
    let mut list: Vec<DisplayOutput> = monitors.into_iter().map(convert_one).collect();
    list.sort_by(|a, b| a.name.cmp(&b.name));
    mark_primary(&mut list);
    list
}

fn convert_one(m: HMonitor) -> DisplayOutput {
    let enabled = !m.disabled;
    let refresh = round3(m.refresh_rate);
    let mut modes: Vec<Mode> = Vec::new();
    for (i, (width, height, hz)) in m.available_modes.iter().filter_map(|t| parse_available(t)).enumerate() {
        let hz = round3(hz);
        if modes.iter().any(|x| x.width == width && x.height == height && (x.refresh - hz).abs() < 0.001) {
            continue;
        }
        modes.push(Mode { width, height, refresh: hz, preferred: i == 0, current: false });
    }
    if enabled && m.width > 0 && m.height > 0 {
        // El actual es el de la lista con el mismo tamaño y la frecuencia más cercana (la lista trae
        // dos decimales y `refreshRate` tres). Si no está (un modo a medida), se agrega.
        let closest = modes
            .iter_mut()
            .filter(|x| x.width == m.width && x.height == m.height && (x.refresh - refresh).abs() < 0.05)
            .min_by(|a, b| (a.refresh - refresh).abs().total_cmp(&(b.refresh - refresh).abs()));
        match closest {
            Some(mode) => mode.current = true,
            None => modes.push(Mode {
                width: m.width,
                height: m.height,
                refresh,
                preferred: false,
                current: true,
            }),
        }
    }
    let transform = Transform::from_hyprland(m.transform);
    let scale = if m.scale > 0.0 { m.scale } else { 1.0 };
    let (mut width, mut height) =
        ((f64::from(m.width) / scale).round() as u32, (f64::from(m.height) / scale).round() as u32);
    if transform.swaps_axes() {
        std::mem::swap(&mut width, &mut height);
    }
    let description = non_empty(&m.description).or_else(|| non_empty(&format!("{} {}", m.make, m.model)));
    DisplayOutput {
        make: non_empty(&m.make),
        model: non_empty(&m.model),
        description,
        enabled,
        x: m.x,
        y: m.y,
        width: if enabled { width } else { 0 },
        height: if enabled { height } else { 0 },
        refresh: if enabled { refresh } else { 0.0 },
        scale,
        transform,
        primary: false,
        focused: m.focused,
        modes,
        name: m.name,
    }
}

/// La regla para `keyword monitor <regla>` que deja a `output` como está, con `change` aplicado.
pub fn rule(output: &DisplayOutput, change: &Change) -> String {
    let name = &output.name;
    match change {
        Change::Enabled(false) => return format!("{name},disable"),
        // Encender uno apagado: Hyprland elige el modo y el lugar.
        Change::Enabled(true) if !output.enabled => return format!("{name},preferred,auto,1"),
        _ => {}
    }
    let mode = match change {
        Change::Mode(m) => match m.refresh {
            Some(hz) => format!("{}x{}@{hz:.3}", m.width, m.height),
            None => format!("{}x{}", m.width, m.height),
        },
        _ => output.current_mode().map_or_else(|| "preferred".to_string(), Mode::spec),
    };
    let (x, y) = match change {
        Change::Position(x, y) => (*x, *y),
        _ => (output.x, output.y),
    };
    let scale = match change {
        Change::Scale(s) => *s,
        _ => output.scale,
    };
    let transform = match change {
        Change::Transform(t) => *t,
        _ => output.transform,
    };
    format!("{name},{mode},{x}x{y},{},transform,{}", scale_text(scale), transform.hyprland())
}

#[cfg(test)]
mod tests {
    use super::super::ModeRequest;
    use super::*;

    fn fixture() -> Vec<DisplayOutput> {
        let monitors: Vec<HMonitor> =
            serde_json::from_str(include_str!("../../fixtures/display/hyprland-monitors-all.json")).unwrap();
        convert(monitors)
    }

    #[test]
    fn reads_monitors_all() {
        let list = fixture();
        let names: Vec<&str> = list.iter().map(|o| o.name.as_str()).collect();
        assert_eq!(names, ["DP-1", "HDMI-A-1", "eDP-1"]);

        let dp = &list[0];
        assert!(dp.enabled && dp.primary && dp.focused);
        assert_eq!(dp.description.as_deref(), Some("Dell Inc. DELL S2721DGF ABC123"));
        assert_eq!((dp.x, dp.y, dp.width, dp.height), (0, 0, 2048, 1152));
        assert_eq!((dp.refresh, dp.scale, dp.transform), (143.981, 1.25, Transform::Normal));
        let current = dp.current_mode().unwrap();
        assert_eq!((current.width, current.height, current.refresh), (2560, 1440, 143.98));
        assert!(dp.modes[0].preferred && !dp.modes[1].preferred);
        assert_eq!(dp.modes.len(), 3, "sin el repetido");

        let hdmi = &list[1];
        assert_eq!(
            (hdmi.x, hdmi.width, hdmi.height, hdmi.transform),
            (2048, 1080, 1920, Transform::Rotate90)
        );
        // Un modo a medida que no está en la lista se agrega como actual.
        assert!(hdmi.modes.iter().any(|m| m.current && m.refresh == 75.0));

        let laptop = &list[2];
        assert!(!laptop.enabled && !laptop.primary);
        assert_eq!((laptop.width, laptop.height, laptop.refresh), (0, 0, 0.0));
        assert!(laptop.current_mode().is_none());
    }

    #[test]
    fn builds_monitor_rules() {
        let list = fixture();
        let (dp, laptop) = (&list[0], &list[2]);
        assert_eq!(rule(dp, &Change::Enabled(false)), "DP-1,disable");
        assert_eq!(rule(laptop, &Change::Enabled(true)), "eDP-1,preferred,auto,1");
        assert_eq!(rule(dp, &Change::Enabled(true)), "DP-1,2560x1440@143.980,0x0,1.25,transform,0");
        assert_eq!(rule(dp, &Change::Scale(2.0)), "DP-1,2560x1440@143.980,0x0,2,transform,0");
        assert_eq!(
            rule(dp, &Change::Mode(ModeRequest { width: 1920, height: 1080, refresh: Some(60.0) })),
            "DP-1,1920x1080@60.000,0x0,1.25,transform,0"
        );
        assert_eq!(
            rule(dp, &Change::Transform(Transform::Flipped270)),
            "DP-1,2560x1440@143.980,0x0,1.25,transform,7"
        );
        assert_eq!(
            rule(dp, &Change::Position(-1920, 120)),
            "DP-1,2560x1440@143.980,-1920x120,1.25,transform,0"
        );
    }

    #[test]
    fn parses_available_modes() {
        assert_eq!(parse_available("2560x1440@143.98Hz"), Some((2560, 1440, 143.98)));
        assert_eq!(parse_available("1920x1080@60.00"), Some((1920, 1080, 60.0)));
        assert_eq!(parse_available("basura"), None);
    }
}
