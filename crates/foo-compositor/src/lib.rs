//! Capa de compositores de foo.
//!
//! Define un modelo común ([`Output`], [`Workspace`], [`Window`], [`Event`]) y el
//! trait [`Compositor`], que implementa cada adaptador. Nada fuera de los módulos
//! de adaptador debería saber qué compositor está corriendo.

pub mod error;
pub mod event;
pub mod model;

#[cfg(feature = "hyprland")]
pub mod hyprland;
#[cfg(feature = "niri")]
pub mod niri;
#[cfg(feature = "umbriel")]
pub mod umbriel;

use std::env;

pub use error::{Error, Result};
pub use event::Event;
pub use model::{Output, Snapshot, Window, Workspace, WorkspaceRef};

/// Lo que todo adaptador de compositor tiene que saber hacer.
pub trait Compositor: Send {
    /// Nombre corto y estable: `"niri"`, `"hyprland"`, `"umbriel"`.
    fn name(&self) -> &'static str;

    fn outputs(&self) -> Result<Vec<Output>>;
    fn workspaces(&self) -> Result<Vec<Workspace>>;
    fn windows(&self) -> Result<Vec<Window>>;

    /// Enfoca un workspace. Enfocar el que ya está enfocado no es un error.
    fn focus_workspace(&self, target: &WorkspaceRef) -> Result<()>;

    /// Enfoca una ventana por su `id` (el de [`Window::id`]). Si está en otro workspace, el
    /// compositor cambia a ese workspace. Enfocar la que ya está enfocada no es un error.
    fn focus_window(&self, id: u64) -> Result<()>;

    /// Estado completo en un momento dado.
    fn snapshot(&self) -> Result<Snapshot> {
        let mut snapshot = Snapshot {
            compositor: self.name().to_string(),
            outputs: self.outputs()?,
            workspaces: self.workspaces()?,
            windows: self.windows()?,
        };
        snapshot.recount();
        Ok(snapshot)
    }

    /// Escucha eventos y llama a `on_event` con cada uno, ya normalizado.
    ///
    /// Bloquea hasta que `on_event` devuelve `false` (devuelve `Ok`) o hasta que
    /// el compositor corta la conexión (devuelve `Err`). Algunos compositores
    /// mandan el estado completo al principio y otros no: pedí un
    /// [`Compositor::snapshot`] antes y aplicá los eventos con [`Snapshot::apply`].
    fn subscribe(&self, on_event: &mut dyn FnMut(Event) -> bool) -> Result<()>;
}

/// «Sin compositor soportado»: lo que usa `food` en una sesión que no es de niri, de Hyprland ni de Umbriel.
///
/// No hay espacios de trabajo, ventanas ni eventos, así que la UI muestra solo lo que no depende del
/// compositor (notificaciones, música, CPU y memoria, brillo, temas, fondo, calendario, el
/// lanzador de aplicaciones...). Enfocar algo es un error que lo dice. Decisiones:
/// `docs/adr/0029-modo-sin-compositor.md`.
#[derive(Debug, Default)]
pub struct Detached;

impl Compositor for Detached {
    fn name(&self) -> &'static str {
        "none"
    }

    fn outputs(&self) -> Result<Vec<Output>> {
        Ok(Vec::new())
    }

    fn workspaces(&self) -> Result<Vec<Workspace>> {
        Ok(Vec::new())
    }

    fn windows(&self) -> Result<Vec<Window>> {
        Ok(Vec::new())
    }

    fn focus_workspace(&self, _target: &WorkspaceRef) -> Result<()> {
        Err(Error::NoCompositor)
    }

    fn focus_window(&self, _id: u64) -> Result<()> {
        Err(Error::NoCompositor)
    }

    /// No hay nada que escuchar: espera para siempre (el hilo que lo llama no tiene otra cosa que
    /// hacer).
    fn subscribe(&self, _on_event: &mut dyn FnMut(Event) -> bool) -> Result<()> {
        loop {
            std::thread::park();
        }
    }
}

/// Como [`connect`], pero si la sesión no es de un compositor soportado devuelve [`Detached`] en vez
/// de un error: lo usa `food`, que sirve muchas cosas que no dependen del compositor. Los demás
/// errores (el compositor no contesta, se compiló sin su adaptador) siguen siendo errores.
pub fn connect_or_detached() -> Result<Box<dyn Compositor>> {
    match connect() {
        Err(Error::NoCompositor) => Ok(Box::new(Detached)),
        other => other,
    }
}

/// Compositores que foo sabe reconocer.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Hyprland,
    Niri,
    Umbriel,
}

impl Kind {
    pub fn name(self) -> &'static str {
        match self {
            Kind::Hyprland => "hyprland",
            Kind::Niri => "niri",
            Kind::Umbriel => "umbriel",
        }
    }

    pub fn from_name(name: &str) -> Option<Kind> {
        match name.trim().to_ascii_lowercase().as_str() {
            "hyprland" => Some(Kind::Hyprland),
            "niri" => Some(Kind::Niri),
            "umbriel" => Some(Kind::Umbriel),
            _ => None,
        }
    }
}

/// Detecta el compositor de la sesión actual.
///
/// `FOO_COMPOSITOR` tiene prioridad; si no está, se miran las variables que
/// exporta cada compositor.
pub fn detect() -> Option<Kind> {
    if let Ok(forced) = env::var("FOO_COMPOSITOR") {
        return Kind::from_name(&forced);
    }
    if env::var_os("NIRI_SOCKET").is_some() {
        return Some(Kind::Niri);
    }
    if env::var_os("HYPRLAND_INSTANCE_SIGNATURE").is_some() {
        return Some(Kind::Hyprland);
    }
    if env::var_os("UMBRIEL_SOCKET").is_some() {
        return Some(Kind::Umbriel);
    }
    None
}

/// Detecta el compositor y se conecta con el adaptador que corresponde.
#[allow(unreachable_code)]
pub fn connect() -> Result<Box<dyn Compositor>> {
    match detect() {
        Some(Kind::Niri) => {
            #[cfg(feature = "niri")]
            return Ok(Box::new(niri::Niri::from_env()?));
            Err(Error::Unsupported("niri"))
        }
        Some(Kind::Hyprland) => {
            #[cfg(feature = "hyprland")]
            return Ok(Box::new(hyprland::Hyprland::from_env()?));
            Err(Error::Unsupported("hyprland"))
        }
        Some(Kind::Umbriel) => {
            #[cfg(feature = "umbriel")]
            return Ok(Box::new(umbriel::Umbriel::from_env()?));
            Err(Error::Unsupported("umbriel"))
        }
        None => Err(Error::NoCompositor),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detached_has_an_empty_snapshot_and_refuses_to_focus() {
        let detached = Detached;
        let snapshot = detached.snapshot().unwrap();
        assert_eq!(snapshot.compositor, "none");
        assert!(snapshot.outputs.is_empty() && snapshot.workspaces.is_empty() && snapshot.windows.is_empty());
        assert!(matches!(detached.focus_window(1), Err(Error::NoCompositor)));
        assert!(matches!(detached.focus_workspace(&WorkspaceRef::Id(1)), Err(Error::NoCompositor)));
    }

    #[test]
    fn kind_from_name() {
        assert_eq!(Kind::from_name("Niri"), Some(Kind::Niri));
        assert_eq!(Kind::from_name(" hyprland "), Some(Kind::Hyprland));
        assert_eq!(Kind::from_name("UMBRIEL"), Some(Kind::Umbriel));
        assert_eq!(Kind::from_name("sway"), None);
    }
}
