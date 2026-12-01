//! logind (bus del sistema), lo que necesita la pantalla de bloqueo de foo:
//!
//! - la señal `Lock` de la sesión (`loginctl lock-session`, `foo power lock`) para bloquear;
//! - `PrepareForSleep` para bloquear **antes** de suspender (`lock.before_sleep`), con un inhibidor
//!   «delay» que demora la suspensión hasta que la pantalla de bloqueo está puesta (o un máximo).
//!
//! Lo usa `food` (crates/food/src/lock.rs). Decisión: docs/adr/0018-dock-screenshots-lock.md.

use zbus::blocking::{Connection, Proxy};
use zbus::zvariant::{OwnedFd, OwnedObjectPath};

const DEST: &str = "org.freedesktop.login1";
const MANAGER_PATH: &str = "/org/freedesktop/login1";
const MANAGER: &str = "org.freedesktop.login1.Manager";
const SESSION: &str = "org.freedesktop.login1.Session";

/// Lo que avisa logind.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SessionEvent {
    /// Alguien pidió bloquear esta sesión.
    Lock,
    /// El equipo se va a suspender (`true`) o volvió (`false`).
    PrepareForSleep(bool),
}

/// Mientras exista, logind espera (hasta su `InhibitDelayMaxSec`, 5 s por defecto) antes de
/// suspender. Soltarlo deja seguir.
pub struct SleepInhibitor(#[allow(dead_code)] OwnedFd);

pub fn connect() -> zbus::Result<Connection> {
    Connection::system()
}

fn manager(conn: &Connection) -> zbus::Result<Proxy<'static>> {
    Proxy::new(conn, DEST, MANAGER_PATH, MANAGER)
}

/// La ruta de la sesión gráfica: la de `$XDG_SESSION_ID` o, si no está (food corre como servicio de
/// systemd del usuario, fuera de la sesión), la que logind elige para el usuario (`session/auto`).
pub fn session_path(conn: &Connection) -> zbus::Result<OwnedObjectPath> {
    let id = match std::env::var("XDG_SESSION_ID").ok().filter(|s| !s.is_empty()) {
        Some(id) => id,
        None => {
            let auto = Proxy::new(conn, DEST, "/org/freedesktop/login1/session/auto", SESSION)?;
            auto.get_property::<String>("Id")?
        }
    };
    manager(conn)?.call("GetSession", &(id,))
}

/// Pide el inhibidor «delay» de la suspensión.
pub fn inhibit_sleep(conn: &Connection, why: &str) -> zbus::Result<SleepInhibitor> {
    let fd: OwnedFd = manager(conn)?.call("Inhibit", &("sleep", "foo", why, "delay"))?;
    Ok(SleepInhibitor(fd))
}

/// Escucha la señal `Lock` de la sesión. Bloquea mientras la conexión siga viva.
pub fn watch_lock(conn: &Connection, on_event: &dyn Fn(SessionEvent)) -> zbus::Result<()> {
    let path = session_path(conn)?;
    let session = Proxy::new(conn, DEST, path, SESSION)?;
    for _ in session.receive_signal("Lock")? {
        on_event(SessionEvent::Lock);
    }
    Ok(())
}

/// Escucha `PrepareForSleep`. Bloquea mientras la conexión siga viva.
pub fn watch_sleep(conn: &Connection, on_event: &dyn Fn(SessionEvent)) -> zbus::Result<()> {
    for message in manager(conn)?.receive_signal("PrepareForSleep")? {
        if let Ok(going) = message.body().deserialize::<bool>() {
            on_event(SessionEvent::PrepareForSleep(going));
        }
    }
    Ok(())
}
