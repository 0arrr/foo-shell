//! Lo que se guarda de cada notificación. Lo que sale por `--json` es un contrato: se pueden
//! agregar campos, no cambiar ni quitar los que hay.

use std::fmt;
use std::str::FromStr;

use foo_i18n::t;
use serde::Serialize;

/// Qué tan importante es una notificación (el hint `urgency` de la especificación).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Urgency {
    Low,
    #[default]
    Normal,
    /// Nunca vence sola y se muestra aunque esté activo «no molestar».
    Critical,
}

impl Urgency {
    /// El valor del hint `urgency`: 0, 1 o 2. Cualquier otro se toma como normal.
    pub fn from_hint(value: u8) -> Urgency {
        match value {
            0 => Urgency::Low,
            2 => Urgency::Critical,
            _ => Urgency::Normal,
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Urgency::Low => "low",
            Urgency::Normal => "normal",
            Urgency::Critical => "critical",
        }
    }
}

impl FromStr for Urgency {
    type Err = String;

    fn from_str(s: &str) -> Result<Urgency, String> {
        match s {
            "low" => Ok(Urgency::Low),
            "normal" => Ok(Urgency::Normal),
            "critical" => Ok(Urgency::Critical),
            other => Err(t!("notify-urgency-unknown", urgency = other, valid = "low, normal, critical")),
        }
    }
}

impl fmt::Display for Urgency {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// Por qué se cerró una notificación: el código de `NotificationClosed` de la especificación.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CloseReason {
    /// Venció su tiempo.
    Expired = 1,
    /// La descartó el usuario.
    Dismissed = 2,
    /// La cerró la aplicación con `CloseNotification`.
    Closed = 3,
    /// Otro motivo (por ejemplo, se pasó del tope del historial).
    Undefined = 4,
}

impl CloseReason {
    pub fn code(self) -> u32 {
        self as u32
    }
}

/// Un botón de una notificación. `key` es lo que se le devuelve a la aplicación.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Action {
    pub key: String,
    pub label: String,
}

/// Una notificación.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Notification {
    pub id: u32,
    /// La aplicación que la mandó.
    pub app: String,
    /// El ícono de la aplicación: un nombre del tema o una ruta. Vacío si no hay.
    pub icon: String,
    /// Una imagen de la notificación (un avatar, una carátula...): la ruta de un PNG. Vacío si no
    /// hay.
    pub image: String,
    pub summary: String,
    /// El cuerpo, con el marcado simple de la especificación (`<b>`, `<i>`, `<u>`, `<a>`).
    pub body: String,
    pub urgency: Urgency,
    pub actions: Vec<Action>,
    pub category: String,
    /// El `.desktop` de la aplicación, si lo dijo.
    pub desktop_entry: String,
    /// Cuándo llegó, en milisegundos desde 1970.
    pub time_ms: u64,
    /// Se está mostrando como tarjeta. Una que ya venció o que llegó con «no molestar» activo queda
    /// solo en el historial.
    pub popup: bool,
    /// No va al historial: se muestra y se va.
    pub transient: bool,
    /// No se descarta al apretar uno de sus botones.
    pub resident: bool,
    /// Una barra de progreso, de 0 a 100 (el hint `value`). `null` si no tiene.
    pub progress: Option<u8>,
    /// Las claves de los botones son nombres de ícono (el hint `action-icons`): la UI dibuja el
    /// ícono en vez del texto.
    pub action_icons: bool,
    /// Cuándo deja de mostrarse como tarjeta (milisegundos desde 1970). Nunca vence si no hay.
    #[serde(skip)]
    pub expires_at_ms: Option<u64>,
    /// Lo que le faltaba para vencer cuando se la detuvo (el mouse encima): al soltarla sigue de ahí.
    #[serde(skip)]
    pub held_ms: Option<u64>,
}
