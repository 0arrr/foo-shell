//! Adaptador de Umbriel (<https://github.com/noctalia-dev/umbriel>).
//!
//! Umbriel se maneja con su propio comando: `umbriel workspaces|windows|outputs --json` lista el
//! estado, `umbriel subscribe workspaces,windows,outputs` manda un `{"event": ..., "data": [...]}`
//! por línea con la lista completa cada vez que algo cambia, y `umbriel msg <acción>` ejecuta una
//! acción (`workspace-switch <nombre|número> [--output <monitor>]`, `window-focus <id>`).
//!
//! Los identificadores de Umbriel son textos (`DP-4:1` para un workspace; 32 dígitos hexadecimales
//! para una ventana) y el modelo común usa números: el workspace usa un hash estable de su texto y
//! la ventana, sus primeros 16 dígitos. Para actuar sobre uno se vuelve a consultar y se busca el
//! que da ese número.

use std::io::{BufRead, BufReader};
use std::process::{Command, Stdio};

use foo_i18n::t;
use serde::Deserialize;
use serde_json::Value;

use crate::model::non_empty;
use crate::{Compositor, Error, Event, Output, Result, Window, Workspace, WorkspaceRef};

/// El comando de Umbriel (se puede cambiar con `FOO_UMBRIEL_BIN`, para probar).
fn binary() -> String {
    std::env::var("FOO_UMBRIEL_BIN").unwrap_or_else(|_| "umbriel".to_string())
}

pub struct Umbriel {
    bin: String,
}

impl Umbriel {
    /// Se conecta si la sesión es de Umbriel (`UMBRIEL_SOCKET`) y el comando existe.
    pub fn from_env() -> Result<Self> {
        if std::env::var_os("UMBRIEL_SOCKET").is_none() && std::env::var_os("FOO_UMBRIEL_BIN").is_none() {
            return Err(Error::NoCompositor);
        }
        let this = Self { bin: binary() };
        // Que el comando exista y conteste, así un error de instalación se ve de entrada.
        this.run(&["outputs", "--json"])?;
        Ok(this)
    }

    fn run(&self, args: &[&str]) -> Result<String> {
        let out = Command::new(&self.bin).args(args).output()?;
        if !out.status.success() {
            let why = String::from_utf8_lossy(&out.stderr);
            return Err(Error::Protocol(format!("umbriel {}: {}", args.join(" "), why.trim())));
        }
        Ok(String::from_utf8_lossy(&out.stdout).into_owned())
    }

    fn raw_workspaces(&self) -> Result<Vec<UWorkspace>> {
        Ok(serde_json::from_str(&self.run(&["workspaces", "--json"])?)?)
    }

    fn raw_windows(&self) -> Result<Vec<UWindow>> {
        Ok(serde_json::from_str(&self.run(&["windows", "--json"])?)?)
    }

    fn msg(&self, args: &[&str]) -> Result<()> {
        let mut full = vec!["msg"];
        full.extend_from_slice(args);
        self.run(&full).map(|_| ())
    }
}

impl Compositor for Umbriel {
    fn name(&self) -> &'static str {
        "umbriel"
    }

    fn outputs(&self) -> Result<Vec<Output>> {
        Ok(convert_outputs(serde_json::from_str(&self.run(&["outputs", "--json"])?)?))
    }

    fn workspaces(&self) -> Result<Vec<Workspace>> {
        Ok(convert_workspaces(self.raw_workspaces()?))
    }

    fn windows(&self) -> Result<Vec<Window>> {
        Ok(self.raw_windows()?.into_iter().map(convert_window).collect())
    }

    fn focus_workspace(&self, target: &WorkspaceRef) -> Result<()> {
        match target {
            WorkspaceRef::Index(n) => self.msg(&["workspace-switch", &n.to_string()]),
            WorkspaceRef::Name(name) => self.msg(&["workspace-switch", name]),
            WorkspaceRef::Id(id) => {
                let ws = self.raw_workspaces()?.into_iter().find(|w| workspace_id(&w.id) == *id).ok_or_else(
                    || Error::InvalidArgument(t!("compositor-workspace-not-found", id = id.to_string())),
                )?;
                self.msg(&["workspace-switch", &ws.name, "--output", &ws.output])
            }
        }
    }

    fn focus_window(&self, id: u64) -> Result<()> {
        let window =
            self.raw_windows()?.into_iter().find(|w| window_id(&w.id) == id).ok_or_else(|| {
                Error::InvalidArgument(t!("compositor-window-not-found", id = id.to_string()))
            })?;
        self.msg(&["window-focus", &window.id])
    }

    fn subscribe(&self, on_event: &mut dyn FnMut(Event) -> bool) -> Result<()> {
        let mut child = Command::new(&self.bin)
            .args(["subscribe", "workspaces,windows,outputs"])
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()?;
        let stdout =
            child.stdout.take().ok_or_else(|| Error::Protocol(t!("compositor-umbriel-no-output")))?;
        let mut result = Ok(());
        for line in BufReader::new(stdout).lines() {
            let line = match line {
                Ok(line) => line,
                Err(e) => {
                    result = Err(Error::Io(e));
                    break;
                }
            };
            if line.trim().is_empty() {
                continue;
            }
            // Una línea que no se entiende no corta la escucha: el estado se corrige con la próxima.
            let Ok(Some(event)) = parse_event(&line) else { continue };
            if !on_event(event) {
                let _ = child.kill();
                let _ = child.wait();
                return Ok(());
            }
        }
        let _ = child.kill();
        let _ = child.wait();
        result?;
        Err(Error::Protocol(t!("compositor-events-closed", name = "umbriel")))
    }
}

// ---- Tipos de la respuesta JSON de Umbriel (solo los campos que usamos) ----

#[derive(Debug, Deserialize)]
struct UOutput {
    name: String,
    #[serde(default)]
    focused: bool,
    description: Option<String>,
}

#[derive(Debug, Deserialize)]
struct UWorkspace {
    id: String,
    index: u32,
    #[serde(default)]
    name: String,
    #[serde(default)]
    named: bool,
    #[serde(default)]
    output: String,
    #[serde(default)]
    active: bool,
    #[serde(default)]
    focused: bool,
    #[serde(default)]
    urgent: bool,
    #[serde(default)]
    window_count: u32,
}

#[derive(Debug, Deserialize)]
struct UWindow {
    id: String,
    title: Option<String>,
    app_id: Option<String>,
    #[serde(default)]
    workspace: String,
    #[serde(default)]
    focused: bool,
    #[serde(default)]
    floating: bool,
}

/// FNV-1a de 64 bits: estable entre ejecuciones (a diferencia del hash de la biblioteca estándar).
fn fnv(text: &str) -> u64 {
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    for byte in text.bytes() {
        hash ^= u64::from(byte);
        hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
    }
    hash
}

/// El número de un workspace (positivo, para que `id:N` se escriba sin signo).
fn workspace_id(id: &str) -> i64 {
    (fnv(id) & 0x7fff_ffff_ffff_ffff) as i64
}

/// El número de una ventana: sus primeros 16 dígitos hexadecimales (o un hash si no lo son).
fn window_id(id: &str) -> u64 {
    id.get(..16).and_then(|head| u64::from_str_radix(head, 16).ok()).unwrap_or_else(|| fnv(id))
}

fn convert_outputs(raw: Vec<UOutput>) -> Vec<Output> {
    let mut out: Vec<Output> = raw
        .into_iter()
        .map(|o| Output { name: o.name, focused: o.focused, description: o.description.and_then(non_empty) })
        .collect();
    out.sort_by(|a, b| a.name.cmp(&b.name));
    out
}

fn convert_workspaces(raw: Vec<UWorkspace>) -> Vec<Workspace> {
    raw.into_iter()
        .map(|w| Workspace {
            id: workspace_id(&w.id),
            idx: w.index,
            name: if w.named { non_empty(w.name) } else { None },
            output: non_empty(w.output),
            active: w.active,
            focused: w.focused,
            windows: w.window_count,
            urgent: w.urgent,
        })
        .collect()
}

fn convert_window(w: UWindow) -> Window {
    Window {
        id: window_id(&w.id),
        title: w.title.and_then(non_empty),
        app_id: w.app_id.and_then(non_empty),
        workspace_id: non_empty(w.workspace).map(|ws| workspace_id(&ws)),
        focused: w.focused,
        floating: w.floating,
        // Umbriel no informa el proceso de cada ventana.
        pid: None,
    }
}

/// Una línea de `umbriel subscribe` → un evento común (`None` si no es de los que usamos).
fn parse_event(line: &str) -> Result<Option<Event>> {
    let value: Value = serde_json::from_str(line)?;
    let data = value.get("data").cloned().unwrap_or(Value::Null);
    Ok(match value.get("event").and_then(Value::as_str) {
        Some("workspaces") => {
            Some(Event::WorkspacesChanged { workspaces: convert_workspaces(serde_json::from_value(data)?) })
        }
        Some("windows") => Some(Event::WindowsChanged {
            windows: serde_json::from_value::<Vec<UWindow>>(data)?.into_iter().map(convert_window).collect(),
        }),
        Some("outputs") => {
            Some(Event::OutputsChanged { outputs: convert_outputs(serde_json::from_value(data)?) })
        }
        _ => None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    // Respuestas reales de `umbriel workspaces --json`, `windows --json` y `outputs --json` (recortadas).
    const WORKSPACES: &str = r#"[{"active":true,"focused":true,"focused_window":"32461713935a0fd4fb4124c522d6ada9","id":"DP-4:1","index":1,"layout":"scrolling","layout_override":false,"name":"1","named":false,"occupied":true,"output":"DP-4","previous":false,"urgent":false,"window_count":2},{"active":false,"focused":false,"focused_window":"","id":"DP-4:2","index":2,"layout":"scrolling","layout_override":false,"name":"WEB","named":true,"occupied":false,"output":"DP-4","previous":true,"urgent":false,"window_count":0}]"#;
    const WINDOWS: &str = r#"[{"active":true,"app_id":"kitty","column":1,"floating":false,"focused":true,"fullscreen":false,"h":2066,"id":"32461713935a0fd4fb4124c522d6ada9","output":"DP-4","title":"archlinux:foo","workspace":"DP-4:1","x":1819,"y":40},{"active":false,"app_id":"","floating":true,"focused":false,"id":"00000000000000010000000000000002","output":"DP-4","title":"","workspace":"","x":0,"y":0}]"#;
    const OUTPUTS: &str = r#"[{"name":"DP-4","focused":true,"description":"Samsung Electric Company Odyssey G70NC H1AK500000 (DP-4)","enabled":true}]"#;

    #[test]
    fn workspaces_keep_their_state_and_only_named_ones_have_a_name() {
        let ws = convert_workspaces(serde_json::from_str(WORKSPACES).unwrap());
        assert_eq!(ws.len(), 2);
        assert_eq!(
            (ws[0].idx, ws[0].name.as_deref(), ws[0].active, ws[0].focused, ws[0].windows),
            (1, None, true, true, 2)
        );
        assert_eq!(
            (ws[1].idx, ws[1].name.as_deref(), ws[1].active, ws[1].windows),
            (2, Some("WEB"), false, 0)
        );
        assert_eq!(ws[0].output.as_deref(), Some("DP-4"));
        assert_eq!(ws[0].id, workspace_id("DP-4:1"));
        assert_ne!(ws[0].id, ws[1].id);
        assert!(ws.iter().all(|w| w.id > 0));
    }

    #[test]
    fn ids_are_stable() {
        // Si cambiara el hash, `id:N` dejaría de apuntar al mismo workspace entre versiones.
        assert_eq!(fnv(""), 0xcbf2_9ce4_8422_2325);
        assert_eq!(workspace_id("DP-4:1"), workspace_id("DP-4:1"));
        assert_eq!(window_id("32461713935a0fd4fb4124c522d6ada9"), 0x3246_1713_935a_0fd4);
        assert_eq!(window_id("zz"), fnv("zz"));
    }

    #[test]
    fn windows_point_to_their_workspace() {
        let windows: Vec<Window> =
            serde_json::from_str::<Vec<UWindow>>(WINDOWS).unwrap().into_iter().map(convert_window).collect();
        assert_eq!(windows[0].title.as_deref(), Some("archlinux:foo"));
        assert_eq!(windows[0].app_id.as_deref(), Some("kitty"));
        assert_eq!(windows[0].workspace_id, Some(workspace_id("DP-4:1")));
        assert!(windows[0].focused && !windows[0].floating);
        assert_eq!(
            (windows[1].title.clone(), windows[1].app_id.clone(), windows[1].workspace_id),
            (None, None, None)
        );
        assert!(windows[1].floating);
    }

    #[test]
    fn outputs_are_sorted() {
        let out = convert_outputs(serde_json::from_str(OUTPUTS).unwrap());
        assert_eq!(out[0].name, "DP-4");
        assert!(out[0].focused);
        assert!(out[0].description.as_deref().unwrap().contains("Odyssey"));
    }

    #[test]
    fn subscribe_lines_become_events() {
        let line = format!(r#"{{"data":{WORKSPACES},"event":"workspaces"}}"#);
        match parse_event(&line).unwrap() {
            Some(Event::WorkspacesChanged { workspaces }) => assert_eq!(workspaces.len(), 2),
            other => panic!("{other:?}"),
        }
        let line = format!(r#"{{"data":{WINDOWS},"event":"windows"}}"#);
        assert!(
            matches!(parse_event(&line).unwrap(), Some(Event::WindowsChanged { windows }) if windows.len() == 2)
        );
        let line = format!(r#"{{"data":{OUTPUTS},"event":"outputs"}}"#);
        assert!(matches!(parse_event(&line).unwrap(), Some(Event::OutputsChanged { .. })));
        // Los eventos que foo no usa se ignoran; lo que no es JSON es un error (que quien escucha salta).
        assert!(parse_event(r#"{"event":"theme","data":{}}"#).unwrap().is_none());
        assert!(parse_event("no es json").is_err());
    }

    #[test]
    fn applying_the_events_updates_a_snapshot() {
        use crate::Snapshot;
        let mut snapshot = Snapshot::default();
        for kind in ["outputs", "workspaces", "windows"] {
            let data = match kind {
                "outputs" => OUTPUTS,
                "workspaces" => WORKSPACES,
                _ => WINDOWS,
            };
            snapshot.apply(&parse_event(&format!(r#"{{"data":{data},"event":"{kind}"}}"#)).unwrap().unwrap());
        }
        assert_eq!(snapshot.focused_workspace().unwrap().idx, 1);
        assert_eq!(snapshot.focused_window().unwrap().title.as_deref(), Some("archlinux:foo"));
        assert_eq!(snapshot.focused_output().unwrap().name, "DP-4");
    }
}
