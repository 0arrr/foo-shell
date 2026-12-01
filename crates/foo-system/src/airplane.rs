//! Modo avión: apaga de una vez todas las radios (Wi-Fi y módem con NetworkManager, Bluetooth con
//! BlueZ) y al salir deja cada una como estaba.
//!
//! No se usa `rfkill`: un Bluetooth bloqueado por `rfkill` no se puede volver a prender desde BlueZ
//! (`foo bluetooth on` fallaría con «Blocked through rfkill»), y el interruptor del Bluetooth de la
//! UI tiene que seguir andando aunque el modo avión esté activo. Decisión:
//! docs/adr/0011-settings-system-backend.md.
//!
//! El estado no se guarda: el modo avión está activo cuando **todas** las radios que hay están
//! apagadas (y hay al menos una), lo haya hecho foo o no. Lo único que se guarda, en
//! `$XDG_RUNTIME_DIR/foo/airplane.json`, es cómo estaban las radios antes de entrar, para dejarlas
//! igual al salir.

use std::path::PathBuf;
use std::time::Duration;

use serde::{Deserialize, Serialize};

use crate::exec::{run, run_checked};
use crate::{bluetooth, Result};

/// Cómo estaban las radios antes de entrar al modo avión.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Memory {
    pub wifi: bool,
    pub bluetooth: bool,
}

impl Default for Memory {
    /// Sin memoria (se reinició la sesión en modo avión, o lo activó otro programa), al salir se
    /// prende todo.
    fn default() -> Self {
        Memory { wifi: true, bluetooth: true }
    }
}

/// Las radios ahora: `None` si no hay ese hardware, si no si está prendida.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Radios {
    /// La radio Wi-Fi de NetworkManager (solo si hay adaptador Wi-Fi).
    pub wifi: Option<bool>,
    pub wwan: Option<bool>,
    pub bluetooth: Option<bool>,
}

/// Lo que hay que hacer para entrar o salir.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Plan {
    /// Argumentos de `nmcli`, si hay que llamarlo.
    pub nmcli: Option<Vec<&'static str>>,
    /// Prender (`Some(true)`) o apagar el Bluetooth.
    pub bluetooth: Option<bool>,
    /// Lo que hay que recordar (al entrar).
    pub remember: Option<Memory>,
    /// Hay que borrar lo recordado (al salir).
    pub forget: bool,
}

/// El modo avión está activo: hay al menos una radio y todas están apagadas.
pub fn is_on(wifi: Option<bool>, wwan: Option<bool>, bluetooth: Option<bool>) -> bool {
    let present: Vec<bool> = [wifi, wwan, bluetooth].into_iter().flatten().collect();
    !present.is_empty() && present.iter().all(|on| !on)
}

/// Qué hacer para entrar (`on`) o salir del modo avión, según cómo están las radios y lo que se
/// recordó al entrar.
pub fn plan(on: bool, now: Radios, memory: Option<Memory>) -> Plan {
    let active = is_on(now.wifi, now.wwan, now.bluetooth);
    if on {
        Plan {
            // `all` apaga también el módem.
            nmcli: Some(vec!["radio", "all", "off"]),
            bluetooth: (now.bluetooth == Some(true)).then_some(false),
            // Si ya estaba activo no se pisa lo recordado: quedaría «todo apagado».
            remember: (!active)
                .then(|| Memory { wifi: now.wifi.unwrap_or(true), bluetooth: now.bluetooth.unwrap_or(true) }),
            forget: false,
        }
    } else if !active {
        // Ya está fuera (alguien prendió una radio a mano): no se toca nada.
        Plan { forget: true, ..Plan::default() }
    } else {
        let memory = memory.unwrap_or_default();
        Plan {
            nmcli: Some(if memory.wifi { vec!["radio", "all", "on"] } else { vec!["radio", "wwan", "on"] }),
            bluetooth: (memory.bluetooth && now.bluetooth == Some(false)).then_some(true),
            remember: None,
            forget: true,
        }
    }
}

/// Entra o sale del modo avión.
pub fn set(on: bool) -> Result<()> {
    let wifi_present =
        run("nmcli", &["-t", "-f", "TYPE", "device"]).is_some_and(|t| t.lines().any(|l| l.trim() == "wifi"));
    let radios = run("nmcli", &["-t", "radio", "all"]).map(|t| crate::network::parse_radios(&t));
    let Some(radios) = radios else {
        // Sin NetworkManager: que lo diga `nmcli` con su error.
        return run_checked("nmcli", &["radio"], Duration::from_secs(3))
            .map(|_| ())
            .map_err(|e| e.into_error("nmcli", "NetworkManager"));
    };
    let now = Radios {
        wifi: wifi_present.then_some(radios.wifi),
        wwan: radios.wwan,
        bluetooth: bluetooth_powered(),
    };
    let file = memory_file();
    let memory = std::fs::read_to_string(&file).ok().and_then(|t| serde_json::from_str(&t).ok());
    let plan = plan(on, now, memory);

    if let Some(memory) = plan.remember {
        if let Some(dir) = file.parent() {
            let _ = std::fs::create_dir_all(dir);
        }
        let _ = std::fs::write(&file, serde_json::to_string(&memory).unwrap_or_default());
    }
    if let Some(args) = &plan.nmcli {
        run_checked("nmcli", args, Duration::from_secs(5))
            .map_err(|e| e.into_error("nmcli", "NetworkManager"))?;
    }
    if let Some(power) = plan.bluetooth {
        bluetooth::set_powered(power)?;
    }
    if plan.forget {
        let _ = std::fs::remove_file(&file);
    }
    Ok(())
}

/// Dónde se recuerda cómo estaban las radios: en memoria (se borra al cerrar la sesión).
fn memory_file() -> PathBuf {
    let runtime = std::env::var_os("XDG_RUNTIME_DIR").map(PathBuf::from).unwrap_or_else(std::env::temp_dir);
    runtime.join("foo").join("airplane.json")
}

/// El Bluetooth: `None` si no hay adaptador, si no si está prendido. El adaptador sale de
/// `/sys/class/bluetooth` (sin lanzar nada si no hay ninguno) y el encendido, de BlueZ. Un adaptador
/// sin BlueZ andando cuenta como apagado.
pub fn bluetooth_powered() -> Option<bool> {
    let adapter = first_adapter(
        std::fs::read_dir("/sys/class/bluetooth")
            .ok()?
            .filter_map(|e| e.ok().map(|e| e.file_name().to_string_lossy().into_owned())),
    )?;
    let path = format!("/org/bluez/{adapter}");
    let reply = run(
        "busctl",
        &[bluetooth::bus(), "get-property", "org.bluez", &path, "org.bluez.Adapter1", "Powered"],
    );
    Some(reply.is_some_and(|r| r.trim() == "b true"))
}

/// El primer adaptador (`hci0`) entre las entradas de `/sys/class/bluetooth`, que también tiene las
/// conexiones (`hci0:256`).
pub fn first_adapter(entries: impl Iterator<Item = String>) -> Option<String> {
    let mut adapters: Vec<String> = entries
        .filter(|name| {
            name.strip_prefix("hci").is_some_and(|n| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit()))
        })
        .collect();
    adapters.sort();
    adapters.into_iter().next()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn active_only_when_every_present_radio_is_off() {
        assert!(is_on(Some(false), None, Some(false)));
        assert!(is_on(Some(false), Some(false), None));
        assert!(!is_on(Some(true), None, Some(false)));
        assert!(!is_on(Some(false), None, Some(true)));
        assert!(!is_on(Some(false), Some(true), Some(false)));
        // Sin ninguna radio no hay modo avión.
        assert!(!is_on(None, None, None));
    }

    #[test]
    fn entering_remembers_and_turns_everything_off() {
        let now = Radios { wifi: Some(true), wwan: None, bluetooth: Some(false) };
        let p = plan(true, now, None);
        assert_eq!(p.nmcli, Some(vec!["radio", "all", "off"]));
        assert_eq!(p.bluetooth, None, "ya estaba apagado");
        assert_eq!(p.remember, Some(Memory { wifi: true, bluetooth: false }));
        let p = plan(true, Radios { bluetooth: Some(true), ..now }, None);
        assert_eq!(p.bluetooth, Some(false));
        // Ya activo: no se pisa lo recordado.
        let off = Radios { wifi: Some(false), wwan: None, bluetooth: Some(false) };
        assert_eq!(plan(true, off, Some(Memory { wifi: true, bluetooth: true })).remember, None);
    }

    #[test]
    fn leaving_restores_what_there_was() {
        let off = Radios { wifi: Some(false), wwan: None, bluetooth: Some(false) };
        let p = plan(false, off, Some(Memory { wifi: true, bluetooth: false }));
        assert_eq!(p.nmcli, Some(vec!["radio", "all", "on"]));
        assert_eq!(p.bluetooth, None, "el Bluetooth estaba apagado antes");
        assert!(p.forget);
        let p = plan(false, off, Some(Memory { wifi: false, bluetooth: true }));
        assert_eq!(p.nmcli, Some(vec!["radio", "wwan", "on"]), "el Wi-Fi estaba apagado antes");
        assert_eq!(p.bluetooth, Some(true));
        // Sin memoria se prende todo.
        let p = plan(false, off, None);
        assert_eq!((p.nmcli, p.bluetooth), (Some(vec!["radio", "all", "on"]), Some(true)));
        // Sin adaptador Bluetooth no se lo toca.
        let p = plan(false, Radios { bluetooth: None, ..off }, None);
        assert_eq!(p.bluetooth, None);
    }

    #[test]
    fn leaving_when_not_active_touches_nothing() {
        let on = Radios { wifi: Some(true), wwan: None, bluetooth: Some(false) };
        let p = plan(false, on, Some(Memory::default()));
        assert_eq!((p.nmcli, p.bluetooth, p.forget), (None, None, true));
    }

    #[test]
    fn finds_the_adapter_among_the_connections() {
        let names = |list: &[&str]| list.iter().map(|s| s.to_string()).collect::<Vec<_>>().into_iter();
        assert_eq!(first_adapter(names(&["hci0:256", "hci1", "hci0"])).as_deref(), Some("hci0"));
        assert_eq!(first_adapter(names(&["hci0:256"])), None);
        assert_eq!(first_adapter(names(&[])), None);
    }
}
