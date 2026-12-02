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
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use foo_i18n::t;
use serde::de::DeserializeOwned;
use serde::Deserialize;
use serde_json::{json, Value};

use crate::display::{self, DisplayOutput};
use crate::model::non_empty;
use crate::screenshot;
use crate::{
    Change, Compositor, Error, Event, Keyboard, Output, Result, Window, WindowMode, Workspace, WorkspaceRef,
};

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

    /// Las capturas de niri (`screenshot`, `screenshot-screen`, `screenshot-window`): niri escribe
    /// `file` y copia la imagen al portapapeles por su cuenta, después de contestar.
    fn screenshot(&self, target: screenshot::Target, file: &Path) -> Result<screenshot::Delivery> {
        self.request(screenshot_request(target, file))?;
        Ok(screenshot::Delivery::Pending)
    }

    fn power_outputs(&self, on: bool) -> Result<()> {
        self.request(power_request(on))?;
        Ok(())
    }

    fn cycle_window_mode(&self) -> Result<WindowMode> {
        let window: Option<NWindowState> = self.query("FocusedWindow")?;
        let window = window.ok_or_else(|| Error::InvalidArgument(t!("compositor-no-focused-window")))?;
        let output: Option<NOutputSize> = self.query("FocusedOutput")?;
        let screen = output.and_then(|o| o.logical).map(|l| (l.width, l.height));
        let (requests, next) = cycle_requests(window.id, window_mode(&window, screen));
        for request in requests {
            self.request(request)?;
        }
        Ok(next)
    }

    fn place_beside(&self, beside: u64, new: u64) -> Result<()> {
        for request in beside_requests(beside, new) {
            self.request(request)?;
        }
        Ok(())
    }

    fn keyboard(&self) -> Result<Keyboard> {
        let layouts: NKeyboardLayouts = self.query("KeyboardLayouts")?;
        Ok(layouts.into())
    }

    fn next_keyboard_layout(&self) -> Result<()> {
        self.request(next_layout_request())?;
        Ok(())
    }

    fn displays(&self) -> Result<Vec<DisplayOutput>> {
        let outputs: HashMap<String, display::niri::NOutput> = self.query("Outputs")?;
        let focused: Option<NOutput> = self.query("FocusedOutput")?;
        Ok(display::niri::convert(outputs, focused.as_ref().map(|o| o.name.as_str())))
    }

    /// Con `niri msg output …`, la forma documentada de cambiar un monitor en caliente; le habla al
    /// mismo socket que el resto del adaptador.
    fn configure_output(&self, name: &str, change: &Change) -> Result<()> {
        let args = display::niri::args(name, change);
        let out = Command::new("niri")
            .args(&args)
            .env("NIRI_SOCKET", &self.socket)
            .stdin(Stdio::null())
            .output()
            .map_err(|e| {
                Error::Protocol(t!(
                    "compositor-display-command-failed",
                    command = "niri msg",
                    reason = e.to_string()
                ))
            })?;
        // niri contesta con un aviso (y sale bien) si el monitor no existe: también es un error.
        let stderr = String::from_utf8_lossy(&out.stderr).trim().to_string();
        if out.status.success() && stderr.is_empty() {
            return Ok(());
        }
        let reason = if stderr.is_empty() { out.status.to_string() } else { stderr };
        let command = format!("niri {}", args.join(" "));
        Err(Error::Protocol(t!("compositor-display-command-failed", command = command, reason = reason)))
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
    #[serde(default)]
    pid: Option<i64>,
}

/// La ventana con foco (`"FocusedWindow"`), con lo que hace falta para saber en qué modo está.
#[derive(Debug, Deserialize)]
struct NWindowState {
    id: u64,
    #[serde(default)]
    is_floating: bool,
    #[serde(default)]
    layout: Option<NWindowLayout>,
}

#[derive(Debug, Deserialize)]
struct NWindowLayout {
    /// Ancho y alto lógicos del mosaico de la ventana (con sus bordes).
    #[serde(default)]
    tile_size: Option<(f64, f64)>,
}

/// El monitor con foco (`"FocusedOutput"`): solo su tamaño lógico.
#[derive(Debug, Deserialize)]
struct NOutputSize {
    #[serde(default)]
    logical: Option<NLogical>,
}

#[derive(Debug, Deserialize)]
struct NLogical {
    width: u32,
    height: u32,
}

/// En qué modo está una ventana. niri no dice si está en pantalla completa: se deduce de que su
/// mosaico ocupa el monitor entero (`screen`, el tamaño lógico). Una ventana maximizada hasta los
/// bordes en un monitor sin barra también lo ocupa y cuenta como pantalla completa.
fn window_mode(window: &NWindowState, screen: Option<(u32, u32)>) -> WindowMode {
    if window.is_floating {
        return WindowMode::Floating;
    }
    let tile = window.layout.as_ref().and_then(|l| l.tile_size);
    match (tile, screen) {
        (Some((w, h)), Some((sw, sh)))
            if (w - f64::from(sw)).abs() < 1.0 && (h - f64::from(sh)).abs() < 1.0 =>
        {
            WindowMode::Fullscreen
        }
        _ => WindowMode::Tiled,
    }
}

/// Los pedidos para pasar la ventana `id` del modo `current` al siguiente, y el modo en que queda.
/// De flotante a pantalla completa vuelve primero al mosaico: niri pone en pantalla completa las
/// ventanas del mosaico.
fn cycle_requests(id: u64, current: WindowMode) -> (Vec<Value>, WindowMode) {
    let action = |name: &str| json!({ "Action": { name: { "id": id } } });
    match current {
        WindowMode::Tiled => (vec![action("MoveWindowToFloating")], WindowMode::Floating),
        WindowMode::Floating => {
            (vec![action("MoveWindowToTiling"), action("FullscreenWindow")], WindowMode::Fullscreen)
        }
        WindowMode::Fullscreen => (vec![action("FullscreenWindow")], WindowMode::Tiled),
    }
}

/// Los pedidos para dejar a `beside` y a `new` con la mitad del ancho cada una. niri abre las
/// ventanas nuevas en una columna a la derecha de la que tiene foco, así que ya quedan al lado.
fn beside_requests(beside: u64, new: u64) -> Vec<Value> {
    [new, beside]
        .iter()
        .map(
            |id| json!({ "Action": { "SetWindowWidth": { "id": id, "change": { "SetProportion": 50.0 } } } }),
        )
        .collect()
}

/// `{"names":["English (US)","Spanish"],"current_idx":0}`.
#[derive(Debug, Deserialize)]
struct NKeyboardLayouts {
    #[serde(default)]
    names: Vec<String>,
    #[serde(default)]
    current_idx: u32,
}

impl From<NKeyboardLayouts> for Keyboard {
    fn from(k: NKeyboardLayouts) -> Keyboard {
        Keyboard::new(k.names, k.current_idx)
    }
}

/// El pedido de `niri msg action switch-layout next`.
/// El pedido de una captura: la región con la interfaz de niri, el monitor o la ventana enfocados.
/// Sin el puntero del mouse.
fn screenshot_request(target: screenshot::Target, file: &Path) -> Value {
    let path = file.display().to_string();
    let action = match target {
        screenshot::Target::Region => json!({ "Screenshot": { "show_pointer": false, "path": path } }),
        screenshot::Target::Screen => {
            json!({ "ScreenshotScreen": { "write_to_disk": true, "show_pointer": false, "path": path } })
        }
        screenshot::Target::Window => json!({
            "ScreenshotWindow": { "id": null, "write_to_disk": true, "show_pointer": false, "path": path }
        }),
    };
    json!({ "Action": action })
}

/// Apagar o prender los monitores (al mover el mouse niri los prende solo).
fn power_request(on: bool) -> Value {
    if on {
        json!({ "Action": { "PowerOnMonitors": {} } })
    } else {
        json!({ "Action": { "PowerOffMonitors": {} } })
    }
}

fn next_layout_request() -> Value {
    json!({ "Action": { "SwitchLayout": { "layout": "Next" } } })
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
        pid: w.pid.and_then(|p| u32::try_from(p).ok()).filter(|p| *p > 0),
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
        // Llega al conectarse (con el estado completo) y cuando se recarga la configuración.
        "KeyboardLayoutsChanged" => {
            let layouts: NKeyboardLayouts =
                serde_json::from_value(take_field(&mut body, "keyboard_layouts"))?;
            Event::KeyboardLayoutsChanged { keyboard: layouts.into() }
        }
        "KeyboardLayoutSwitched" => {
            let idx = body.get("idx").and_then(Value::as_u64).ok_or_else(|| {
                Error::Protocol(t!("compositor-niri-event-without-id", event = "KeyboardLayoutSwitched"))
            })?;
            Event::KeyboardLayoutSwitched { current: u32::try_from(idx).unwrap_or(u32::MAX) }
        }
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

    fn state(line: &str) -> NWindowState {
        serde_json::from_str(line).unwrap()
    }

    #[test]
    fn knows_the_window_mode() {
        // Como contesta niri 26.04 a "FocusedWindow" (recortado).
        let tiled = state(r#"{"id":2,"is_floating":false,"layout":{"tile_size":[1896.0,2084.0]}}"#);
        let full = state(r#"{"id":2,"is_floating":false,"layout":{"tile_size":[3840.0,2160.0]}}"#);
        let floating = state(r#"{"id":2,"is_floating":true,"layout":{"tile_size":[3840.0,2160.0]}}"#);
        let screen = Some((3840, 2160));
        assert_eq!(window_mode(&tiled, screen), WindowMode::Tiled);
        assert_eq!(window_mode(&full, screen), WindowMode::Fullscreen);
        assert_eq!(window_mode(&floating, screen), WindowMode::Floating);
        // Sin el tamaño del monitor no se puede saber: cuenta como en mosaico.
        assert_eq!(window_mode(&full, None), WindowMode::Tiled);
        assert_eq!(window_mode(&state(r#"{"id":2}"#), screen), WindowMode::Tiled);
    }

    #[test]
    fn the_cycle_goes_tiled_floating_fullscreen() {
        let (requests, next) = cycle_requests(7, WindowMode::Tiled);
        assert_eq!(next, WindowMode::Floating);
        assert_eq!(requests, [json!({"Action": {"MoveWindowToFloating": {"id": 7}}})]);
        let (requests, next) = cycle_requests(7, WindowMode::Floating);
        assert_eq!(next, WindowMode::Fullscreen);
        assert_eq!(
            requests,
            [
                json!({"Action": {"MoveWindowToTiling": {"id": 7}}}),
                json!({"Action": {"FullscreenWindow": {"id": 7}}})
            ]
        );
        let (requests, next) = cycle_requests(7, WindowMode::Fullscreen);
        assert_eq!(next, WindowMode::Tiled);
        assert_eq!(requests, [json!({"Action": {"FullscreenWindow": {"id": 7}}})]);
    }

    #[test]
    fn beside_leaves_both_at_half_the_width() {
        assert_eq!(
            beside_requests(1, 9),
            [
                json!({"Action": {"SetWindowWidth": {"id": 9, "change": {"SetProportion": 50.0}}}}),
                json!({"Action": {"SetWindowWidth": {"id": 1, "change": {"SetProportion": 50.0}}}})
            ]
        );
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
                assert_eq!(windows[0].pid, Some(10));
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
        assert_eq!(ev(&mut index, r#"{"OverviewOpenedOrClosed":{"is_open":false}}"#), None);
    }

    #[test]
    fn maps_keyboard_layout_events() {
        let mut index = WindowIndex::default();
        // Lo que manda niri 26.04 al conectarse.
        let changed = ev(
            &mut index,
            r#"{"KeyboardLayoutsChanged":{"keyboard_layouts":{"names":["English (US)","Spanish"],"current_idx":1}}}"#,
        );
        match changed {
            Some(Event::KeyboardLayoutsChanged { keyboard }) => {
                assert_eq!(keyboard.layouts, ["English (US)", "Spanish"]);
                assert_eq!((keyboard.current, keyboard.short.as_str()), (1, "ES"));
            }
            other => panic!("evento inesperado: {other:?}"),
        }
        assert_eq!(
            ev(&mut index, r#"{"KeyboardLayoutSwitched":{"idx":0}}"#),
            Some(Event::KeyboardLayoutSwitched { current: 0 })
        );
        assert!(map_event(json!({"KeyboardLayoutSwitched":{}}), &mut index).is_err());
    }

    #[test]
    fn screenshot_and_power_requests() {
        let file = std::path::Path::new("/tmp/s.png");
        assert_eq!(
            serde_json::to_string(&screenshot_request(screenshot::Target::Region, file)).unwrap(),
            r#"{"Action":{"Screenshot":{"path":"/tmp/s.png","show_pointer":false}}}"#
        );
        assert_eq!(
            screenshot_request(screenshot::Target::Window, file)["Action"]["ScreenshotWindow"]["id"],
            Value::Null
        );
        assert_eq!(
            screenshot_request(screenshot::Target::Screen, file)["Action"]["ScreenshotScreen"]
                ["write_to_disk"],
            true
        );
        assert_eq!(
            serde_json::to_string(&power_request(false)).unwrap(),
            r#"{"Action":{"PowerOffMonitors":{}}}"#
        );
        assert_eq!(
            serde_json::to_string(&power_request(true)).unwrap(),
            r#"{"Action":{"PowerOnMonitors":{}}}"#
        );
    }

    #[test]
    fn keyboard_layouts_reply_and_switch_request() {
        let reply: NKeyboardLayouts =
            serde_json::from_value(json!({"names":["Spanish","English (US)"],"current_idx":0})).unwrap();
        let keyboard = Keyboard::from(reply);
        assert_eq!((keyboard.name.as_str(), keyboard.short.as_str()), ("Spanish", "ES"));
        assert_eq!(
            serde_json::to_string(&next_layout_request()).unwrap(),
            r#"{"Action":{"SwitchLayout":{"layout":"Next"}}}"#
        );
    }
}
