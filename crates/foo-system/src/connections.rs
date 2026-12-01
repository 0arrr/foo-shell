//! Las redes guardadas: los perfiles de NetworkManager (`nmcli connection`) que una persona
//! reconoce como redes (Wi-Fi, cable, VPN, módem, Bluetooth), para listarlas y olvidarlas.
//!
//! Los perfiles internos (`lo`, los puentes de Docker, `tun`...) no aparecen y no se pueden borrar
//! desde acá.

use std::time::Duration;

use foo_i18n::t;
use serde::{Deserialize, Serialize};

use crate::exec::run_checked;
use crate::network::split_terse;
use crate::{Error, Result};

/// Una red guardada.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SavedNetwork {
    /// El nombre del perfil (para Wi-Fi suele ser el de la red).
    pub name: String,
    pub uuid: String,
    /// `wifi`, `ethernet`, `vpn`, `wireguard`, `mobile` o `bluetooth`.
    #[serde(rename = "type")]
    pub kind: String,
    /// Se conecta sola cuando está a la vista.
    pub autoconnect: bool,
    /// Está en uso ahora.
    pub active: bool,
    /// El dispositivo que la usa, si está activa.
    pub device: Option<String>,
}

/// Los tipos de perfil de NetworkManager que se muestran, con el nombre que va en el JSON.
fn kind(nm_type: &str) -> Option<&'static str> {
    Some(match nm_type {
        "802-11-wireless" | "wifi" => "wifi",
        "802-3-ethernet" | "ethernet" => "ethernet",
        "vpn" => "vpn",
        "wireguard" => "wireguard",
        "gsm" | "cdma" => "mobile",
        "bluetooth" => "bluetooth",
        _ => return None,
    })
}

/// Los argumentos de `nmcli` para listar los perfiles.
pub const LIST_ARGS: [&str; 5] =
    ["-t", "-f", "NAME,UUID,TYPE,AUTOCONNECT,ACTIVE,DEVICE", "connection", "show"];

/// Las redes guardadas: las activas primero, después por nombre.
pub fn saved() -> Result<Vec<SavedNetwork>> {
    run_checked("nmcli", &LIST_ARGS, Duration::from_secs(5))
        .map(|text| parse_saved(&text))
        .map_err(|e| e.into_error("nmcli", "NetworkManager"))
}

/// Olvida una red guardada (borra el perfil), por nombre o por UUID. Devuelve la que se olvidó.
pub fn forget(target: &str) -> Result<SavedNetwork> {
    let network = resolve(&saved()?, target)?;
    run_checked("nmcli", &forget_args(&network), Duration::from_secs(10))
        .map_err(|e| e.into_error("nmcli", "NetworkManager"))?;
    Ok(SavedNetwork { active: false, device: None, ..network })
}

/// Los argumentos de `nmcli` para borrar el perfil: siempre por UUID, que no se repite.
pub fn forget_args(network: &SavedNetwork) -> Vec<&str> {
    vec!["connection", "delete", "uuid", &network.uuid]
}

/// Busca la red por UUID o por nombre (el nombre sin distinguir mayúsculas). Si hay varias con
/// ese nombre, hay que usar el UUID.
pub fn resolve(list: &[SavedNetwork], target: &str) -> Result<SavedNetwork> {
    if let Some(found) = list.iter().find(|n| n.uuid.eq_ignore_ascii_case(target)) {
        return Ok(found.clone());
    }
    let named: Vec<_> = list.iter().filter(|n| n.name == target).collect();
    let named = if named.is_empty() {
        list.iter().filter(|n| n.name.eq_ignore_ascii_case(target)).collect()
    } else {
        named
    };
    match named.as_slice() {
        [one] => Ok((*one).clone()),
        [] => Err(Error::Invalid(t!("system-network-saved-not-found", name = target))),
        _ => Err(Error::Invalid(t!("system-network-saved-ambiguous", name = target))),
    }
}

/// Filas `NAME:UUID:TYPE:AUTOCONNECT:ACTIVE:DEVICE` de `nmcli -t ... connection show`.
pub fn parse_saved(text: &str) -> Vec<SavedNetwork> {
    let mut list: Vec<SavedNetwork> = text
        .lines()
        .filter_map(|line| {
            let f = split_terse(line);
            let [name, uuid, nm_type, autoconnect, active, device] = f.as_slice() else { return None };
            Some(SavedNetwork {
                name: name.clone(),
                uuid: uuid.clone(),
                kind: kind(nm_type)?.to_string(),
                autoconnect: autoconnect == "yes",
                active: active == "yes",
                device: (!device.is_empty() && device != "--").then(|| device.clone()),
            })
        })
        .collect();
    list.sort_by(|a, b| {
        b.active.cmp(&a.active).then_with(|| a.name.to_lowercase().cmp(&b.name.to_lowercase()))
    });
    list
}

#[cfg(test)]
mod tests {
    use super::*;

    // Forma real de `nmcli -t -f NAME,UUID,TYPE,AUTOCONNECT,ACTIVE,DEVICE connection show` (las dos
    // primeras filas son de la máquina de desarrollo, el resto inventado con la misma forma).
    const LIST: &str =
        "Wired connection 1:e116321f-a507-3810-9835-667f4f46b23e:802-3-ethernet:yes:yes:enp9s0\n\
        lo:d03f5030-eaf1-459e-bb22-069930038b4f:loopback:yes:yes:lo\n\
        docker0:0b0b0b0b-0000-0000-0000-000000000001:bridge:no:yes:docker0\n\
        Casa:11111111-1111-1111-1111-111111111111:802-11-wireless:yes:no:\n\
        oficina:22222222-2222-2222-2222-222222222222:802-11-wireless:no:no:\n\
        Cafe\\:5G:33333333-3333-3333-3333-333333333333:802-11-wireless:yes:no:\n\
        Trabajo:44444444-4444-4444-4444-444444444444:vpn:no:no:\n\
        wg0:55555555-5555-5555-5555-555555555555:wireguard:yes:no:\n";

    #[test]
    fn lists_only_real_networks_active_first() {
        let list = parse_saved(LIST);
        let names: Vec<_> = list.iter().map(|n| (n.name.as_str(), n.kind.as_str())).collect();
        assert_eq!(
            names,
            [
                ("Wired connection 1", "ethernet"),
                ("Cafe:5G", "wifi"),
                ("Casa", "wifi"),
                ("oficina", "wifi"),
                ("Trabajo", "vpn"),
                ("wg0", "wireguard"),
            ]
        );
        assert!(list[0].active && list[0].autoconnect);
        assert_eq!(list[0].device.as_deref(), Some("enp9s0"));
        assert!(!list[3].autoconnect && !list[3].active && list[3].device.is_none());
        assert!(parse_saved("").is_empty());
    }

    #[test]
    fn json_shape() {
        let list = parse_saved(LIST);
        assert_eq!(
            serde_json::to_string(&list[2]).unwrap(),
            r#"{"name":"Casa","uuid":"11111111-1111-1111-1111-111111111111","type":"wifi","autoconnect":true,"active":false,"device":null}"#
        );
    }

    #[test]
    fn forgets_by_uuid_or_name_never_an_internal_profile() {
        foo_i18n::set_language("es");
        let mut list = parse_saved(LIST);
        let casa = resolve(&list, "casa").unwrap();
        assert_eq!(
            forget_args(&casa),
            ["connection", "delete", "uuid", "11111111-1111-1111-1111-111111111111"]
        );
        assert_eq!(resolve(&list, "22222222-2222-2222-2222-222222222222").unwrap().name, "oficina");
        // `lo` y `docker0` no son redes guardadas: no se pueden borrar desde acá.
        assert!(matches!(resolve(&list, "lo"), Err(Error::Invalid(_))));
        assert!(resolve(&list, "docker0").is_err());
        // Dos con el mismo nombre: hay que usar el UUID.
        let mut copy = list[2].clone();
        copy.uuid = "66666666-6666-6666-6666-666666666666".into();
        list.push(copy);
        assert!(matches!(resolve(&list, "Casa"), Err(Error::Invalid(m)) if m.contains("UUID")));
        assert_eq!(resolve(&list, "66666666-6666-6666-6666-666666666666").unwrap().name, "Casa");
    }
}
