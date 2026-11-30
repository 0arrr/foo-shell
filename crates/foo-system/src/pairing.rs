//! Búsqueda y emparejamiento de dispositivos Bluetooth.
//!
//! A diferencia del resto de `foo-system` (que llama a herramientas de una sola vez), esto
//! necesita una conexión a D-Bus que **siga viva**: BlueZ corta la búsqueda en cuanto se cierra
//! la conexión que la inició, y para emparejar hace falta un *agente* (un objeto D-Bus propio)
//! que responda a las preguntas de BlueZ durante el proceso. Por eso usa `zbus`.
//!
//! Alcance: dispositivos que se emparejan sin pedir nada (*Just Works*, la mayoría de los
//! mouses, auriculares y parlantes) y los que piden un PIN fijo que se le pasa a [`pair`]. Un
//! dispositivo que exige comparar o escribir un código de seis cifras todavía no se puede
//! emparejar desde acá.
//!
//! Con `FOO_DBUS=user` habla con el bus de la sesión (ver `bluetooth.rs`), para probar contra un
//! BlueZ simulado.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{mpsc, Arc};
use std::time::{Duration, Instant};

use foo_i18n::t;
use zbus::blocking::{Connection, ConnectionBuilder, Proxy};
use zbus::fdo;
use zbus::zvariant::{ObjectPath, Value};

use crate::bluetooth::{self, Device};
use crate::{Error, Result};

const AGENT_PATH: &str = "/org/foo/agent";
/// Cuánto se espera a que BlueZ termine de emparejar antes de cancelar.
const PAIR_TIMEOUT: Duration = Duration::from_secs(60);

/// El agente que atiende a BlueZ mientras se empareja.
struct Agent {
    pin: Option<String>,
    /// Se marca cuando BlueZ pidió un código y no había uno para darle.
    asked_for_pin: Arc<AtomicBool>,
}

// Los errores del agente son la respuesta a BlueZ, no un texto para la persona: el motivo que se
// le muestra sale de `dbus_error` o de `pair_registered`.
#[zbus::interface(name = "org.bluez.Agent1")]
impl Agent {
    fn release(&self) {}

    fn request_pin_code(&self, _device: ObjectPath<'_>) -> fdo::Result<String> {
        match &self.pin {
            Some(pin) => Ok(pin.clone()),
            None => {
                self.asked_for_pin.store(true, Ordering::SeqCst);
                Err(fdo::Error::Failed("hace falta un PIN".into())) // i18n: no
            }
        }
    }

    fn display_pin_code(&self, _device: ObjectPath<'_>, _pincode: String) {}

    fn request_passkey(&self, _device: ObjectPath<'_>) -> fdo::Result<u32> {
        match self.pin.as_deref().and_then(|p| p.parse::<u32>().ok()) {
            Some(passkey) => Ok(passkey),
            None => {
                self.asked_for_pin.store(true, Ordering::SeqCst);
                Err(fdo::Error::Failed("hace falta un código".into())) // i18n: no
            }
        }
    }

    fn display_passkey(&self, _device: ObjectPath<'_>, _passkey: u32, _entered: u16) {}

    // Con la capacidad `NoInputNoOutput` BlueZ no debería preguntar esto; si pregunta, el
    // dispositivo exige comparar un código y no se acepta a ciegas.
    fn request_confirmation(&self, _device: ObjectPath<'_>, _passkey: u32) -> fdo::Result<()> {
        let reason = "el dispositivo pide confirmar un código"; // i18n: no
        Err(fdo::Error::Failed(reason.into()))
    }

    fn request_authorization(&self, _device: ObjectPath<'_>) -> fdo::Result<()> {
        Err(fdo::Error::Failed("autorización no soportada".into())) // i18n: no
    }

    // El emparejamiento ya lo pidió el usuario: los servicios del dispositivo se aceptan.
    fn authorize_service(&self, _device: ObjectPath<'_>, _uuid: String) -> fdo::Result<()> {
        Ok(())
    }

    fn cancel(&self) {}
}

fn builder() -> zbus::Result<ConnectionBuilder<'static>> {
    if bluetooth::bus() == "--user" {
        ConnectionBuilder::session()
    } else {
        ConnectionBuilder::system()
    }
}

fn dbus_error(e: zbus::Error) -> Error {
    match &e {
        zbus::Error::MethodError(name, detail, _) => {
            let detail = detail.clone().unwrap_or_default();
            let message = match name.rsplit('.').next().unwrap_or("") {
                "AuthenticationFailed" => t!("system-pairing-authentication-failed"),
                "AuthenticationCanceled" | "AuthenticationRejected" => t!("system-pairing-rejected"),
                "AuthenticationTimeout" => t!("system-pairing-device-timeout"),
                "AlreadyExists" => t!("system-pairing-already-paired"),
                "InProgress" => t!("system-pairing-in-progress"),
                "ConnectionAttemptFailed" => t!("system-pairing-connection-failed"),
                "NotReady" => t!("system-pairing-adapter-not-ready"),
                _ if detail.is_empty() => name.to_string(),
                _ => detail,
            };
            Error::Failed(message)
        }
        zbus::Error::InputOutput(_) | zbus::Error::Address(_) => {
            Error::Unavailable(t!("system-pairing-dbus-unavailable"))
        }
        other => Error::Failed(other.to_string()),
    }
}

fn proxy<'a>(conn: &Connection, path: &'a str, interface: &'a str) -> Result<Proxy<'a>> {
    Proxy::new(conn, "org.bluez", path, interface).map_err(dbus_error)
}

/// Busca dispositivos cercanos durante `seconds` y devuelve los que quedaron a la vista (con
/// nombre y sin emparejar), de mayor a menor señal.
pub fn scan(seconds: u64) -> Result<Vec<Device>> {
    let objects = bluetooth::read_objects().ok_or_else(bluetooth::unavailable)?;
    if !objects.bluetooth.powered {
        return Err(Error::Invalid(t!("system-pairing-bluetooth-off")));
    }
    let conn = builder().and_then(|b| b.build()).map_err(dbus_error)?;
    let adapter = proxy(&conn, &objects.adapter, "org.bluez.Adapter1")?;
    // Filtro de esta conexión: transporte automático (clásico y de baja energía), que es lo que
    // BlueZ hace por defecto, pero dicho de forma explícita. Si falla se busca igual.
    let filter = std::collections::HashMap::from([("Transport", Value::from("auto"))]);
    let _ = adapter.call_method("SetDiscoveryFilter", &(filter,));
    adapter.call_method("StartDiscovery", &()).map_err(dbus_error)?;

    // La búsqueda dura lo que dure esta conexión, así que se espera acá.
    let deadline = Instant::now() + Duration::from_secs(seconds);
    while Instant::now() < deadline {
        std::thread::sleep(Duration::from_millis(200));
    }
    // Si no se puede detener, se cierra la conexión y BlueZ la corta solo.
    let _ = adapter.call_method("StopDiscovery", &());

    Ok(bluetooth::read().discovered)
}

/// Empareja un dispositivo que BlueZ ya vio (hay que buscar antes con [`scan`]), lo marca como
/// de confianza para que se reconecte solo y trata de conectarlo. `target` es el nombre o la
/// dirección; `pin`, el código para los dispositivos que lo piden.
///
/// El dispositivo tiene que estar en modo de emparejamiento. Devuelve el dispositivo ya
/// emparejado (y conectado, si se pudo).
pub fn pair(target: &str, pin: Option<&str>) -> Result<Device> {
    let objects = bluetooth::read_objects().ok_or_else(bluetooth::unavailable)?;
    if !objects.bluetooth.powered {
        return Err(Error::Invalid(t!("system-pairing-bluetooth-off")));
    }
    let nearby: Vec<_> = objects.devices.iter().filter(|(_, d)| !d.paired).cloned().collect();
    if nearby
        .iter()
        .all(|(_, d)| !d.name.eq_ignore_ascii_case(target) && !d.address.eq_ignore_ascii_case(target))
    {
        // Ya emparejado o que BlueZ nunca vio: se distingue para dar un mensaje útil.
        let already = objects.devices.iter().any(|(_, d)| {
            d.paired && (d.name.eq_ignore_ascii_case(target) || d.address.eq_ignore_ascii_case(target))
        });
        return Err(Error::Invalid(if already {
            t!("system-pairing-target-already-paired", name = target)
        } else {
            t!("system-pairing-target-not-seen", name = target)
        }));
    }
    let (path, device) = bluetooth::resolve(&nearby, target)?;

    let asked = Arc::new(AtomicBool::new(false));
    let agent = Agent { pin: pin.map(str::to_string), asked_for_pin: Arc::clone(&asked) };
    let conn =
        builder().and_then(|b| b.serve_at(AGENT_PATH, agent)).and_then(|b| b.build()).map_err(dbus_error)?;

    // Se registra el agente. `NoInputNoOutput` hace que los dispositivos que pueden emparejarse
    // sin intervención lo hagan así.
    let manager = proxy(&conn, "/org/bluez", "org.bluez.AgentManager1")?;
    let agent_path = ObjectPath::try_from(AGENT_PATH).map_err(|e| Error::Failed(e.to_string()))?;
    manager.call_method("RegisterAgent", &(&agent_path, "NoInputNoOutput")).map_err(dbus_error)?;

    let result = pair_registered(&conn, &path, &asked);
    let _ = manager.call_method("UnregisterAgent", &(&agent_path,));
    result?;

    // Estado final: se relee para devolver lo que quedó de verdad.
    let after = bluetooth::read();
    Ok(after
        .paired
        .into_iter()
        .find(|d| d.address == device.address)
        .unwrap_or(Device { paired: true, ..device }))
}

/// Los pasos que necesitan el agente registrado.
fn pair_registered(conn: &Connection, path: &str, asked_for_pin: &AtomicBool) -> Result<()> {
    let device = proxy(conn, path, "org.bluez.Device1")?;

    // `Pair` espera a que termine el emparejamiento. Va en otro hilo para poder ponerle límite.
    let (tx, rx) = mpsc::channel();
    let (thread_conn, thread_path) = (conn.clone(), path.to_string());
    std::thread::spawn(move || {
        let result = Proxy::new(&thread_conn, "org.bluez", thread_path.as_str(), "org.bluez.Device1")
            .and_then(|device| device.call_method("Pair", &()).map(|_| ()));
        let _ = tx.send(result);
    });
    match rx.recv_timeout(PAIR_TIMEOUT) {
        Ok(Ok(())) => {}
        // BlueZ pidió un PIN y no había uno que darle: se distingue de un rechazo cualquiera.
        Ok(Err(_)) if asked_for_pin.load(Ordering::SeqCst) => {
            return Err(Error::PinRequired(t!("system-pairing-pin-required")));
        }
        Ok(Err(e)) => return Err(dbus_error(e)),
        Err(_) => {
            let _ = device.call_method("CancelPairing", &());
            return Err(Error::Failed(t!("system-pairing-timeout")));
        }
    }

    // De confianza: así el dispositivo se reconecta solo la próxima vez. Si falla no es grave.
    let _ = device.set_property("Trusted", true);
    // Muchos dispositivos (mouses, teclados) se conectan solos al emparejar; si no, se intenta.
    let _ = device.call_method("Connect", &());
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn make_agent(pin: Option<&str>) -> (Agent, Arc<AtomicBool>) {
        let asked = Arc::new(AtomicBool::new(false));
        (Agent { pin: pin.map(str::to_string), asked_for_pin: Arc::clone(&asked) }, asked)
    }

    fn device() -> ObjectPath<'static> {
        ObjectPath::try_from("/org/bluez/hci0/dev_AA_BB_CC_DD_EE_FF").unwrap()
    }

    #[test]
    fn gives_the_pin_when_there_is_one() {
        let (agent, asked) = make_agent(Some("0000"));
        assert_eq!(agent.request_pin_code(device()).unwrap(), "0000");
        assert_eq!(agent.request_passkey(device()).unwrap(), 0);
        assert!(!asked.load(Ordering::SeqCst));
        let (agent, _) = make_agent(Some("123456"));
        assert_eq!(agent.request_passkey(device()).unwrap(), 123_456);
    }

    #[test]
    fn remembers_that_a_pin_was_needed() {
        let (a, asked) = make_agent(None);
        assert!(a.request_pin_code(device()).is_err());
        assert!(asked.load(Ordering::SeqCst));
        // Un código que no es un número no sirve de passkey.
        let (a, asked) = make_agent(Some("abcd"));
        assert!(a.request_passkey(device()).is_err());
        assert!(asked.load(Ordering::SeqCst));
    }

    #[test]
    fn never_accepts_a_code_comparison_or_an_authorization_blindly() {
        let (a, _) = make_agent(None);
        assert!(a.request_confirmation(device(), 123_456).is_err());
        assert!(a.request_authorization(device()).is_err());
        // Los servicios de un dispositivo que el usuario ya eligió emparejar sí se aceptan.
        assert!(a.authorize_service(device(), "0000110b-0000-1000-8000-00805f9b34fb".into()).is_ok());
    }
}
