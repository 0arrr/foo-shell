//! Eventos normalizados. Se serializan como `{"event": "<nombre>", ...campos}`.

use serde::{Deserialize, Serialize};

use crate::keyboard::Keyboard;
use crate::model::{Output, Window, Workspace};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "event", rename_all = "snake_case")]
pub enum Event {
    /// Lista completa de workspaces (se crearon, borraron, movieron o renombraron).
    WorkspacesChanged {
        workspaces: Vec<Workspace>,
    },
    /// Un workspace pasó a ser el visible en su monitor; si `focused`, también el enfocado.
    WorkspaceActivated {
        id: i64,
        focused: bool,
    },
    /// Lista completa de ventanas.
    WindowsChanged {
        windows: Vec<Window>,
    },
    /// Se abrió una ventana o cambió alguno de sus datos.
    WindowChanged {
        window: Window,
    },
    WindowClosed {
        id: u64,
    },
    /// Cambió la ventana enfocada; `None` si no hay ninguna.
    WindowFocused {
        id: Option<u64>,
    },
    /// Lista completa de monitores.
    OutputsChanged {
        outputs: Vec<Output>,
    },
    /// Cambiaron las distribuciones del teclado (se recargó la configuración); trae todo.
    KeyboardLayoutsChanged {
        keyboard: Keyboard,
    },
    /// Se cambió de distribución: `current` es el índice de la nueva en `keyboard.layouts`.
    KeyboardLayoutSwitched {
        current: u32,
    },
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn json_shape_is_stable() {
        let ev = Event::WindowFocused { id: None };
        assert_eq!(serde_json::to_string(&ev).unwrap(), r#"{"event":"window_focused","id":null}"#);

        let ev = Event::WorkspaceActivated { id: 3, focused: true };
        assert_eq!(
            serde_json::to_string(&ev).unwrap(),
            r#"{"event":"workspace_activated","id":3,"focused":true}"#
        );
    }

    #[test]
    fn keyboard_events_json_shape() {
        let ev = Event::KeyboardLayoutSwitched { current: 1 };
        assert_eq!(
            serde_json::to_string(&ev).unwrap(),
            r#"{"event":"keyboard_layout_switched","current":1}"#
        );
    }

    #[test]
    fn roundtrip() {
        let ev = Event::WindowClosed { id: 42 };
        let back: Event = serde_json::from_str(&serde_json::to_string(&ev).unwrap()).unwrap();
        assert_eq!(back, ev);
    }
}
