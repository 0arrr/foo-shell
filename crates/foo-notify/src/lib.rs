//! El servidor de notificaciones de foo.
//!
//! Implementa `org.freedesktop.Notifications` (la especificación de notificaciones de escritorio,
//! versión 1.2) dentro de `food`: las aplicaciones mandan sus avisos por D-Bus, acá se guardan, y la
//! UI solo los dibuja. Decisiones: `docs/adr/0019-servidor-de-notifications.md`.
//!
//! - [`model`]: lo que se guarda de cada notificación y lo que sale por `--json`.
//! - [`store`]: la lógica, sin D-Bus: identificadores, reemplazos, vencimientos, «no molestar» y el
//!   tope del historial. Es lo que se prueba a fondo.
//! - [`markup`]: deja pasar del cuerpo de una notificación solo el marcado seguro (nada de imágenes).
//! - [`png`]: convierte las imágenes crudas que mandan las aplicaciones (`image-data`) en un PNG que
//!   la UI pueda mostrar.
//! - [`sound`]: el sonido de las notificaciones, con el reproductor que haya instalado.
//! - [`server`]: el objeto de D-Bus y el [`server::Service`] que usa `food`.

use std::fmt;
use std::time::{SystemTime, UNIX_EPOCH};

pub mod markup;
pub mod model;
pub mod png;
pub mod server;
pub mod sound;
pub mod store;

pub use model::{Action, CloseReason, Notification, Urgency};
pub use server::Service;
pub use sound::Sound;
pub use store::{AppSummary, NewNotification, Settings, Snapshot, Store};

/// Por qué falló algo.
#[derive(Debug)]
pub enum Error {
    /// El servicio no está disponible (por ejemplo, otro servidor ocupa el nombre de D-Bus).
    Unavailable(String),
    /// El pedido no es válido (una notificación o una acción que no existe...).
    Invalid(String),
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::Unavailable(m) | Error::Invalid(m) => write!(f, "{m}"),
        }
    }
}

impl std::error::Error for Error {}

pub type Result<T> = std::result::Result<T, Error>;

/// Milisegundos desde el 1 de enero de 1970.
pub fn now_ms() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_millis() as u64).unwrap_or(0)
}
