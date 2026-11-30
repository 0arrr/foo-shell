//! Red vía NetworkManager (`nmcli`): estado, radio Wi-Fi y redes cercanas.

use foo_i18n::t;
use serde::{Deserialize, Serialize};

use std::time::Duration;

use crate::exec::{run, run_checked};
use crate::Result;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum LinkKind {
    Ethernet,
    Wifi,
}

/// La conexión que está en uso.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Link {
    pub kind: LinkKind,
    /// Nombre de la conexión (la red Wi-Fi o `Wired connection 1`).
    pub name: String,
    pub device: String,
    /// Intensidad de la señal en porcentaje. Solo en Wi-Fi.
    pub signal: Option<u32>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Network {
    /// NetworkManager responde.
    pub available: bool,
    /// `full`, `limited`, `portal`, `none` o `unknown`.
    pub connectivity: String,
    /// Hay un adaptador Wi-Fi.
    pub wifi_present: bool,
    pub wifi_enabled: bool,
    /// Conexión en uso: la Ethernet si hay una, y si no la Wi-Fi.
    pub active: Option<Link>,
}

pub fn read() -> Network {
    let Some(devices) = run("nmcli", &["-t", "-f", "TYPE,STATE,CONNECTION,DEVICE", "device"]) else {
        return Network::default();
    };
    let wifi_present = has_wifi(&devices);
    let mut active = select_link(&devices);
    if let Some(link) = active.as_mut().filter(|l| l.kind == LinkKind::Wifi) {
        let signals = run(
            "nmcli",
            &[
                "-t",
                "-f",
                "IN-USE,SIGNAL",
                "device",
                "wifi",
                "list",
                "ifname",
                &link.device,
                "--rescan",
                "no",
            ],
        );
        link.signal = signals.as_deref().and_then(parse_signal);
    }
    let connectivity = run("nmcli", &["-t", "-g", "CONNECTIVITY", "general"])
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| "unknown".into());
    let wifi_enabled = run("nmcli", &["radio", "wifi"]).is_some_and(|s| s.trim() == "enabled");
    Network { available: true, connectivity, wifi_present, wifi_enabled, active }
}

/// Una red Wi-Fi a la vista.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AccessPoint {
    pub ssid: String,
    /// Intensidad de la señal en porcentaje.
    pub signal: u32,
    /// Tipo de seguridad (`WPA2`...), vacío si es abierta.
    pub security: String,
    /// Es la red a la que estás conectado.
    pub in_use: bool,
    /// El sistema ya tiene un perfil guardado para esta red (no hace falta la contraseña).
    pub known: bool,
}

/// Enciende o apaga la radio Wi-Fi.
pub fn set_wifi(enabled: bool) -> Result<()> {
    run_checked("nmcli", &["radio", "wifi", if enabled { "on" } else { "off" }], Duration::from_secs(5))
        .map(|_| ())
        .map_err(|e| e.into_error("nmcli", "NetworkManager"))
}

/// Redes Wi-Fi a la vista, de mayor a menor señal (la conectada primero). Con `rescan`
/// pide un escaneo nuevo, que puede tardar unos segundos.
pub fn wifi_list(rescan: bool) -> Result<Vec<AccessPoint>> {
    let rescan = if rescan { "yes" } else { "no" };
    run_checked(
        "nmcli",
        &["-t", "-f", "IN-USE,SSID,SIGNAL,SECURITY", "device", "wifi", "list", "--rescan", rescan],
        Duration::from_secs(20),
    )
    .map(|text| {
        let known = run("nmcli", &["-t", "-f", "NAME,TYPE", "connection", "show"]).unwrap_or_default();
        let mut list = parse_wifi_list(&text);
        mark_known(&mut list, &known_wifi_profiles(&known));
        list
    })
    .map_err(|e| e.into_error("nmcli", "NetworkManager"))
}

/// Conecta a una red Wi-Fi. Si el sistema ya tiene un perfil de esa red lo usa; si no, la
/// crea (con `password` si es una red con clave).
///
/// La contraseña viaja como argumento de `nmcli`, así que durante ese instante la puede leer
/// cualquier proceso del mismo usuario (`/proc/<pid>/cmdline`). `nmcli` no ofrece una forma
/// de pasarla por entrada estándar que se pueda usar sin terminal.
pub fn wifi_connect(ssid: &str, password: Option<&str>) -> Result<()> {
    if ssid.is_empty() {
        return Err(crate::Error::Invalid(t!("system-network-missing-ssid")));
    }
    let mut args = vec!["device", "wifi", "connect", ssid];
    if let Some(password) = password.filter(|p| !p.is_empty()) {
        args.extend(["password", password]);
    }
    run_checked("nmcli", &args, Duration::from_secs(45))
        .map(|_| ())
        .map_err(|e| e.into_error("nmcli", "NetworkManager"))
}

/// Desconecta el adaptador Wi-Fi de la red actual (sin apagar la radio).
pub fn wifi_disconnect() -> Result<()> {
    let devices = run("nmcli", &["-t", "-f", "TYPE,STATE,CONNECTION,DEVICE", "device"]).ok_or_else(|| {
        crate::Error::Unavailable(t!("system-tool-missing", tool = "nmcli", what = "NetworkManager"))
    })?;
    let link = select_link(&devices)
        .filter(|l| l.kind == LinkKind::Wifi)
        .ok_or_else(|| crate::Error::Invalid(t!("system-network-no-active-wifi")))?;
    run_checked("nmcli", &["device", "disconnect", &link.device], Duration::from_secs(10))
        .map(|_| ())
        .map_err(|e| e.into_error("nmcli", "NetworkManager"))
}

/// Nombres de los perfiles Wi-Fi guardados, de las filas `NAME:TYPE` de `connection show`.
pub fn known_wifi_profiles(text: &str) -> Vec<String> {
    text.lines()
        .filter_map(|line| {
            let f = split_terse(line);
            (f.get(1).map(String::as_str) == Some("802-11-wireless")).then(|| f[0].clone())
        })
        .collect()
}

/// Marca las redes que ya tienen un perfil. NetworkManager nombra el perfil como la red, y si
/// hay varios agrega un número (`Casa 1`).
pub fn mark_known(list: &mut [AccessPoint], profiles: &[String]) {
    for ap in list {
        ap.known = profiles.iter().any(|p| {
            p == &ap.ssid
                || p.strip_prefix(&ap.ssid)
                    .and_then(|rest| rest.strip_prefix(' '))
                    .is_some_and(|n| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit()))
        });
    }
}

/// Hay algún dispositivo Wi-Fi entre las filas `TYPE:STATE:CONNECTION:DEVICE`.
pub fn has_wifi(devices: &str) -> bool {
    devices.lines().any(|line| split_terse(line).first().map(String::as_str) == Some("wifi"))
}

/// Filas `IN-USE:SSID:SIGNAL:SECURITY`. Si una red aparece varias veces (varios puntos de
/// acceso) queda la de más señal; las que no tienen nombre se descartan.
pub fn parse_wifi_list(text: &str) -> Vec<AccessPoint> {
    let mut found: Vec<AccessPoint> = Vec::new();
    for line in text.lines() {
        let f = split_terse(line);
        let [in_use, ssid, signal, security] = f.as_slice() else { continue };
        if ssid.is_empty() {
            continue;
        }
        let ap = AccessPoint {
            ssid: ssid.clone(),
            signal: signal.parse().unwrap_or(0),
            security: security.clone(),
            in_use: in_use == "*",
            known: false,
        };
        match found.iter_mut().find(|a| a.ssid == ap.ssid) {
            Some(known) => {
                known.in_use |= ap.in_use;
                if ap.signal > known.signal {
                    known.signal = ap.signal;
                    known.security = ap.security;
                }
            }
            None => found.push(ap),
        }
    }
    found.sort_by(|a, b| b.in_use.cmp(&a.in_use).then(b.signal.cmp(&a.signal)));
    found
}

/// Parte una línea del modo `-t` de nmcli: campos separados por `:` con `\:` y `\\` escapados.
pub fn split_terse(line: &str) -> Vec<String> {
    let mut fields = vec![String::new()];
    let mut chars = line.chars();
    while let Some(c) = chars.next() {
        match c {
            '\\' => {
                if let Some(next) = chars.next() {
                    fields.last_mut().expect("siempre hay un campo").push(next);
                }
            }
            ':' => fields.push(String::new()),
            _ => fields.last_mut().expect("siempre hay un campo").push(c),
        }
    }
    fields
}

/// Elige la conexión en uso entre las filas `TYPE:STATE:CONNECTION:DEVICE`.
pub fn select_link(devices: &str) -> Option<Link> {
    let mut wifi = None;
    for line in devices.lines() {
        let f = split_terse(line);
        let [kind, state, name, device] = f.as_slice() else { continue };
        if state != "connected" || name.is_empty() {
            continue;
        }
        let kind = match kind.as_str() {
            "ethernet" => LinkKind::Ethernet,
            "wifi" => LinkKind::Wifi,
            _ => continue,
        };
        let link = Link { kind, name: name.clone(), device: device.clone(), signal: None };
        if kind == LinkKind::Ethernet {
            return Some(link);
        }
        wifi.get_or_insert(link);
    }
    wifi
}

/// Señal de la red en uso: fila `*:72` de `nmcli -t -f IN-USE,SIGNAL device wifi list`.
pub fn parse_signal(text: &str) -> Option<u32> {
    text.lines().find_map(|line| {
        let f = split_terse(line);
        (f.first().map(String::as_str) == Some("*")).then(|| f.get(1)?.parse().ok())?
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    // Salida real de `nmcli -t -f TYPE,STATE,CONNECTION,DEVICE device` (nombres cambiados).
    const DEVICES: &str = "ethernet:connected:Wired connection 1:enp9s0\n\
        loopback:connected (externally):lo:lo\n\
        bridge:connected (externally):docker0:docker0\n\
        wifi:disconnected::wlp8s0\n\
        wifi-p2p:disconnected::p2p-dev-wlp8s0\n";

    #[test]
    fn splits_terse_fields() {
        assert_eq!(split_terse("a:b:c"), ["a", "b", "c"]);
        assert_eq!(split_terse("wifi:disconnected::wlp8s0"), ["wifi", "disconnected", "", "wlp8s0"]);
        assert_eq!(split_terse(r"*:Mi\:Red:72"), ["*", "Mi:Red", "72"]);
        assert_eq!(split_terse(r"a\\b:c"), ["a\\b", "c"]);
    }

    #[test]
    fn picks_ethernet_when_connected() {
        let link = select_link(DEVICES).unwrap();
        assert_eq!(link.kind, LinkKind::Ethernet);
        assert_eq!((link.name.as_str(), link.device.as_str()), ("Wired connection 1", "enp9s0"));
    }

    #[test]
    fn falls_back_to_wifi_and_ignores_the_rest() {
        let text = "ethernet:unavailable::enp9s0\nwifi:connected:Casa:wlan0\nloopback:connected (externally):lo:lo\n";
        let link = select_link(text).unwrap();
        assert_eq!((link.kind, link.name.as_str()), (LinkKind::Wifi, "Casa"));
        assert!(select_link("wifi:disconnected::wlan0\nloopback:connected (externally):lo:lo\n").is_none());
        assert!(select_link("").is_none());
    }

    #[test]
    fn wifi_name_with_colon() {
        let link = select_link("wifi:connected:Cafe\\:5G:wlan0\n").unwrap();
        assert_eq!(link.name, "Cafe:5G");
    }

    #[test]
    fn detects_wifi_hardware() {
        assert!(has_wifi(DEVICES));
        // `wifi-p2p` no cuenta: es un dispositivo virtual.
        assert!(!has_wifi("ethernet:connected:Cable:enp9s0\nwifi-p2p:disconnected::p2p-dev-wlan0\n"));
        assert!(!has_wifi(""));
    }

    #[test]
    fn lists_networks_strongest_first_with_duplicates_merged() {
        let text = " :Vecino:40:WPA2\n :Casa:55:WPA2\n*:Casa:72:WPA2\n :Abierta:80:\n :Cafe\\:5G:30:WPA3\n ::90:WPA2\n";
        let list = parse_wifi_list(text);
        let names: Vec<_> = list.iter().map(|a| a.ssid.as_str()).collect();
        // La conectada primero, después por señal; la de nombre vacío se descarta.
        assert_eq!(names, ["Casa", "Abierta", "Vecino", "Cafe:5G"]);
        assert_eq!((list[0].signal, list[0].in_use), (72, true));
        assert_eq!(list[1].security, "");
        assert!(parse_wifi_list("").is_empty());
    }

    #[test]
    fn marks_networks_with_a_saved_profile() {
        // Salida de `nmcli -t -f NAME,TYPE connection show` (nombres cambiados).
        let profiles = known_wifi_profiles(
            "Wired connection 1:802-3-ethernet\nCasa:802-11-wireless\nOficina 2:802-11-wireless\ndocker0:bridge\nCasa\\:5G:802-11-wireless\n",
        );
        assert_eq!(profiles, ["Casa", "Oficina 2", "Casa:5G"]);
        let mut list = parse_wifi_list(
            " :Casa:70:WPA2\n :Oficina:60:WPA2\n :Casa:5G:50:WPA2\n :Vecino:40:WPA2\n :Oficinista:30:\n",
        );
        mark_known(&mut list, &profiles);
        let known: Vec<_> = list.iter().filter(|a| a.known).map(|a| a.ssid.as_str()).collect();
        // `Oficina 2` es el perfil de `Oficina`; `Oficinista` no tiene nada que ver.
        assert_eq!(known, ["Casa", "Oficina"]);
    }

    #[test]
    fn reads_signal_of_the_network_in_use() {
        assert_eq!(parse_signal(" :61\n*:72\n :30\n"), Some(72));
        assert_eq!(parse_signal(" :61\n :30\n"), None);
        assert_eq!(parse_signal(""), None);
    }
}
