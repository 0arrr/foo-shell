//! Modelo común: lo que foo entiende por monitor, workspace y ventana, sin
//! importar qué compositor esté corriendo. La forma JSON de estos tipos es un
//! contrato público (ver AGENTS.md).

use std::str::FromStr;

use foo_i18n::t;
use serde::{Deserialize, Serialize};

use crate::{Error, Event, Keyboard};

/// Un monitor.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Output {
    /// Nombre del conector, por ejemplo `DP-1`.
    pub name: String,
    /// Es el monitor enfocado.
    pub focused: bool,
    /// Marca y modelo, si el compositor los da.
    pub description: Option<String>,
}

/// Un workspace.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Workspace {
    /// Identificador estable que da el compositor.
    pub id: i64,
    /// El número que ve el usuario: global en Hyprland, posición dentro de su
    /// monitor en Niri (empieza en 1). `0` si no tiene.
    pub idx: u32,
    /// Nombre, si el usuario le puso uno.
    pub name: Option<String>,
    /// Monitor donde está.
    pub output: Option<String>,
    /// Es el visible en su monitor.
    pub active: bool,
    /// Es el activo del monitor enfocado.
    pub focused: bool,
    /// Cantidad de ventanas.
    pub windows: u32,
    /// Tiene alguna ventana pidiendo atención.
    pub urgent: bool,
}

/// Cómo está puesta una ventana: lo que va cambiando `foo window cycle`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum WindowMode {
    /// En el mosaico (una columna de niri).
    Tiled,
    /// Flotando sobre las demás.
    Floating,
    /// En pantalla completa.
    Fullscreen,
}

/// Una ventana.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Window {
    pub id: u64,
    pub title: Option<String>,
    /// Identificador de la aplicación (`app_id` en Niri, `class` en Hyprland).
    pub app_id: Option<String>,
    pub workspace_id: Option<i64>,
    pub focused: bool,
    pub floating: bool,
    /// El proceso dueño de la ventana, si el compositor lo dice (niri e Hyprland sí). Sirve para
    /// encontrar la terminal de un agente (`foo agent focus`).
    #[serde(default)]
    pub pid: Option<u32>,
}

/// Estado completo del compositor en un momento dado.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Snapshot {
    pub compositor: String,
    pub outputs: Vec<Output>,
    pub workspaces: Vec<Workspace>,
    pub windows: Vec<Window>,
    /// La distribución del teclado. Un `food` viejo no la manda: por eso tiene valor por defecto.
    #[serde(default)]
    pub keyboard: Keyboard,
}

impl Snapshot {
    pub fn focused_output(&self) -> Option<&Output> {
        self.outputs.iter().find(|o| o.focused)
    }

    pub fn focused_workspace(&self) -> Option<&Workspace> {
        self.workspaces.iter().find(|w| w.focused)
    }

    pub fn focused_window(&self) -> Option<&Window> {
        self.windows.iter().find(|w| w.focused)
    }

    /// Aplica un evento al estado. Es la única forma en que la UI y `food`
    /// deberían actualizar su estado.
    pub fn apply(&mut self, event: &Event) {
        match event {
            Event::WorkspacesChanged { workspaces } => {
                self.workspaces = workspaces.clone();
                self.recount();
            }
            Event::WorkspaceActivated { id, focused } => {
                let output = self.workspaces.iter().find(|w| w.id == *id).and_then(|w| w.output.clone());
                for ws in &mut self.workspaces {
                    if ws.output == output {
                        ws.active = ws.id == *id;
                    }
                    if *focused {
                        ws.focused = ws.id == *id;
                    }
                }
                if *focused {
                    if let Some(output) = &output {
                        for out in &mut self.outputs {
                            out.focused = &out.name == output;
                        }
                    }
                }
            }
            Event::WindowsChanged { windows } => {
                self.windows = windows.clone();
                self.recount();
            }
            Event::WindowChanged { window } => {
                if window.focused {
                    for w in &mut self.windows {
                        w.focused = false;
                    }
                }
                match self.windows.iter_mut().find(|w| w.id == window.id) {
                    Some(slot) => *slot = window.clone(),
                    None => self.windows.push(window.clone()),
                }
                self.recount();
            }
            Event::WindowClosed { id } => {
                self.windows.retain(|w| w.id != *id);
                self.recount();
            }
            Event::WindowFocused { id } => {
                for w in &mut self.windows {
                    w.focused = Some(w.id) == *id;
                }
            }
            Event::OutputsChanged { outputs } => {
                self.outputs = outputs.clone();
            }
            Event::KeyboardLayoutsChanged { keyboard } => {
                self.keyboard = keyboard.clone();
            }
            Event::KeyboardLayoutSwitched { current } => {
                self.keyboard.switch_to(*current);
            }
        }
    }

    /// Recalcula `Workspace::windows` a partir de la lista de ventanas.
    pub fn recount(&mut self) {
        for ws in &mut self.workspaces {
            ws.windows = self.windows.iter().filter(|w| w.workspace_id == Some(ws.id)).count() as u32;
        }
    }
}

/// Cómo se nombra un workspace desde el CLI o desde un agente.
///
/// - `3` → por número visible (`idx`), en el monitor enfocado si aplica.
/// - `id:17` → por id estable.
/// - `name:web` o `web` → por nombre.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WorkspaceRef {
    Index(u32),
    Id(i64),
    Name(String),
}

impl FromStr for WorkspaceRef {
    type Err = Error;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let s = s.trim();
        if s.is_empty() {
            return Err(Error::InvalidArgument(t!("compositor-workspace-empty")));
        }
        if let Some(rest) = s.strip_prefix("id:") {
            return rest
                .parse()
                .map(WorkspaceRef::Id)
                .map_err(|_| Error::InvalidArgument(t!("compositor-workspace-id-invalid", id = rest)));
        }
        if let Some(rest) = s.strip_prefix("name:") {
            return Ok(WorkspaceRef::Name(rest.to_string()));
        }
        if let Ok(n) = s.parse::<u32>() {
            return Ok(WorkspaceRef::Index(n));
        }
        Ok(WorkspaceRef::Name(s.to_string()))
    }
}

/// `None` para cadenas vacías: los compositores a veces mandan `""` en vez de nada.
pub(crate) fn non_empty(s: String) -> Option<String> {
    if s.trim().is_empty() {
        None
    } else {
        Some(s)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ws(id: i64, output: &str, active: bool, focused: bool) -> Workspace {
        Workspace {
            id,
            idx: id as u32,
            name: None,
            output: Some(output.into()),
            active,
            focused,
            windows: 0,
            urgent: false,
        }
    }

    fn win(id: u64, workspace_id: i64, focused: bool) -> Window {
        Window {
            id,
            title: None,
            app_id: None,
            workspace_id: Some(workspace_id),
            focused,
            floating: false,
            pid: None,
        }
    }

    fn sample() -> Snapshot {
        Snapshot {
            compositor: "test".into(),
            outputs: vec![
                Output { name: "DP-1".into(), focused: true, description: None },
                Output { name: "HDMI-A-1".into(), focused: false, description: None },
            ],
            workspaces: vec![
                ws(1, "DP-1", true, true),
                ws(2, "DP-1", false, false),
                ws(3, "HDMI-A-1", true, false),
            ],
            windows: vec![win(10, 1, true), win(11, 1, false), win(12, 3, false)],
            keyboard: Keyboard::default(),
        }
    }

    #[test]
    fn workspace_ref_parsing() {
        assert_eq!("3".parse::<WorkspaceRef>().unwrap(), WorkspaceRef::Index(3));
        assert_eq!("id:-5".parse::<WorkspaceRef>().unwrap(), WorkspaceRef::Id(-5));
        assert_eq!("name:web".parse::<WorkspaceRef>().unwrap(), WorkspaceRef::Name("web".into()));
        assert_eq!("web".parse::<WorkspaceRef>().unwrap(), WorkspaceRef::Name("web".into()));
        assert!("id:x".parse::<WorkspaceRef>().is_err());
        assert!("".parse::<WorkspaceRef>().is_err());
    }

    #[test]
    fn recount_from_windows() {
        let mut s = sample();
        s.recount();
        let counts: Vec<u32> = s.workspaces.iter().map(|w| w.windows).collect();
        assert_eq!(counts, vec![2, 0, 1]);
    }

    #[test]
    fn activate_on_same_output() {
        let mut s = sample();
        s.apply(&Event::WorkspaceActivated { id: 2, focused: true });
        let state: Vec<(bool, bool)> = s.workspaces.iter().map(|w| (w.active, w.focused)).collect();
        assert_eq!(state, vec![(false, false), (true, true), (true, false)]);
        assert_eq!(s.focused_output().unwrap().name, "DP-1");
    }

    #[test]
    fn activate_on_other_output_moves_focus() {
        let mut s = sample();
        s.apply(&Event::WorkspaceActivated { id: 3, focused: true });
        let state: Vec<(bool, bool)> = s.workspaces.iter().map(|w| (w.active, w.focused)).collect();
        assert_eq!(state, vec![(true, false), (false, false), (true, true)]);
        assert_eq!(s.focused_output().unwrap().name, "HDMI-A-1");
    }

    #[test]
    fn window_lifecycle() {
        let mut s = sample();
        s.apply(&Event::WindowChanged { window: win(13, 2, true) });
        assert_eq!(s.focused_window().unwrap().id, 13);
        assert_eq!(s.windows.iter().filter(|w| w.focused).count(), 1);
        assert_eq!(s.workspaces[1].windows, 1);

        s.apply(&Event::WindowClosed { id: 13 });
        assert!(s.focused_window().is_none());
        assert_eq!(s.workspaces[1].windows, 0);

        s.apply(&Event::WindowFocused { id: Some(12) });
        assert_eq!(s.focused_window().unwrap().id, 12);
    }

    #[test]
    fn keyboard_events() {
        let mut s = sample();
        let keyboard = Keyboard::new(vec!["English (US)".into(), "Spanish".into()], 0);
        s.apply(&Event::KeyboardLayoutsChanged { keyboard });
        assert_eq!(s.keyboard.short, "US");
        s.apply(&Event::KeyboardLayoutSwitched { current: 1 });
        assert_eq!((s.keyboard.current, s.keyboard.short.as_str()), (1, "ES"));
    }

    #[test]
    fn an_old_snapshot_without_keyboard_still_reads() {
        let old = r#"{"compositor":"niri","outputs":[],"workspaces":[],"windows":[]}"#;
        let s: Snapshot = serde_json::from_str(old).unwrap();
        assert_eq!(s.keyboard, Keyboard::default());
    }
}
