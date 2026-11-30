use std::fmt;

use foo_i18n::t;

/// Errores de la capa de compositores.
#[derive(Debug)]
pub enum Error {
    /// No se detectó ningún compositor soportado.
    NoCompositor,
    /// Se detectó un compositor pero foo se compiló sin su adaptador.
    Unsupported(&'static str),
    /// Un argumento del usuario no es válido.
    InvalidArgument(String),
    Io(std::io::Error),
    Json(serde_json::Error),
    /// El compositor respondió algo inesperado o un error.
    Protocol(String),
}

pub type Result<T> = std::result::Result<T, Error>;

impl Error {
    /// Nombre estable del tipo de error, para la salida `--json`.
    pub fn kind(&self) -> &'static str {
        match self {
            Error::NoCompositor => "no_compositor",
            Error::Unsupported(_) => "unsupported",
            Error::InvalidArgument(_) => "invalid_argument",
            Error::Io(_) => "io",
            Error::Json(_) => "json",
            Error::Protocol(_) => "protocol",
        }
    }
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::NoCompositor => f.write_str(&t!("compositor-none-detected")),
            Error::Unsupported(name) => f.write_str(&t!("compositor-unsupported", name = *name)),
            Error::InvalidArgument(msg) => f.write_str(&t!("compositor-invalid-argument", reason = msg)),
            Error::Io(e) => f.write_str(&t!("compositor-io-error", reason = e.to_string())),
            Error::Json(e) => f.write_str(&t!("compositor-json-error", reason = e.to_string())),
            Error::Protocol(msg) => write!(f, "{msg}"),
        }
    }
}

impl std::error::Error for Error {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Error::Io(e) => Some(e),
            Error::Json(e) => Some(e),
            _ => None,
        }
    }
}

impl From<std::io::Error> for Error {
    fn from(e: std::io::Error) -> Self {
        Error::Io(e)
    }
}

impl From<serde_json::Error> for Error {
    fn from(e: serde_json::Error) -> Self {
        Error::Json(e)
    }
}
