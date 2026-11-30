//! Batería, leída de `/sys/class/power_supply` (la interfaz del kernel; no hace falta ninguna
//! herramienta). Solo lectura.
//!
//! La ruta se puede cambiar con `FOO_POWER_SUPPLY_DIR`, que sirve para probar con un árbol
//! simulado. Se suman todas las baterías del sistema; las de periféricos (mouse, auriculares,
//! que el kernel marca con `scope = Device`) no cuentan.

use std::fs;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

/// Qué está haciendo la batería.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum BatteryState {
    Charging,
    Discharging,
    /// Cargada del todo, enchufada.
    Full,
    /// Enchufada pero sin cargar (el equipo limita la carga para cuidarla).
    Idle,
    #[default]
    Unknown,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Battery {
    /// El equipo tiene batería.
    pub available: bool,
    /// Carga en porcentaje (0 a 100).
    pub percent: u32,
    pub state: BatteryState,
    /// Minutos que faltan para descargarse (si descarga) o cargarse (si carga). Solo si el
    /// equipo informa el consumo.
    pub minutes: Option<u32>,
    /// Hay un cargador conectado.
    pub ac_online: bool,
}

fn root() -> PathBuf {
    std::env::var_os("FOO_POWER_SUPPLY_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("/sys/class/power_supply"))
}

pub fn read() -> Battery {
    read_from(&root())
}

fn text(dir: &Path, name: &str) -> Option<String> {
    fs::read_to_string(dir.join(name)).ok().map(|s| s.trim().to_string())
}

fn number(dir: &Path, name: &str) -> Option<u64> {
    text(dir, name)?.parse().ok()
}

/// Unidad en la que una batería informa su energía: vatios-hora o amperios-hora.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Unit {
    Energy,
    Charge,
}

struct Cell {
    now: u64,
    full: u64,
    /// Consumo o carga en curso, en la misma unidad por hora (`power_now` o `current_now`).
    rate: Option<u64>,
    unit: Unit,
    capacity: Option<u64>,
    status: String,
}

/// Lee el árbol de `power_supply` en `dir`.
pub fn read_from(dir: &Path) -> Battery {
    let Ok(entries) = fs::read_dir(dir) else { return Battery::default() };

    let mut cells = Vec::new();
    let mut ac_online = false;
    for entry in entries.flatten() {
        let path = entry.path();
        // Periféricos (mouse, auriculares): no son la batería del equipo.
        if text(&path, "scope").is_some_and(|s| s == "Device") {
            continue;
        }
        match text(&path, "type").as_deref() {
            Some("Battery") => {
                if number(&path, "present") == Some(0) {
                    continue;
                }
                let (now, full, unit) = if let (Some(now), Some(full)) =
                    (number(&path, "energy_now"), number(&path, "energy_full"))
                {
                    (now, full, Unit::Energy)
                } else if let (Some(now), Some(full)) =
                    (number(&path, "charge_now"), number(&path, "charge_full"))
                {
                    (now, full, Unit::Charge)
                } else {
                    (0, 0, Unit::Energy)
                };
                let rate = match unit {
                    Unit::Energy => number(&path, "power_now"),
                    Unit::Charge => number(&path, "current_now"),
                };
                cells.push(Cell {
                    now,
                    full,
                    rate,
                    unit,
                    capacity: number(&path, "capacity"),
                    status: text(&path, "status").unwrap_or_default(),
                });
            }
            // Cargadores: la red eléctrica y los puertos USB que entregan energía.
            Some("Mains" | "USB") => ac_online |= number(&path, "online") == Some(1),
            _ => {}
        }
    }
    if cells.is_empty() {
        return Battery::default();
    }

    // Porcentaje: con las energías se pondera por tamaño; si no, el promedio del kernel.
    let measured: Vec<_> = cells.iter().filter(|c| c.full > 0).collect();
    let percent = if measured.len() == cells.len() {
        let (now, full) = measured.iter().fold((0u64, 0u64), |(n, f), c| (n + c.now, f + c.full));
        ((now as f64 / full as f64) * 100.0).round() as u32
    } else {
        let caps: Vec<u64> = cells.iter().filter_map(|c| c.capacity).collect();
        if caps.is_empty() {
            0
        } else {
            (caps.iter().sum::<u64>() as f64 / caps.len() as f64).round() as u32
        }
    }
    .min(100);

    let any = |status: &str| cells.iter().any(|c| c.status.eq_ignore_ascii_case(status));
    let state = if any("Discharging") {
        BatteryState::Discharging
    } else if any("Charging") {
        BatteryState::Charging
    } else if cells.iter().all(|c| c.status.eq_ignore_ascii_case("Full")) {
        BatteryState::Full
    } else if any("Not charging") {
        BatteryState::Idle
    } else {
        BatteryState::Unknown
    };

    Battery { available: true, percent, state, minutes: minutes_left(&cells, state), ac_online }
}

/// Minutos hasta descargarse o cargarse, o `None` si el equipo no informa el consumo, si las
/// baterías miden en unidades distintas o si el resultado no tiene sentido.
fn minutes_left(cells: &[Cell], state: BatteryState) -> Option<u32> {
    let unit = cells.first()?.unit;
    if cells.iter().any(|c| c.unit != unit) {
        return None;
    }
    let rate: u64 = cells.iter().map(|c| c.rate).collect::<Option<Vec<_>>>()?.iter().sum();
    if rate == 0 {
        return None;
    }
    let (now, full) = cells.iter().fold((0u64, 0u64), |(n, f), c| (n + c.now, f + c.full));
    let remaining = match state {
        BatteryState::Discharging => now,
        BatteryState::Charging => full.saturating_sub(now),
        _ => return None,
    };
    let minutes = (remaining as f64 / rate as f64 * 60.0).round();
    // Más de 99 horas es un consumo casi nulo o un dato roto: no vale la pena mostrarlo.
    (1.0..=99.0 * 60.0).contains(&minutes).then_some(minutes as u32)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tree(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("foo-battery-test-{}-{name}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn put(dir: &Path, supply: &str, files: &[(&str, &str)]) {
        let d = dir.join(supply);
        fs::create_dir_all(&d).unwrap();
        for (name, value) in files {
            fs::write(d.join(name), format!("{value}\n")).unwrap();
        }
    }

    // Archivos típicos de una batería de notebook (formato del kernel: µWh y µW).
    fn bat0(status: &str, now: &str, rate: &str) -> Vec<(&'static str, String)> {
        vec![
            ("type", "Battery".into()),
            ("present", "1".into()),
            ("status", status.into()),
            ("capacity", "0".into()),
            ("energy_now", now.into()),
            ("energy_full", "50000000".into()),
            ("power_now", rate.into()),
        ]
    }

    fn write_bat(dir: &Path, name: &str, files: Vec<(&str, String)>) {
        let refs: Vec<(&str, &str)> = files.iter().map(|(k, v)| (*k, v.as_str())).collect();
        put(dir, name, &refs);
    }

    #[test]
    fn no_battery_means_unavailable() {
        assert_eq!(read_from(&tree("vacio")), Battery::default());
        assert_eq!(read_from(Path::new("/no/existe/de/verdad")), Battery::default());
        // Un cargador solo no es una batería.
        let dir = tree("solo-ac");
        put(&dir, "AC", &[("type", "Mains"), ("online", "1")]);
        assert!(!read_from(&dir).available);
    }

    #[test]
    fn discharging_with_time_left() {
        let dir = tree("descarga");
        // 25 Wh de 50 Wh, gastando 10 W: dos horas y media.
        write_bat(&dir, "BAT0", bat0("Discharging", "25000000", "10000000"));
        put(&dir, "AC", &[("type", "Mains"), ("online", "0")]);
        let b = read_from(&dir);
        assert_eq!(
            b,
            Battery {
                available: true,
                percent: 50,
                state: BatteryState::Discharging,
                minutes: Some(150),
                ac_online: false
            }
        );
    }

    #[test]
    fn charging_counts_what_is_missing() {
        let dir = tree("carga");
        // Faltan 30 Wh de 50, cargando a 30 W: una hora.
        write_bat(&dir, "BAT0", bat0("Charging", "20000000", "30000000"));
        put(&dir, "AC", &[("type", "Mains"), ("online", "1")]);
        let b = read_from(&dir);
        assert_eq!(
            (b.state, b.percent, b.minutes, b.ac_online),
            (BatteryState::Charging, 40, Some(60), true)
        );
    }

    #[test]
    fn full_and_idle() {
        let dir = tree("llena");
        write_bat(&dir, "BAT0", bat0("Full", "50000000", "0"));
        let b = read_from(&dir);
        assert_eq!((b.state, b.percent, b.minutes), (BatteryState::Full, 100, None));
        // Enchufada sin cargar (límite de carga): `Not charging`.
        let dir = tree("idle");
        write_bat(&dir, "BAT0", bat0("Not charging", "40000000", "0"));
        assert_eq!(read_from(&dir).state, BatteryState::Idle);
    }

    #[test]
    fn charge_based_battery_and_missing_rate() {
        // Algunas baterías informan carga (µAh) y corriente (µA) en vez de energía.
        let dir = tree("carga-uah");
        put(
            &dir,
            "BAT1",
            &[
                ("type", "Battery"),
                ("status", "Discharging"),
                ("charge_now", "2000000"),
                ("charge_full", "4000000"),
                ("current_now", "1000000"),
            ],
        );
        let b = read_from(&dir);
        assert_eq!((b.percent, b.minutes), (50, Some(120)));
        // Sin consumo informado no hay tiempo, pero sí porcentaje.
        let dir = tree("sin-consumo");
        put(&dir, "BAT0", &[("type", "Battery"), ("status", "Discharging"), ("capacity", "73")]);
        let b = read_from(&dir);
        assert_eq!((b.percent, b.minutes), (73, None));
    }

    #[test]
    fn two_batteries_are_added_up() {
        let dir = tree("dos");
        write_bat(&dir, "BAT0", bat0("Discharging", "50000000", "10000000")); // 100 %
        write_bat(&dir, "BAT1", bat0("Discharging", "0", "10000000")); // 0 %
        let b = read_from(&dir);
        assert_eq!(b.percent, 50);
        // 50 Wh entre 20 W.
        assert_eq!(b.minutes, Some(150));
    }

    #[test]
    fn peripherals_and_absent_batteries_do_not_count() {
        let dir = tree("perifericos");
        write_bat(&dir, "BAT0", bat0("Discharging", "25000000", "10000000"));
        // El kernel muestra la batería de un mouse inalámbrico como power_supply de ámbito Device.
        put(
            &dir,
            "hid-mouse-battery",
            &[("type", "Battery"), ("scope", "Device"), ("capacity", "5"), ("status", "Discharging")],
        );
        // Una bahía vacía.
        put(&dir, "BAT1", &[("type", "Battery"), ("present", "0"), ("capacity", "0")]);
        let b = read_from(&dir);
        assert_eq!(b.percent, 50);
    }

    #[test]
    fn absurd_times_are_dropped() {
        let dir = tree("absurdo");
        // Un consumo de 1 µW daría millones de horas.
        write_bat(&dir, "BAT0", bat0("Discharging", "25000000", "1"));
        assert_eq!(read_from(&dir).minutes, None);
    }
}
