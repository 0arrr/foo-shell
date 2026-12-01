//! Bluetooth vía BlueZ por D-Bus (`busctl`, que viene con systemd): estado, encendido y
//! conexión de dispositivos emparejados.
//!
//! Por defecto habla con el bus del sistema. `FOO_DBUS=user` usa el bus de la sesión, que sirve
//! para probar contra un BlueZ simulado sin tocar el adaptador real.

use std::time::Duration;

use serde::{Deserialize, Serialize};
use serde_json::Value;

use foo_i18n::t;

use crate::exec::{run, run_checked};
use crate::{Error, Result};

/// Conectar puede tardar: BlueZ espera al dispositivo.
const CONNECT_TIMEOUT: Duration = Duration::from_secs(30);
const WRITE_TIMEOUT: Duration = Duration::from_secs(5);

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Device {
    pub name: String,
    /// Dirección del dispositivo (`AA:BB:CC:DD:EE:FF`).
    pub address: String,
    /// Tipo según BlueZ (`audio-card`, `input-keyboard`...), si lo dice.
    pub icon: Option<String>,
    /// Batería en porcentaje, si el dispositivo la informa.
    pub battery: Option<u32>,
    pub connected: bool,
    /// Ya está emparejado con este equipo.
    pub paired: bool,
    /// Intensidad de la señal en dBm (más cerca de 0 es más fuerte), si el adaptador lo vio hace
    /// poco. Sirve para ordenar los dispositivos cercanos.
    pub rssi: Option<i32>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Bluetooth {
    /// Hay un adaptador Bluetooth y BlueZ responde.
    pub available: bool,
    pub powered: bool,
    /// Visible para otros dispositivos (se puede emparejar desde ellos). BlueZ lo apaga solo pasado
    /// su `DiscoverableTimeout` (3 minutos por defecto).
    #[serde(default)]
    pub discoverable: bool,
    /// Hay una búsqueda de dispositivos en curso (`foo bluetooth scan`, u otro programa).
    #[serde(default)]
    pub discovering: bool,
    /// Dispositivos conectados ahora.
    pub connected: Vec<Device>,
    /// Todos los dispositivos emparejados (los conectados también).
    pub paired: Vec<Device>,
    /// Dispositivos cercanos con nombre que todavía no están emparejados, de mayor a menor señal.
    /// Solo hay algo si hubo una búsqueda hace poco (ver `foo bluetooth scan`); BlueZ los olvida a
    /// los pocos minutos.
    pub discovered: Vec<Device>,
}

/// Lo que se lee de BlueZ, con las rutas de D-Bus que hacen falta para actuar.
pub(crate) struct Objects {
    pub(crate) bluetooth: Bluetooth,
    pub(crate) adapter: String,
    /// Ruta de cada dispositivo con nombre (emparejado, conectado o cercano).
    pub(crate) devices: Vec<(String, Device)>,
}

pub(crate) fn bus() -> &'static str {
    if std::env::var("FOO_DBUS").is_ok_and(|v| v == "user") {
        "--user"
    } else {
        "--system"
    }
}

pub(crate) fn read_objects() -> Option<Objects> {
    let json = run(
        "busctl",
        &[
            bus(),
            "--json=short",
            "call",
            "org.bluez",
            "/",
            "org.freedesktop.DBus.ObjectManager",
            "GetManagedObjects",
        ],
    )?;
    parse_objects(&json)
}

pub fn read() -> Bluetooth {
    read_objects().map(|o| o.bluetooth).unwrap_or_default()
}

/// Enciende o apaga el adaptador. Al apagarlo se cortan las conexiones.
pub fn set_powered(on: bool) -> Result<()> {
    set_adapter_flag("Powered", on)
}

/// Hace al equipo visible (o no) para otros dispositivos Bluetooth. BlueZ lo vuelve a esconder
/// solo pasado su `DiscoverableTimeout` (3 minutos por defecto, en `/etc/bluetooth/main.conf`): no se
/// cambia, así no queda visible para siempre por olvido.
pub fn set_discoverable(on: bool) -> Result<()> {
    let objects = read_objects().ok_or_else(unavailable)?;
    if on && !objects.bluetooth.powered {
        return Err(Error::Invalid(t!("system-pairing-bluetooth-off")));
    }
    write_flag(&objects.adapter, "Discoverable", on)
}

fn set_adapter_flag(property: &str, on: bool) -> Result<()> {
    let objects = read_objects().ok_or_else(unavailable)?;
    write_flag(&objects.adapter, property, on)
}

fn write_flag(adapter: &str, property: &str, on: bool) -> Result<()> {
    let args = adapter_flag_args(bus(), adapter, property, on);
    run_checked("busctl", &args, WRITE_TIMEOUT).map(|_| ()).map_err(|e| e.into_error("busctl", "BlueZ"))
}

/// Los argumentos de `busctl` para cambiar una propiedad booleana del adaptador (`Powered`,
/// `Discoverable`).
pub fn adapter_flag_args<'a>(bus: &'a str, adapter: &'a str, property: &'a str, on: bool) -> Vec<&'a str> {
    vec![
        bus,
        "set-property",
        "org.bluez",
        adapter,
        "org.bluez.Adapter1",
        property,
        "b",
        if on { "true" } else { "false" },
    ]
}

/// Conecta un dispositivo emparejado, por nombre o por dirección.
pub fn connect(target: &str) -> Result<Device> {
    act_on(target, "Connect", CONNECT_TIMEOUT)
}

/// Desconecta un dispositivo emparejado, por nombre o por dirección.
pub fn disconnect(target: &str) -> Result<Device> {
    act_on(target, "Disconnect", WRITE_TIMEOUT)
}

/// Olvida un dispositivo emparejado: lo desempareja y lo saca de la lista.
pub fn forget(target: &str) -> Result<Device> {
    let objects = read_objects().ok_or_else(unavailable)?;
    let known: Vec<_> = objects.devices.iter().filter(|(_, d)| d.paired || d.connected).cloned().collect();
    let (path, device) = resolve(&known, target)?;
    run_checked(
        "busctl",
        &[bus(), "call", "org.bluez", &objects.adapter, "org.bluez.Adapter1", "RemoveDevice", "o", &path],
        WRITE_TIMEOUT,
    )
    .map_err(|e| e.into_error("busctl", "BlueZ"))?;
    Ok(Device { connected: false, paired: false, ..device })
}

fn act_on(target: &str, method: &str, timeout: Duration) -> Result<Device> {
    let objects = read_objects().ok_or_else(unavailable)?;
    let known: Vec<_> = objects.devices.iter().filter(|(_, d)| d.paired || d.connected).cloned().collect();
    let (path, device) = resolve(&known, target)?;
    run_checked("busctl", &[bus(), "call", "org.bluez", &path, "org.bluez.Device1", method], timeout)
        .map_err(|e| e.into_error("busctl", "BlueZ"))?;
    // Lo que se devuelve es el dispositivo ya en su estado nuevo.
    Ok(Device { connected: method == "Connect", paired: true, ..device })
}

pub(crate) fn unavailable() -> Error {
    Error::Unavailable(t!("system-bluetooth-no-adapter"))
}

/// Busca un dispositivo por dirección o por nombre (sin distinguir mayúsculas).
pub(crate) fn resolve(devices: &[(String, Device)], target: &str) -> Result<(String, Device)> {
    let matches: Vec<_> = devices
        .iter()
        .filter(|(_, d)| d.address.eq_ignore_ascii_case(target) || d.name.eq_ignore_ascii_case(target))
        .collect();
    match matches.as_slice() {
        [(path, device)] => Ok((path.clone(), device.clone())),
        [] => Err(Error::Invalid(t!("system-bluetooth-no-paired-device", name = target))),
        _ => Err(Error::Invalid(t!("system-bluetooth-ambiguous-device", name = target))),
    }
}

/// Interpreta la respuesta de `GetManagedObjects`. `None` si no hay ningún adaptador.
pub fn parse(json: &str) -> Option<Bluetooth> {
    parse_objects(json).map(|o| o.bluetooth)
}

fn parse_objects(json: &str) -> Option<Objects> {
    let reply: Value = serde_json::from_str(json).ok()?;
    let objects = reply.get("data")?.get(0)?.as_object()?;

    let prop = |interfaces: &Value, interface: &str, name: &str| -> Option<Value> {
        Some(interfaces.get(interface)?.get(name)?.get("data")?.clone())
    };
    let yes = |v: Option<Value>| v == Some(Value::Bool(true));

    let mut adapter = None;
    let mut powered = false;
    let mut discoverable = false;
    let mut discovering = false;
    let mut devices = Vec::new();
    for (path, interfaces) in objects {
        if interfaces.get("org.bluez.Adapter1").is_some() {
            adapter.get_or_insert_with(|| path.clone());
            powered |= yes(prop(interfaces, "org.bluez.Adapter1", "Powered"));
            discoverable |= yes(prop(interfaces, "org.bluez.Adapter1", "Discoverable"));
            discovering |= yes(prop(interfaces, "org.bluez.Adapter1", "Discovering"));
        }
        if interfaces.get("org.bluez.Device1").is_none() {
            continue;
        }
        let connected = yes(prop(interfaces, "org.bluez.Device1", "Connected"));
        let paired = yes(prop(interfaces, "org.bluez.Device1", "Paired"));
        let text = |name: &str| {
            prop(interfaces, "org.bluez.Device1", name)
                .and_then(|v| v.as_str().map(str::to_string))
                .filter(|s| !s.is_empty())
        };
        // Un dispositivo sin nombre (solo se conoce su dirección) no sirve para elegirlo.
        // `Name` es el nombre que informa el dispositivo; `Alias`, el que se le puso, y si no
        // hay ninguno BlueZ usa la dirección.
        if !(connected || paired) && text("Name").is_none() {
            continue;
        }
        let Some(name) = text("Alias").or_else(|| text("Name")) else { continue };
        devices.push((
            path.clone(),
            Device {
                name,
                address: text("Address").unwrap_or_default(),
                icon: text("Icon"),
                battery: prop(interfaces, "org.bluez.Battery1", "Percentage")
                    .and_then(|v| v.as_u64())
                    .map(|p| p as u32),
                connected,
                paired,
                rssi: prop(interfaces, "org.bluez.Device1", "RSSI")
                    .and_then(|v| v.as_i64())
                    .map(|r| r as i32),
            },
        ));
    }
    devices.sort_by(|a, b| a.1.name.cmp(&b.1.name).then(a.1.address.cmp(&b.1.address)));

    let adapter = adapter?;
    let mut discovered: Vec<Device> =
        devices.iter().filter(|(_, d)| !d.paired && !d.connected).map(|(_, d)| d.clone()).collect();
    // La señal más fuerte primero (los que no la informan, al final).
    discovered.sort_by(|a, b| {
        b.rssi.unwrap_or(i32::MIN).cmp(&a.rssi.unwrap_or(i32::MIN)).then(a.name.cmp(&b.name))
    });
    Some(Objects {
        bluetooth: Bluetooth {
            available: true,
            powered,
            discoverable,
            discovering,
            connected: devices.iter().filter(|(_, d)| d.connected).map(|(_, d)| d.clone()).collect(),
            paired: devices.iter().filter(|(_, d)| d.paired || d.connected).map(|(_, d)| d.clone()).collect(),
            discovered,
        },
        adapter,
        devices,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    // Forma real de `busctl --system --json=short call org.bluez / \
    // org.freedesktop.DBus.ObjectManager GetManagedObjects` (direcciones y nombres cambiados).
    const REPLY: &str = r#"{"type":"a{oa{sa{sv}}}","data":[{
        "/org/bluez":{"org.bluez.AgentManager1":{}},
        "/org/bluez/hci0":{"org.bluez.Adapter1":{
            "Address":{"type":"s","data":"00:11:22:33:44:55"},
            "Alias":{"type":"s","data":"mi-pc"},
            "Powered":{"type":"b","data":true},
            "Discoverable":{"type":"b","data":false},
            "Discovering":{"type":"b","data":true}}},
        "/org/bluez/hci0/dev_AA_BB_CC_DD_EE_01":{
            "org.bluez.Device1":{
                "Address":{"type":"s","data":"AA:BB:CC:DD:EE:01"},
                "Name":{"type":"s","data":"Parlante"},
                "Alias":{"type":"s","data":"Parlante de la sala"},
                "Icon":{"type":"s","data":"audio-card"},
                "Paired":{"type":"b","data":true},
                "Connected":{"type":"b","data":true}},
            "org.bluez.Battery1":{"Percentage":{"type":"y","data":80}}},
        "/org/bluez/hci0/dev_AA_BB_CC_DD_EE_02":{
            "org.bluez.Device1":{
                "Address":{"type":"s","data":"AA:BB:CC:DD:EE:02"},
                "Name":{"type":"s","data":"Teclado"},
                "Paired":{"type":"b","data":true},
                "Connected":{"type":"b","data":false}}},
        "/org/bluez/hci0/dev_AA_BB_CC_DD_EE_03":{
            "org.bluez.Device1":{
                "Address":{"type":"s","data":"AA:BB:CC:DD:EE:03"},
                "Name":{"type":"s","data":"Desconocido"},
                "Paired":{"type":"b","data":false},
                "Connected":{"type":"b","data":false},
                "RSSI":{"type":"n","data":-80}}},
        "/org/bluez/hci0/dev_AA_BB_CC_DD_EE_04":{
            "org.bluez.Device1":{
                "Address":{"type":"s","data":"AA:BB:CC:DD:EE:04"},
                "Name":{"type":"s","data":"Mouse cercano"},
                "Alias":{"type":"s","data":"Mouse cercano"},
                "Icon":{"type":"s","data":"input-mouse"},
                "Paired":{"type":"b","data":false},
                "Connected":{"type":"b","data":false},
                "RSSI":{"type":"n","data":-45}}},
        "/org/bluez/hci0/dev_AA_BB_CC_DD_EE_05":{
            "org.bluez.Device1":{
                "Address":{"type":"s","data":"AA:BB:CC:DD:EE:05"},
                "Alias":{"type":"s","data":"AA-BB-CC-DD-EE-05"},
                "Paired":{"type":"b","data":false},
                "Connected":{"type":"b","data":false},
                "RSSI":{"type":"n","data":-30}}}
    }]}"#;

    #[test]
    fn reads_adapter_connected_and_paired_devices() {
        let bt = parse(REPLY).unwrap();
        assert!(bt.available && bt.powered);
        assert_eq!(
            bt.connected,
            vec![Device {
                name: "Parlante de la sala".into(),
                address: "AA:BB:CC:DD:EE:01".into(),
                icon: Some("audio-card".into()),
                battery: Some(80),
                connected: true,
                paired: true,
                rssi: None,
            }]
        );
        // Los emparejados incluyen al conectado; los cercanos no.
        let names: Vec<_> = bt.paired.iter().map(|d| d.name.as_str()).collect();
        assert_eq!(names, ["Parlante de la sala", "Teclado"]);
        assert!(!bt.paired[1].connected);
    }

    #[test]
    fn nearby_devices_are_the_named_unpaired_ones_strongest_first() {
        let bt = parse(REPLY).unwrap();
        // El de dirección sin nombre (EE:05) no sirve para elegirlo y no aparece.
        let near: Vec<_> = bt.discovered.iter().map(|d| (d.name.as_str(), d.rssi)).collect();
        assert_eq!(near, [("Mouse cercano", Some(-45)), ("Desconocido", Some(-80))]);
        assert!(bt.discovered.iter().all(|d| !d.paired && !d.connected));
        assert_eq!(bt.discovered[0].icon.as_deref(), Some("input-mouse"));
    }

    #[test]
    fn visible_and_searching() {
        let bt = parse(REPLY).unwrap();
        assert!(!bt.discoverable && bt.discovering);
        let visible = REPLY.replace(
            r#""Discoverable":{"type":"b","data":false}"#,
            r#""Discoverable":{"type":"b","data":true}"#,
        );
        assert!(parse(&visible).unwrap().discoverable);
        // Un `food` viejo no manda estos campos.
        let old: Bluetooth = serde_json::from_str(
            r#"{"available":true,"powered":true,"connected":[],"paired":[],"discovered":[]}"#,
        )
        .unwrap();
        assert!(!old.discoverable && !old.discovering);
    }

    #[test]
    fn busctl_arguments_for_adapter_flags() {
        assert_eq!(
            adapter_flag_args("--system", "/org/bluez/hci0", "Discoverable", true),
            [
                "--system",
                "set-property",
                "org.bluez",
                "/org/bluez/hci0",
                "org.bluez.Adapter1",
                "Discoverable",
                "b",
                "true"
            ]
        );
        assert_eq!(adapter_flag_args("--user", "/org/bluez/hci1", "Powered", false)[7], "false");
    }

    #[test]
    fn powered_off_adapter() {
        let off =
            REPLY.replace(r#""Powered":{"type":"b","data":true}"#, r#""Powered":{"type":"b","data":false}"#);
        let bt = parse(&off).unwrap();
        assert!(bt.available && !bt.powered);
    }

    #[test]
    fn no_adapter_means_unavailable() {
        let none = r#"{"type":"a{oa{sa{sv}}}","data":[{"/org/bluez":{"org.bluez.AgentManager1":{}}}]}"#;
        assert!(parse(none).is_none());
        assert!(parse("no es json").is_none());
    }

    #[test]
    fn finds_the_adapter_and_device_paths() {
        let objects = parse_objects(REPLY).unwrap();
        assert_eq!(objects.adapter, "/org/bluez/hci0");
        let (path, device) = resolve(&objects.devices, "teclado").unwrap();
        assert_eq!(
            (path.as_str(), device.name.as_str()),
            ("/org/bluez/hci0/dev_AA_BB_CC_DD_EE_02", "Teclado")
        );
        // Por dirección, sin distinguir mayúsculas.
        let (path, _) = resolve(&objects.devices, "aa:bb:cc:dd:ee:01").unwrap();
        assert_eq!(path, "/org/bluez/hci0/dev_AA_BB_CC_DD_EE_01");
    }

    #[test]
    fn resolve_rejects_unknown_and_ambiguous() {
        let objects = parse_objects(REPLY).unwrap();
        // Para conectar o desconectar solo valen los emparejados.
        let known: Vec<_> =
            objects.devices.iter().filter(|(_, d)| d.paired || d.connected).cloned().collect();
        assert!(matches!(resolve(&known, "Mouse"), Err(Error::Invalid(_))));
        assert!(resolve(&known, "Desconocido").is_err());
        let mut twice = known.clone();
        let mut copy = twice[1].clone();
        copy.0.push_str("_b");
        copy.1.address = "AA:BB:CC:DD:EE:99".into();
        twice.push(copy);
        foo_i18n::set_language("es");
        assert!(matches!(resolve(&twice, "Teclado"), Err(Error::Invalid(m)) if m.contains("varios")));
        // La dirección sigue desambiguando.
        assert!(resolve(&twice, "AA:BB:CC:DD:EE:99").is_ok());
    }
}
