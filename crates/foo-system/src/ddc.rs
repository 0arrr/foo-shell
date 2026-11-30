//! Brillo de los monitores externos, por DDC/CI con `ddcutil`.
//!
//! Los monitores externos no aparecen en `/sys/class/backlight`: el brillo se pide por el cable
//! (DDC/CI) y lo hace `ddcutil`. Es **lento** (cada llamada tarda del orden de un segundo y detectar
//! los monitores, varios), así que `food` no lo sondea: `foo brightness displays` lo consulta a pedido y
//! la UI lo hace al abrir los ajustes rápidos.
//!
//! Necesita `ddcutil`, el módulo `i2c-dev` cargado y permiso sobre `/dev/i2c-*` (en Arch, estar en el
//! grupo `i2c`). Sin eso `detect` da una lista vacía o un error que lo explica. Decisiones:
//! `docs/adr/0027-notificaciones-mas.md`.

use std::time::Duration;

use foo_i18n::t;
use serde::{Deserialize, Serialize};

use crate::brightness::MIN_PERCENT;
use crate::exec::run_checked;
use crate::{Error, Result};

/// Código VCP del brillo (`0x10`).
const BRIGHTNESS: &str = "10";

/// Detectar los monitores tarda; leer o fijar el brillo de uno, menos.
const DETECT_TIMEOUT: Duration = Duration::from_secs(20);
const VCP_TIMEOUT: Duration = Duration::from_secs(10);

/// Un monitor externo con brillo regulable.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Display {
    /// El número que le da `ddcutil` (el de `ddcutil detect`): es lo que se pasa a `--display`.
    pub id: u32,
    /// El modelo del monitor.
    pub name: String,
    /// Brillo en porcentaje (0 a 100).
    pub percent: u32,
}

/// El programa: `$FOO_DDCUTIL` o `ddcutil` del `PATH`.
pub fn program() -> String {
    std::env::var("FOO_DDCUTIL").ok().filter(|p| !p.is_empty()).unwrap_or_else(|| "ddcutil".into())
}

/// Los monitores que `ddcutil detect --brief` dice que anda: `(número, modelo)`. Se salta los
/// «Invalid display» y los «Phantom display» (conexiones que no tienen un monitor que conteste).
fn parse_detect(text: &str) -> Vec<(u32, String)> {
    let mut found = Vec::new();
    let mut current: Option<(u32, String)> = None;
    let flush = |current: &mut Option<(u32, String)>, found: &mut Vec<(u32, String)>| {
        if let Some(display) = current.take() {
            found.push(display);
        }
    };
    for line in text.lines() {
        if !line.starts_with(' ') && !line.starts_with('\t') && !line.trim().is_empty() {
            flush(&mut current, &mut found);
            current = line
                .trim()
                .strip_prefix("Display ")
                .and_then(|n| n.trim().parse::<u32>().ok())
                .map(|id| (id, format!("Monitor {id}")));
        } else if let (Some((_, name)), Some(monitor)) =
            (current.as_mut(), line.trim().strip_prefix("Monitor:"))
        {
            // `FAB:MODELO:SERIE`: el modelo, que puede estar vacío.
            let mut parts = monitor.trim().splitn(3, ':');
            let (maker, model) = (parts.next().unwrap_or(""), parts.next().unwrap_or("").trim());
            let label = if model.is_empty() { maker.trim() } else { model };
            if !label.is_empty() {
                *name = label.chars().take(60).collect();
            }
        }
    }
    flush(&mut current, &mut found);
    found
}

/// De `getvcp 10 --brief` (`VCP 10 C 40 100`: valor actual y máximo).
fn parse_getvcp(text: &str) -> Option<(u64, u64)> {
    let words: Vec<&str> = text.split_whitespace().collect();
    let at = words.iter().position(|w| *w == "VCP")?;
    let [code, kind, current, max] = words.get(at + 1..at + 5)?.try_into().ok()?;
    if code.trim_start_matches('0').to_ascii_lowercase() != BRIGHTNESS || kind != "C" {
        return None;
    }
    let (current, max) = (current.parse().ok()?, max.parse().ok()?);
    (max > 0).then_some((current, max))
}

fn tool_error(e: crate::exec::ExecError) -> Error {
    e.into_error("ddcutil", &t!("system-ddc-requirement"))
}

fn read_level(program: &str, id: u32) -> Result<(u64, u64)> {
    let id_text = id.to_string();
    let out = run_checked(program, &["--display", &id_text, "getvcp", BRIGHTNESS, "--brief"], VCP_TIMEOUT)
        .map_err(|e| match e {
            crate::exec::ExecError::Missing => tool_error(e),
            crate::exec::ExecError::Failed(_) => {
                Error::Failed(t!("system-ddc-no-brightness", id = id_text.as_str()))
            }
        })?;
    parse_getvcp(&out).ok_or_else(|| Error::Failed(t!("system-ddc-no-brightness", id = id_text)))
}

fn percent_of(current: u64, max: u64) -> u32 {
    ((current * 100 + max / 2) / max).min(100) as u32
}

/// Los monitores externos con su brillo. Una lista vacía si no hay ninguno (o `ddcutil` no ve nada).
pub fn detect() -> Result<Vec<Display>> {
    detect_with(&program())
}

pub fn detect_with(program: &str) -> Result<Vec<Display>> {
    let out = run_checked(program, &["detect", "--brief"], DETECT_TIMEOUT).map_err(tool_error)?;
    let mut displays = Vec::new();
    for (id, name) in parse_detect(&out) {
        // Uno que no informa el brillo (no lo admite) simplemente no se muestra.
        if let Ok((current, max)) = read_level(program, id) {
            displays.push(Display { id, name, percent: percent_of(current, max) });
        }
    }
    Ok(displays)
}

/// Fija el brillo del monitor `id` en porcentaje (se acota de 1 a 100).
pub fn set_percent(id: u32, percent: u32) -> Result<()> {
    set_percent_with(&program(), id, percent)
}

pub fn set_percent_with(program: &str, id: u32, percent: u32) -> Result<()> {
    let (_, max) = read_level(program, id)?;
    let percent = percent.clamp(MIN_PERCENT, 100);
    let raw = ((u64::from(percent) * max + 50) / 100).max(1);
    let (id_text, raw_text) = (id.to_string(), raw.to_string());
    run_checked(program, &["--display", &id_text, "--noverify", "setvcp", BRIGHTNESS, &raw_text], VCP_TIMEOUT)
        .map(|_| ())
        .map_err(tool_error)
}

/// Sube o baja el brillo del monitor `id` esa cantidad de puntos (sin pasar de 1 % ni de 100 %).
pub fn change(id: u32, delta: i32) -> Result<()> {
    change_with(&program(), id, delta)
}

pub fn change_with(program: &str, id: u32, delta: i32) -> Result<()> {
    let (current, max) = read_level(program, id)?;
    let target = (i64::from(percent_of(current, max)) + i64::from(delta)).clamp(i64::from(MIN_PERCENT), 100);
    set_percent_with(program, id, target as u32)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use std::os::unix::fs::PermissionsExt;
    use std::path::PathBuf;

    const DETECT: &str = "Display 1
   I2C bus:             /dev/i2c-18
   DRM connector:       card1-DP-2
   Monitor:             DEL:DELL U2720Q:ABC123

Invalid display
   I2C bus:             /dev/i2c-5
   DRM connector:       card1-eDP-1
   Monitor:             :

Display 2
   I2C bus:             /dev/i2c-20
   Monitor:             SAM::0

Phantom display
   I2C bus:             /dev/i2c-6

Display 3
   I2C bus:             /dev/i2c-21
";

    #[test]
    fn detect_output_gives_working_displays_with_their_model() {
        assert_eq!(
            parse_detect(DETECT),
            [(1, "DELL U2720Q".to_string()), (2, "SAM".to_string()), (3, "Monitor 3".to_string())]
        );
        assert!(parse_detect("").is_empty());
        assert!(parse_detect("No DDC capable displays found\n").is_empty());
        assert!(parse_detect("Display x\n   Monitor: A:B:C\n").is_empty(), "número roto");
    }

    #[test]
    fn getvcp_gives_current_and_max() {
        assert_eq!(parse_getvcp("VCP 10 C 40 100\n"), Some((40, 100)));
        assert_eq!(parse_getvcp("VCP 10 C 255 255"), Some((255, 255)));
        assert_eq!(parse_getvcp("VCP 0x10 C 1 2"), None, "formato que ddcutil no usa");
        for bad in [
            "",
            "VCP 10 ERR",
            "VCP 10 C 40",
            "VCP 12 C 40 100",
            "VCP 10 NC x00 x01",
            "VCP 10 C 5 0",
            "basura",
        ] {
            assert_eq!(parse_getvcp(bad), None, "{bad:?}");
        }
        assert_eq!(percent_of(40, 100), 40);
        assert_eq!(percent_of(128, 255), 50);
        assert_eq!(percent_of(0, 100), 0);
        assert_eq!(percent_of(300, 255), 100, "no pasa de 100");
    }

    /// Un `ddcutil` de mentira con tres monitores, que guarda el brillo de cada uno en un archivo y
    /// anota las llamadas.
    fn fake(name: &str) -> (String, PathBuf) {
        let dir = std::env::temp_dir().join(format!("foo-ddc-test-{}-{name}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        fs::write(dir.join("1"), "40").unwrap();
        fs::write(dir.join("2"), "255").unwrap();
        let script = dir.join("ddcutil");
        // Monitor 1: máximo 100; monitor 2: máximo 255; monitor 3: no informa el brillo.
        fs::write(
            &script,
            format!(
                r#"#!/bin/sh
D="{dir}"
echo "$@" >> "$D/calls"
case "$1" in
detect) cat "$D/detect.txt"; exit 0;;
esac
ID=$2
shift 2
[ "$1" = "--noverify" ] && shift
case "$1" in
getvcp)
  [ "$ID" = 3 ] && {{ echo "VCP 10 ERR"; exit 1; }}
  MAX=100; [ "$ID" = 2 ] && MAX=255
  echo "VCP 10 C $(cat "$D/$ID") $MAX";;
setvcp)
  echo "$3" > "$D/$ID";;
esac
"#,
                dir = dir.display()
            ),
        )
        .unwrap();
        fs::set_permissions(&script, fs::Permissions::from_mode(0o755)).unwrap();
        fs::write(dir.join("detect.txt"), DETECT).unwrap();
        (script.display().to_string(), dir)
    }

    fn level(dir: &std::path::Path, id: u32) -> u64 {
        fs::read_to_string(dir.join(id.to_string())).unwrap().trim().parse().unwrap()
    }

    #[test]
    fn detects_reads_and_sets_with_each_monitors_own_scale() {
        let (program, dir) = fake("flow");
        // El monitor 3 no informa el brillo: no se lista.
        let found = detect_with(&program).unwrap();
        assert_eq!(
            found,
            [
                Display { id: 1, name: "DELL U2720Q".into(), percent: 40 },
                Display { id: 2, name: "SAM".into(), percent: 100 },
            ]
        );
        set_percent_with(&program, 1, 75).unwrap();
        assert_eq!(level(&dir, 1), 75);
        // El monitor 2 tiene escala 0-255: 50 % es 128.
        set_percent_with(&program, 2, 50).unwrap();
        assert_eq!(level(&dir, 2), 128);
        // Acotado de 1 a 100.
        set_percent_with(&program, 1, 0).unwrap();
        assert_eq!(level(&dir, 1), 1);
        set_percent_with(&program, 1, 500).unwrap();
        assert_eq!(level(&dir, 1), 100);
        // Subir y bajar, sin pasarse.
        set_percent_with(&program, 1, 50).unwrap();
        change_with(&program, 1, 10).unwrap();
        assert_eq!(level(&dir, 1), 60);
        change_with(&program, 1, -200).unwrap();
        assert_eq!(level(&dir, 1), 1, "no baja de 1 %");
        change_with(&program, 1, 500).unwrap();
        assert_eq!(level(&dir, 1), 100);
        // Se le dice a ddcutil qué monitor, sin verificar (más rápido).
        let calls = fs::read_to_string(dir.join("calls")).unwrap();
        assert!(calls.contains("--display 1 --noverify setvcp 10 75"), "{calls}");
        // Un monitor que no informa: error claro.
        foo_i18n::set_language("es");
        let err = set_percent_with(&program, 3, 50).unwrap_err().to_string();
        assert!(err.contains("monitor 3"), "{err}");
    }

    #[test]
    fn a_missing_ddcutil_says_how_to_get_it() {
        foo_i18n::set_language("es");
        let err = detect_with("/no/existe/ddcutil").unwrap_err();
        assert!(
            matches!(err, Error::Unavailable(ref m) if m.contains("falta ddcutil") && m.contains("i2c-dev")),
            "{err}"
        );
    }
}
