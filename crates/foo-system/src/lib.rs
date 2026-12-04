//! Estado y control del sistema para foo: audio, red, Bluetooth, batería, brillo y reproductores.
//!
//! Habla con el sistema a través de herramientas que ya están en casi cualquier escritorio
//! Linux (`wpctl` de PipeWire, `nmcli` de NetworkManager y `busctl` de systemd para BlueZ); la batería
//! se lee directo de `/sys/class/power_supply`, y el brillo de `/sys/class/backlight`.
//! Si falta una, ese módulo queda como no disponible (`available: false`) en vez de fallar.
//!
//! Lo usan `foo` (comandos `volume`, `network`, `bluetooth` y `system`) y `food` (que mantiene
//! el estado al día para la UI). Decisión: docs/adr/0007-modulos-del-system.md.

use std::fmt;

use serde::{Deserialize, Serialize};

pub mod airplane;
pub mod audio;
pub mod battery;
pub mod bluetooth;
pub mod brightness;
pub mod caps_lock;
pub mod connections;
pub mod dates;
pub mod ddc;
pub mod events;
mod exec;
pub mod logind;
pub mod machine;
pub mod media;
pub mod mixer;
pub mod network;
pub mod night;
pub mod pairing;
pub mod power_profile;
pub mod processes;
pub mod rgb;
pub mod stats;
pub mod weather;

pub use audio::Audio;
pub use battery::{Battery, BatteryState};
pub use bluetooth::Bluetooth;
pub use brightness::Brightness;
pub use network::Network;

#[derive(Debug)]
pub enum Error {
    /// Falta la herramienta o el servicio que hace falta.
    Unavailable(String),
    /// El valor pedido no es válido.
    Invalid(String),
    /// La herramienta o el servicio rechazó la operación o falló.
    Failed(String),
    /// El dispositivo pide un código (PIN) para emparejarse y no se le dio uno.
    PinRequired(String),
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::Unavailable(msg) | Error::Invalid(msg) | Error::Failed(msg) | Error::PinRequired(msg) => {
                write!(f, "{msg}")
            }
        }
    }
}

impl std::error::Error for Error {}

pub type Result<T> = std::result::Result<T, Error>;

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct System {
    pub audio: Audio,
    pub network: Network,
    pub bluetooth: Bluetooth,
    pub battery: Battery,
    /// El brillo de la pantalla. Un `food` viejo no lo manda: por eso tiene valor por defecto.
    #[serde(default)]
    pub brightness: Brightness,
    /// El clima de la ciudad configurada. Lo pide y lo completa `food` (ver [`weather`]);
    /// [`System::read`] lo deja como no disponible.
    #[serde(default)]
    pub weather: weather::Weather,
    /// Bloq Mayús (para el OSD). Un `food` viejo no lo manda: por eso tiene valor por defecto.
    #[serde(default)]
    pub caps_lock: caps_lock::CapsLock,
}

impl System {
    /// Lee todo el estado. Nunca falla: lo que no responde queda como no disponible.
    pub fn read() -> Self {
        Self {
            audio: audio::read(),
            network: network::read(),
            bluetooth: bluetooth::read(),
            battery: battery::read(),
            brightness: brightness::read(),
            weather: weather::Weather::default(),
            caps_lock: caps_lock::read(),
        }
    }
}
