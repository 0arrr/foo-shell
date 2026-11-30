//! Eventos normalizados. Se serializan como `{"event": "<nombre>", ...campos}`.

use serde::{Deserialize, Serialize};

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
    fn roundtrip() {
        let ev = Event::WindowClosed { id: 42 };
        let back: Event = serde_json::from_str(&serde_json::to_string(&ev).unwrap()).unwrap();
        assert_eq!(back, ev);
    }
}
