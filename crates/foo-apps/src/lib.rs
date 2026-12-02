//! Aplicaciones de escritorio para el lanzador de foo.
//!
//! - [`desktop`]: encuentra y lee las entradas `.desktop` (Desktop Entry Specification).
//! - [`search`]: busca por coincidencia aproximada y sube lo que más se usa.
//! - [`files`]: índice de archivos y carpetas para buscar por nombre.
//! - [`launcher`]: junta aplicaciones, ventanas, archivos, comandos y paquetes.
//! - [`edit`]: copiar, pegar y cortar en la ventana con foco (`Mod+C/V/X`).
//! - [`emoji`]: la tabla de emojis, su búsqueda y copiarlos al portapapeles.
//! - [`packages`]: búsqueda e instalación de paquetes de Arch (repositorios y AUR).
//! - [`clipboard`]: el historial del portapapeles (`cliphist`).
//! - [`history`]: cuenta qué se lanzó y cuándo.
//! - [`exec`]: convierte la línea `Exec=` en el comando a ejecutar.
//! - [`launch`]: lanza la aplicación, desacoplada de quien la lanzó.
//!
//! Lo usan `foo` (comandos `apps` y `launch`) y `food` (que mantiene el índice para la UI).
//! Decisión: docs/adr/0008-launcher.md.

use std::fmt;

use foo_i18n::t;

pub mod broker;
pub mod clipboard;
pub mod desktop;
pub mod distros;
pub mod dock;
pub mod edit;
pub mod emoji;
pub mod exec;
pub mod files;
pub mod history;
pub mod launch;
pub mod launcher;
pub mod packages;
pub mod search;

pub use desktop::{App, Sources};
pub use history::History;

#[derive(Debug)]
pub enum Error {
    /// No hay una aplicación con ese nombre o identificador.
    NotFound(String),
    /// El pedido no es válido (por ejemplo, un nombre ambiguo).
    Invalid(String),
    /// No se pudo lanzar.
    Launch(String),
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::NotFound(msg) | Error::Invalid(msg) | Error::Launch(msg) => write!(f, "{msg}"),
        }
    }
}

impl std::error::Error for Error {}

pub type Result<T> = std::result::Result<T, Error>;

/// Busca una aplicación por identificador (`firefox` o `firefox.desktop`) o, si no hay, por
/// nombre exacto (sin distinguir mayúsculas).
pub fn find<'a>(apps: &'a [App], target: &str) -> Result<&'a App> {
    let id = target.strip_suffix(".desktop").unwrap_or(target);
    if let Some(app) = apps.iter().find(|a| a.id.strip_suffix(".desktop").unwrap_or(&a.id) == id) {
        return Ok(app);
    }
    let by_name: Vec<&App> = apps.iter().filter(|a| a.name.eq_ignore_ascii_case(target)).collect();
    match by_name.as_slice() {
        [app] => Ok(app),
        [] => Err(Error::NotFound(t!("apps-app-not-found", name = target))),
        _ => Err(Error::Invalid(t!("apps-app-ambiguous", name = target))),
    }
}

/// El código de error de «Text file busy» en Linux (`ErrorKind::ExecutableFileBusy` se estabilizó en
/// Rust 1.83 y el proyecto declara una versión mínima anterior).
const ETXTBSY: i32 = 26;

/// Lanza `command`, reintentando unos instantes si el ejecutable está ocupado (`ETXTBSY`, «Text
/// file busy»). Pasa cuando otro hilo tiene abierto para escribir un ejecutable que se acaba de
/// crear (un `fork` en ese momento hereda el descriptor) y se lo intenta correr enseguida: con
/// los scripts que escriben los tests, y con un programa que se está actualizando. Reintentar es
/// inofensivo y resuelve el caso.
pub(crate) fn spawn(command: &mut std::process::Command) -> std::io::Result<std::process::Child> {
    let mut attempts = 0;
    loop {
        match command.spawn() {
            Err(e) if e.raw_os_error() == Some(ETXTBSY) && attempts < 50 => {
                attempts += 1;
                std::thread::sleep(std::time::Duration::from_millis(10));
            }
            other => return other,
        }
    }
}
