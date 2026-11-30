//! Adaptador de Niri.
//!
//! Socket en `$NIRI_SOCKET`. Cada pedido es una línea JSON (por ejemplo
//! `"Workspaces"`) y la respuesta es `{"Ok": ...}` o `{"Err": ...}`.
//! El pedido `"EventStream"` deja la conexión abierta y manda un evento por línea;
//! al principio manda el estado completo.

use std::collections::HashMap;
use std::env;
use std::io::{BufRead, BufReader, Write};
use std::os::unix::net::UnixStream;
use std::path::PathBuf;

use foo_i18n::t;
use serde::de::DeserializeOwned;
use serde::Deserialize;
use serde_json::{json, Value};

use crate::model::non_empty;
use crate::{Compositor, Error, Event, Output, Result, Window, Workspace, WorkspaceRef};

pub struct Niri {
    socket: PathBuf,
}

impl Niri {
    pub fn from_env() -> Result<Self> {
        let socket = env::var_os("NIRI_SOCKET").ok_or(Error::NoCompositor)?;
        Ok(Self { socket: PathBuf::from(socket) })
    }

    fn send(&self, request: &Value) -> Result<BufReader<UnixStream>> {
        let mut stream = UnixStream::connect(&self.socket)?;
        let mut line = serde_json::to_string(request)?;
        line.push('\n');
        stream.write_all(line.as_bytes())?;
        stream.flush()?;
        Ok(BufReader::new(stream))
    }

    fn request(&self, request: Value) -> Result<Value> {
        let mut reader = self.send(&request)?;
        let mut line = String::new();
        reader.read_line(&mut line)?;
        unwrap_reply(serde_json::from_str(&line)?)
    }

    /// Pedidos sin argumentos: `"Workspaces"` → `{"Ok":{"Workspaces":[...]}}`.
    fn query<T: DeserializeOwned>(&self, name: &str) -> Result<T> {
        let mut reply = self.request(Value::String(name.to_string()))?;
        let inner = reply
            .get_mut(name)
            .map(Value::take)
            .ok_or_else(|| Error::Protocol(t!("compositor-niri-missing-reply", name = name)))?;
        Ok(serde_json::from_value(inner)?)
    }

    fn raw_windows(&self) -> Result<Vec<NWindow>> {
        self.query("Windows")
    }
}

impl Compositor for Niri {
    fn name(&self) -> &'static str {
        "niri"
    }

    fn outputs(&self) -> Result<Vec<Output>> {
        let outputs: HashMap<String, NOutput> = self.query("Outputs")?;
        let focused: Option<NOutput> = self.query("FocusedOutput")?;
        let focused = focused.map(|o| o.name);
        let mut out: Vec<Output> = outputs
            .into_values()
            .map(|o| Output {
                focused: focused.as_deref() == Some(o.name.as_str()),
                description: non_empty(format!("{} {}", o.make, o.model).trim().to_string()),
                name: o.name,
            })
            .collect();
        out.sort_by(|a, b| a.name.cmp(&b.name));
        Ok(out)
    }

    fn workspaces(&self) -> Result<Vec<Workspace>> {
        let mut index = WindowIndex::default();
        index.reset(&self.raw_windows()?);
        Ok(convert_workspaces(self.query("Workspaces")?, &index.counts()))
    }

    fn windows(&self) -> Result<Vec<Window>> {
        Ok(self.raw_windows()?.into_iter().map(convert_window).collect())
    }

    fn focus_workspace(&self, target: &WorkspaceRef) -> Result<()> {
        let reference = match target {
            WorkspaceRef::Index(n) => json!({ "Index": n }),
            WorkspaceRef::Id(id) => json!({ "Id": id }),
            WorkspaceRef::Name(name) => json!({ "Name": name }),
        };
        self.request(json!({ "Action": { "FocusWorkspace": { "reference": reference } } }))?;
        Ok(())
    }

    fn focus_window(&self, id: u64) -> Result<()> {
        // Niri acepta el pedido aunque la ventana no exista y no hace nada; se avisa, como Hyprland.
        if !self.windows()?.iter().any(|w| w.id == id) {
            return Err(Error::InvalidArgument(t!("compositor-window-not-found", id = id.to_string())));
        }
        self.request(json!({ "Action": { "FocusWindow": { "id": id } } }))?;
        Ok(())
    }

    fn subscribe(&self, on_event: &mut dyn FnMut(Event) -> bool) -> Result<()> {
        // El índice ventana → workspace permite mandar la cantidad de ventanas
        // en `workspaces_changed`, igual que Hyprland.
        let mut index = WindowIndex::default();
        index.reset(&self.raw_windows()?);

        let mut reader = self.send(&Value::String("EventStream".into()))?;
        let mut line = String::new();
        reader.read_line(&mut line)?;
        unwrap_reply(serde_json::from_str(&line)?)?;

        loop {
            line.clear();
            if reader.read_line(&mut line)? == 0 {
                return Err(Error::Protocol(t!("compositor-events-closed", name = "niri")));
            }
            if line.trim().is_empty() {
                continue;
            }
            if let Some(event) = map_event(serde_json::from_str(&line)?, &mut index)? {
                if !on_event(event) {
                    return Ok(());
                }
            }
        }
    }
}

fn unwrap_reply(mut reply: Value) -> Result<Value> {
    if let Some(ok) = reply.get_mut("Ok") {
        return Ok(ok.take());
    }
    if let Some(err) = reply.get("Err") {
        return Err(Error::Protocol(format!("niri: {err}")));
    }
    Err(Error::Protocol(t!("compositor-niri-unexpected-reply", reply = reply.to_string())))
}

// ---- Tipos de la respuesta JSON de Niri (solo los campos que usamos) ----

#[derive(Debug, Deserialize)]
struct NOutput {
    name: String,
    #[serde(default)]
    make: String,
    #[serde(default)]
    model: String,
}

#[derive(Debug, Deserialize)]
struct NWorkspace {
    id: u64,
    idx: u8,
    name: Option<String>,
    output: Option<String>,
    #[serde(default)]
    is_urgent: bool,
    is_active: bool,
    is_focused: bool,
}

#[derive(Debug, Deserialize)]
struct NWindow {
    id: u64,
    title: Option<String>,
    app_id: Option<String>,
    workspace_id: Option<u64>,
    is_focused: bool,
    #[serde(default)]
    is_floating: bool,
}

#[derive(Debug, Deserialize)]
struct NWorkspaceActivated {
    id: u64,
    focused: bool,
}

/// En qué workspace está cada ventana, para contar ventanas por workspace.
#[derive(Debug, Default)]
struct WindowIndex {
    by_window: HashMap<u64, Option<u64>>,
}

impl WindowIndex {
    fn reset(&mut self, windows: &[NWindow]) {
        self.by_window = windows.iter().map(|w| (w.id, w.workspace_id)).collect();
    }

    fn upsert(&mut self, window: &NWindow) {
        self.by_window.insert(window.id, window.workspace_id);
    }

    fn remove(&mut self, id: u64) {
        self.by_window.remove(&id);
    }

    fn counts(&self) -> HashMap<u64, u32> {
        let mut counts = HashMap::new();
        for workspace in self.by_window.values().flatten() {
            *counts.entry(*workspace).or_insert(0) += 1;
        }
        counts
    }
}

fn convert_workspaces(workspaces: Vec<NWorkspace>, counts: &HashMap<u64, u32>) -> Vec<Workspace> {
    let mut out: Vec<Workspace> = workspaces
        .into_iter()
        .map(|w| Workspace {
            id: w.id as i64,
            idx: u32::from(w.idx),
            windows: counts.get(&w.id).copied().unwrap_or(0),
            name: w.name,
            output: w.output,
            active: w.is_active,
            focused: w.is_focused,
            urgent: w.is_urgent,
        })
        .collect();
    out.sort_by(|a, b| a.output.cmp(&b.output).then(a.idx.cmp(&b.idx)));
    out
}

fn convert_window(w: NWindow) -> Window {
    Window {
        id: w.id,
        title: w.title.and_then(non_empty),
        app_id: w.app_id.and_then(non_empty),
        workspace_id: w.workspace_id.map(|id| id as i64),
        focused: w.is_focused,
        floating: w.is_floating,
    }
}

fn take_field(body: &mut Value, name: &str) -> Value {
    body.get_mut(name).map(Value::take).unwrap_or(Value::Null)
}

/// Traduce un evento de Niri al modelo común. `None` para eventos que foo todavía no usa.
fn map_event(mut raw: Value, index: &mut WindowIndex) -> Result<Option<Event>> {
    let (name, mut body) = match raw.as_object_mut().and_then(|o| o.iter_mut().next()) {
        Some((name, body)) => (name.clone(), body.take()),
        None => return Ok(None),
    };

    let event = match name.as_str() {
        "WorkspacesChanged" => {
            let workspaces: Vec<NWorkspace> = serde_json::from_value(take_field(&mut body, "workspaces"))?;
            Event::WorkspacesChanged { workspaces: convert_workspaces(workspaces, &index.counts()) }
        }
        "WorkspaceActivated" => {
            let ev: NWorkspaceActivated = serde_json::from_value(body)?;
            Event::WorkspaceActivated { id: ev.id as i64, focused: ev.focused }
        }
        "WindowsChanged" => {
            let windows: Vec<NWindow> = serde_json::from_value(take_field(&mut body, "windows"))?;
            index.reset(&windows);
            Event::WindowsChanged { windows: windows.into_iter().map(convert_window).collect() }
        }
        "WindowOpenedOrChanged" => {
            let window: NWindow = serde_json::from_value(take_field(&mut body, "window"))?;
            index.upsert(&window);
            Event::WindowChanged { window: convert_window(window) }
        }
        "WindowClosed" => {
            let id = body.get("id").and_then(Value::as_u64).ok_or_else(|| {
                Error::Protocol(t!("compositor-niri-event-without-id", event = "WindowClosed"))
            })?;
            index.remove(id);
            Event::WindowClosed { id }
        }
        "WindowFocusChanged" => Event::WindowFocused { id: body.get("id").and_then(Value::as_u64) },
        _ => return Ok(None),
    };
    Ok(Some(event))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ev(index: &mut WindowIndex, line: &str) -> Option<Event> {
        map_event(serde_json::from_str(line).unwrap(), index).unwrap()
    }

    #[test]
    fn unwraps_replies() {
        assert_eq!(unwrap_reply(json!({"Ok": "Handled"})).unwrap(), json!("Handled"));
        assert!(unwrap_reply(json!({"Err": "no such workspace"})).is_err());
        assert!(unwrap_reply(json!(42)).is_err());
    }

    #[test]
    fn maps_window_and_workspace_events() {
        let mut index = WindowIndex::default();

        let windows = ev(
            &mut index,
            r#"{"WindowsChanged":{"windows":[
                {"id":1,"title":"~","app_id":"foot","pid":10,"workspace_id":7,"is_focused":true,"is_floating":false,"is_urgent":false},
                {"id":2,"title":"","app_id":"firefox","pid":11,"workspace_id":7,"is_focused":false,"is_floating":false,"is_urgent":false}
            ]}}"#,
        );
        match windows {
            Some(Event::WindowsChanged { windows }) => {
                assert_eq!(windows.len(), 2);
                assert_eq!(windows[1].title, None);
                assert_eq!(windows[0].workspace_id, Some(7));
            }
            other => panic!("evento inesperado: {other:?}"),
        }

        let workspaces = ev(
            &mut index,
            r#"{"WorkspacesChanged":{"workspaces":[
                {"id":8,"idx":2,"name":null,"output":"DP-1","is_urgent":false,"is_active":false,"is_focused":false,"active_window_id":null},
                {"id":7,"idx":1,"name":"dev","output":"DP-1","is_urgent":false,"is_active":true,"is_focused":true,"active_window_id":1}
            ]}}"#,
        );
        match workspaces {
            Some(Event::WorkspacesChanged { workspaces }) => {
                assert_eq!(workspaces[0].id, 7, "ordenado por monitor e idx");
                assert_eq!(workspaces[0].windows, 2);
                assert_eq!(workspaces[1].windows, 0);
                assert_eq!(workspaces[0].name.as_deref(), Some("dev"));
            }
            other => panic!("evento inesperado: {other:?}"),
        }

        assert_eq!(ev(&mut index, r#"{"WindowClosed":{"id":2}}"#), Some(Event::WindowClosed { id: 2 }));
        assert_eq!(index.counts().get(&7), Some(&1));

        assert_eq!(
            ev(&mut index, r#"{"WindowFocusChanged":{"id":null}}"#),
            Some(Event::WindowFocused { id: None })
        );
        assert_eq!(
            ev(&mut index, r#"{"WorkspaceActivated":{"id":8,"focused":true}}"#),
            Some(Event::WorkspaceActivated { id: 8, focused: true })
        );
        assert_eq!(ev(&mut index, r#"{"KeyboardLayoutSwitched":{"idx":1}}"#), None);
    }
}
