//! Adaptador de Hyprland.
//!
//! Pedidos: `$XDG_RUNTIME_DIR/hypr/$HYPRLAND_INSTANCE_SIGNATURE/.socket.sock`
//! (una conexión por pedido; `j/<cosa>` devuelve JSON).
//! Eventos: `.socket2.sock` en el mismo directorio, una línea `evento>>datos` por evento.

use std::env;
use std::io::{BufRead, BufReader, Read, Write};
use std::os::unix::net::UnixStream;
use std::path::PathBuf;

use foo_i18n::t;
use serde::de::DeserializeOwned;
use serde::Deserialize;

use crate::model::non_empty;
use crate::{Compositor, Error, Event, Output, Result, Window, Workspace, WorkspaceRef};

pub struct Hyprland {
    dir: PathBuf,
}

impl Hyprland {
    pub fn from_env() -> Result<Self> {
        let sig = env::var("HYPRLAND_INSTANCE_SIGNATURE").map_err(|_| Error::NoCompositor)?;
        let mut candidates = Vec::new();
        if let Ok(runtime) = env::var("XDG_RUNTIME_DIR") {
            candidates.push(PathBuf::from(runtime).join("hypr").join(&sig));
        }
        // Versiones viejas de Hyprland usaban /tmp/hypr.
        candidates.push(PathBuf::from("/tmp/hypr").join(&sig));

        candidates
            .into_iter()
            .find(|dir| dir.join(".socket.sock").exists())
            .map(|dir| Self { dir })
            .ok_or_else(|| Error::Protocol(t!("compositor-hyprland-no-socket", instance = sig)))
    }

    fn request(&self, command: &str) -> Result<String> {
        let mut stream = UnixStream::connect(self.dir.join(".socket.sock"))?;
        stream.write_all(command.as_bytes())?;
        let mut reply = String::new();
        stream.read_to_string(&mut reply)?;
        Ok(reply)
    }

    /// Manda un `dispatch`. Hyprland >= 0.57 lo interpreta como Lua; las versiones anteriores
    /// usan la sintaxis clásica. Se prueba primero la nueva y, si el compositor la rechaza, la
    /// vieja.
    fn dispatch(&self, lua: &str, legacy: &str) -> Result<()> {
        let reply = self.request(lua)?;
        if reply.trim() == "ok" {
            return Ok(());
        }
        let legacy_reply = self.request(legacy)?;
        if legacy_reply.trim() == "ok" {
            Ok(())
        } else {
            Err(Error::Protocol(format!("hyprland: {}", reply.trim())))
        }
    }

    fn query<T: DeserializeOwned>(&self, what: &str) -> Result<T> {
        let raw = self.request(&format!("j/{what}"))?;
        Ok(serde_json::from_str(&raw)?)
    }

    fn monitors(&self) -> Result<Vec<HMonitor>> {
        self.query("monitors")
    }
}

impl Compositor for Hyprland {
    fn name(&self) -> &'static str {
        "hyprland"
    }

    fn outputs(&self) -> Result<Vec<Output>> {
        Ok(convert_outputs(self.monitors()?))
    }

    fn workspaces(&self) -> Result<Vec<Workspace>> {
        let workspaces = self.query("workspaces")?;
        let monitors = self.monitors()?;
        Ok(convert_workspaces(workspaces, &monitors))
    }

    fn windows(&self) -> Result<Vec<Window>> {
        Ok(convert_windows(self.query("clients")?))
    }

    fn focus_workspace(&self, target: &WorkspaceRef) -> Result<()> {
        let (lua, legacy) = focus_commands(target);
        self.dispatch(&lua, &legacy)
    }

    fn focus_window(&self, id: u64) -> Result<()> {
        let (lua, legacy) = focus_window_commands(id);
        self.dispatch(&lua, &legacy)
    }

    fn subscribe(&self, on_event: &mut dyn FnMut(Event) -> bool) -> Result<()> {
        let stream = UnixStream::connect(self.dir.join(".socket2.sock"))?;
        for line in BufReader::new(stream).lines() {
            let line = line?;
            let Some(raw) = parse_line(&line) else { continue };
            let event = match raw {
                Raw::WorkspaceActivated(id) => Event::WorkspaceActivated { id, focused: true },
                Raw::WindowFocused(id) => Event::WindowFocused { id },
                Raw::WindowClosed(id) => Event::WindowClosed { id },
                Raw::WindowTouched(id) => match self.windows()?.into_iter().find(|w| w.id == id) {
                    Some(window) => Event::WindowChanged { window },
                    None => continue,
                },
                Raw::WorkspacesDirty => Event::WorkspacesChanged { workspaces: self.workspaces()? },
                Raw::OutputsDirty => {
                    if !on_event(Event::OutputsChanged { outputs: self.outputs()? }) {
                        return Ok(());
                    }
                    Event::WorkspacesChanged { workspaces: self.workspaces()? }
                }
            };
            if !on_event(event) {
                return Ok(());
            }
        }
        Err(Error::Protocol(t!("compositor-events-closed", name = "Hyprland")))
    }
}

// ---- Tipos de la respuesta JSON de Hyprland (solo los campos que usamos) ----

/// Referencia a un workspace dentro de otro objeto (monitor, ventana).
///
/// Hyprland 0.57 no manda `id` para los workspaces nombrados: se identifican por
/// `name`. En ese caso se usa un id sintético derivado del nombre (ver [`named_id`]).
#[derive(Debug, Deserialize)]
struct HWorkspaceRef {
    #[serde(default)]
    id: Option<i64>,
    #[serde(default)]
    name: String,
}

impl HWorkspaceRef {
    fn id(&self) -> i64 {
        self.id.unwrap_or_else(|| named_id(&self.name))
    }
}

#[derive(Debug, Deserialize)]
struct HMonitor {
    name: String,
    #[serde(default)]
    description: Option<String>,
    focused: bool,
    #[serde(rename = "activeWorkspace")]
    active_workspace: HWorkspaceRef,
}

#[derive(Debug, Deserialize)]
struct HWorkspace {
    #[serde(default)]
    id: Option<i64>,
    name: String,
    monitor: String,
    windows: u32,
}

#[derive(Debug, Deserialize)]
struct HClient {
    address: String,
    title: String,
    class: String,
    workspace: HWorkspaceRef,
    floating: bool,
    #[serde(rename = "focusHistoryID")]
    focus_history_id: i64,
    #[serde(default = "default_true")]
    mapped: bool,
}

fn default_true() -> bool {
    true
}

fn convert_outputs(monitors: Vec<HMonitor>) -> Vec<Output> {
    monitors
        .into_iter()
        .map(|m| Output { name: m.name, focused: m.focused, description: m.description.and_then(non_empty) })
        .collect()
}

fn convert_workspaces(workspaces: Vec<HWorkspace>, monitors: &[HMonitor]) -> Vec<Workspace> {
    let mut out: Vec<Workspace> = workspaces
        .into_iter()
        // Los workspaces especiales (scratchpads) quedan fuera del modelo por ahora.
        .filter(|w| !w.name.starts_with("special"))
        .map(|w| {
            let id = w.id.unwrap_or_else(|| named_id(&w.name));
            let monitor = monitors.iter().find(|m| m.name == w.monitor);
            let active = monitor.is_some_and(|m| m.active_workspace.id() == id);
            let focused = active && monitor.is_some_and(|m| m.focused);
            let name = if w.name == id.to_string() { None } else { Some(w.name) };
            Workspace {
                id,
                // Los que Hyprland no numera (nombrados) no tienen `idx`.
                idx: w.id.and_then(|n| u32::try_from(n).ok()).unwrap_or(0),
                name,
                output: Some(w.monitor),
                active,
                focused,
                windows: w.windows,
                urgent: false,
            }
        })
        .collect();
    out.sort_by_key(|w| w.id);
    out
}

fn convert_windows(clients: Vec<HClient>) -> Vec<Window> {
    clients
        .into_iter()
        .filter(|c| c.mapped)
        .filter_map(|c| {
            Some(Window {
                id: parse_address(&c.address)?,
                title: non_empty(c.title),
                app_id: non_empty(c.class),
                workspace_id: Some(c.workspace.id()),
                focused: c.focus_history_id == 0,
                floating: c.floating,
            })
        })
        .collect()
}

/// Hyprland identifica ventanas por dirección hex (`0x55d1...` en JSON, sin `0x` en eventos).
fn parse_address(s: &str) -> Option<u64> {
    let s = s.trim();
    let hex = s.strip_prefix("0x").unwrap_or(s);
    if hex.is_empty() {
        None
    } else {
        u64::from_str_radix(hex, 16).ok()
    }
}

/// Evento de Hyprland ya interpretado, antes de pedir los datos que falten.
#[derive(Debug, PartialEq, Eq)]
enum Raw {
    WorkspaceActivated(i64),
    WindowFocused(Option<u64>),
    WindowClosed(u64),
    /// Se abrió o cambió una ventana: hay que pedir sus datos.
    WindowTouched(u64),
    /// Cambió la lista de workspaces: hay que pedirla entera.
    WorkspacesDirty,
    /// Cambiaron los monitores.
    OutputsDirty,
}

fn parse_line(line: &str) -> Option<Raw> {
    let (name, data) = line.split_once(">>")?;
    let first = data.split(',').next().unwrap_or("");
    match name {
        // workspacev2>>ID,NOMBRE
        "workspacev2" => Some(Raw::WorkspaceActivated(workspace_id(first))),
        // focusedmonv2>>MONITOR,ID_WORKSPACE
        "focusedmonv2" => data.split(',').nth(1).map(|w| Raw::WorkspaceActivated(workspace_id(w))),
        // activewindowv2>>DIRECCION (vacío si no hay ventana enfocada)
        "activewindowv2" => Some(Raw::WindowFocused(parse_address(first))),
        "closewindow" => parse_address(first).map(Raw::WindowClosed),
        "openwindow" | "movewindowv2" | "windowtitlev2" | "changefloatingmode" => {
            parse_address(first).map(Raw::WindowTouched)
        }
        "createworkspacev2" | "destroyworkspacev2" | "moveworkspacev2" | "renameworkspace" => {
            Some(Raw::WorkspacesDirty)
        }
        "monitoradded" | "monitorremoved" => Some(Raw::OutputsDirty),
        _ => None,
    }
}

/// Id sintético para un workspace sin `id` numérico (nombrado, Hyprland 0.57).
///
/// Es estable (FNV-1a del nombre), negativo y cabe en 53 bits, así que sobrevive a un
/// viaje por JSON/JavaScript. Está por debajo de -2^40 para no chocar con los ids
/// negativos reales de Hyprland, que son chicos.
fn named_id(name: &str) -> i64 {
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    for byte in name.bytes() {
        hash ^= u64::from(byte);
        hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
    }
    -(((hash & ((1 << 52) - 1)) | (1 << 40)) as i64)
}

/// Id de workspace de un evento: numérico, o el nombre si Hyprland no lo numera.
fn workspace_id(raw: &str) -> i64 {
    raw.parse().unwrap_or_else(|_| named_id(raw))
}

/// Pedidos `dispatch` para enfocar un workspace: (Lua de Hyprland >= 0.57, clásico).
///
/// En la sintaxis Lua el prefijo `id:` crearía un workspace *llamado* `id:N`, así que
/// tanto `Index` como `Id` mandan el número solo.
fn focus_commands(target: &WorkspaceRef) -> (String, String) {
    let arg = match target {
        WorkspaceRef::Index(n) => n.to_string(),
        WorkspaceRef::Id(id) => id.to_string(),
        WorkspaceRef::Name(name) => format!("name:{name}"),
    };
    let quoted = arg.replace('\\', "\\\\").replace('"', "\\\"");
    (format!("dispatch hl.dsp.focus({{workspace=\"{quoted}\"}})"), format!("dispatch workspace {arg}"))
}

/// Pedidos `dispatch` para enfocar una ventana: (Lua de Hyprland >= 0.57, clásico). Enfocar una
/// ventana de otro workspace cambia a ese workspace.
fn focus_window_commands(id: u64) -> (String, String) {
    (
        format!("dispatch hl.dsp.focus({{window=\"address:0x{id:x}\"}})"),
        format!("dispatch focuswindow address:0x{id:x}"),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_event_lines() {
        assert_eq!(parse_line("workspacev2>>3,3"), Some(Raw::WorkspaceActivated(3)));
        assert_eq!(parse_line("focusedmonv2>>DP-1,5"), Some(Raw::WorkspaceActivated(5)));
        assert_eq!(parse_line("activewindowv2>>55d1a2b3c4"), Some(Raw::WindowFocused(Some(0x55d1a2b3c4))));
        assert_eq!(parse_line("activewindowv2>>"), Some(Raw::WindowFocused(None)));
        assert_eq!(parse_line("closewindow>>abc"), Some(Raw::WindowClosed(0xabc)));
        assert_eq!(parse_line("openwindow>>abc,2,firefox,Inicio"), Some(Raw::WindowTouched(0xabc)));
        assert_eq!(parse_line("createworkspacev2>>4,4"), Some(Raw::WorkspacesDirty));
        assert_eq!(parse_line("monitoradded>>HDMI-A-1"), Some(Raw::OutputsDirty));
        assert_eq!(parse_line("workspace>>3"), None);
        assert_eq!(parse_line("workspacev2>>web,web"), Some(Raw::WorkspaceActivated(named_id("web"))));
        assert_eq!(parse_line("focusedmonv2>>DP-1,web"), Some(Raw::WorkspaceActivated(named_id("web"))));
        assert_eq!(parse_line("basura"), None);
    }

    #[test]
    fn converts_workspaces() {
        let monitors: Vec<HMonitor> = serde_json::from_str(
            r#"[
              {"id":0,"name":"DP-1","description":"Dell U2720Q","focused":true,
               "activeWorkspace":{"id":2,"name":"2"},"specialWorkspace":{"id":0,"name":""}},
              {"id":1,"name":"HDMI-A-1","description":"","focused":false,
               "activeWorkspace":{"id":5,"name":"web"},"specialWorkspace":{"id":0,"name":""}}
            ]"#,
        )
        .unwrap();
        let workspaces: Vec<HWorkspace> = serde_json::from_str(
            r#"[
              {"id":5,"name":"web","monitor":"HDMI-A-1","monitorID":1,"windows":1,"hasfullscreen":false},
              {"id":1,"name":"1","monitor":"DP-1","monitorID":0,"windows":0,"hasfullscreen":false},
              {"id":2,"name":"2","monitor":"DP-1","monitorID":0,"windows":3,"hasfullscreen":false},
              {"id":-98,"name":"special:magic","monitor":"DP-1","monitorID":0,"windows":1,"hasfullscreen":false}
            ]"#,
        )
        .unwrap();

        let ws = convert_workspaces(workspaces, &monitors);
        assert_eq!(ws.iter().map(|w| w.id).collect::<Vec<_>>(), vec![1, 2, 5]);
        assert!(ws[1].active && ws[1].focused);
        assert!(ws[2].active && !ws[2].focused);
        assert_eq!(ws[2].name.as_deref(), Some("web"));
        assert_eq!(ws[0].name, None);

        let outs = convert_outputs(monitors);
        assert_eq!(outs[0].description.as_deref(), Some("Dell U2720Q"));
        assert_eq!(outs[1].description, None);
    }

    #[test]
    fn converts_windows() {
        let clients: Vec<HClient> = serde_json::from_str(
            r#"[
              {"address":"0x55d1a2b3c4","mapped":true,"hidden":false,"at":[0,0],"size":[800,600],
               "workspace":{"id":2,"name":"2"},"floating":false,"class":"foot","title":"~",
               "focusHistoryID":0},
              {"address":"0xabc","mapped":false,"workspace":{"id":-1,"name":""},"floating":false,
               "class":"","title":"","focusHistoryID":3}
            ]"#,
        )
        .unwrap();
        let windows = convert_windows(clients);
        assert_eq!(windows.len(), 1);
        assert_eq!(windows[0].id, 0x55d1a2b3c4);
        assert_eq!(windows[0].app_id.as_deref(), Some("foot"));
        assert!(windows[0].focused);
    }
    #[test]
    fn focus_window_commands_use_the_hex_address() {
        let (lua, legacy) = focus_window_commands(0x55e2_caf3_3480);
        assert_eq!(lua, r#"dispatch hl.dsp.focus({window="address:0x55e2caf33480"})"#);
        assert_eq!(legacy, "dispatch focuswindow address:0x55e2caf33480");
    }

    #[test]
    fn focus_window_falls_back_to_the_classic_syntax() {
        let (hypr, seen) = fake_hyprland("window-old", |cmd| {
            if cmd.starts_with("dispatch hl.") {
                "Invalid dispatcher".into()
            } else {
                "ok".into()
            }
        });
        hypr.focus_window(0xabc).unwrap();
        assert_eq!(
            *seen.lock().unwrap(),
            vec![r#"dispatch hl.dsp.focus({window="address:0xabc"})"#, "dispatch focuswindow address:0xabc"]
        );
        let (hypr, seen) = fake_hyprland("window-new", |_| "ok".into());
        hypr.focus_window(0xabc).unwrap();
        assert_eq!(seen.lock().unwrap().len(), 1);
    }

    #[test]
    fn focus_commands_for_each_ref() {
        let (lua, legacy) = focus_commands(&WorkspaceRef::Index(3));
        assert_eq!(lua, r#"dispatch hl.dsp.focus({workspace="3"})"#);
        assert_eq!(legacy, "dispatch workspace 3");
        let (lua, _) = focus_commands(&WorkspaceRef::Id(-98));
        assert_eq!(lua, r#"dispatch hl.dsp.focus({workspace="-98"})"#);
        let (lua, legacy) = focus_commands(&WorkspaceRef::Name("web".into()));
        assert_eq!(lua, r#"dispatch hl.dsp.focus({workspace="name:web"})"#);
        assert_eq!(legacy, "dispatch workspace name:web");
    }

    #[test]
    fn focus_commands_escape_quotes() {
        let (lua, _) = focus_commands(&WorkspaceRef::Name(r#"a"b\c"#.into()));
        assert_eq!(lua, r#"dispatch hl.dsp.focus({workspace="name:a\"b\\c"})"#);
    }

    #[test]
    fn named_workspaces_without_id() {
        // Hyprland 0.57.2: los workspaces nombrados no traen `id`.
        let monitors: Vec<HMonitor> = serde_json::from_str(
            r#"[{"name":"Virtual-1","focused":true,
                "activeWorkspace":{"address":"web","type":"normal","name":"web"}}]"#,
        )
        .unwrap();
        let workspaces: Vec<HWorkspace> = serde_json::from_str(
            r#"[{"address":"web","type":"normal","name":"web","monitor":"Virtual-1","windows":1},
                {"address":"4","id":4,"type":"normal","name":"4","monitor":"Virtual-1","windows":0}]"#,
        )
        .unwrap();
        let ws = convert_workspaces(workspaces, &monitors);
        let web = ws.iter().find(|w| w.name.as_deref() == Some("web")).unwrap();
        assert_eq!(web.id, named_id("web"));
        assert_eq!((web.idx, web.active, web.focused, web.windows), (0, true, true, 1));
        let four = ws.iter().find(|w| w.id == 4).unwrap();
        assert_eq!((four.name.as_deref(), four.idx, four.active), (None, 4, false));
    }

    #[test]
    fn named_id_is_stable_and_safe() {
        assert_eq!(named_id("web"), named_id("web"));
        assert_ne!(named_id("web"), named_id("mail"));
        let id = named_id("web");
        assert!(id < -(1 << 40) && id > -(1 << 53));
        let window: HClient = serde_json::from_str(
            r#"{"address":"0x55e2ca959f70","title":"t","class":"foot","floating":false,
                "focusHistoryID":0,"workspace":{"address":"web","type":"normal","name":"web"}}"#,
        )
        .unwrap();
        assert_eq!(convert_windows(vec![window])[0].workspace_id, Some(named_id("web")));
    }

    /// Socket falso de Hyprland: contesta cada pedido con `reply(pedido)` y los anota.
    fn fake_hyprland(
        name: &str,
        reply: impl Fn(&str) -> String + Send + 'static,
    ) -> (Hyprland, std::sync::Arc<std::sync::Mutex<Vec<String>>>) {
        use std::os::unix::net::UnixListener;
        use std::sync::{Arc, Mutex};

        let dir = std::env::temp_dir().join(format!("foo-test-{}-{name}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join(".socket.sock");
        let _ = std::fs::remove_file(&path);
        let listener = UnixListener::bind(&path).unwrap();
        let seen = Arc::new(Mutex::new(Vec::new()));
        let log = Arc::clone(&seen);
        std::thread::spawn(move || {
            for conn in listener.incoming() {
                let Ok(mut conn) = conn else { break };
                let mut command = String::new();
                // El cliente manda el pedido y espera la respuesta sin cerrar la escritura.
                let mut buf = [0u8; 512];
                let n = conn.read(&mut buf).unwrap_or(0);
                command.push_str(&String::from_utf8_lossy(&buf[..n]));
                let answer = reply(&command);
                log.lock().unwrap().push(command);
                let _ = conn.write_all(answer.as_bytes());
            }
        });
        (Hyprland { dir }, seen)
    }

    #[test]
    fn focus_uses_lua_syntax_when_accepted() {
        let (hypr, seen) = fake_hyprland("new", |_| "ok".into());
        hypr.focus_workspace(&WorkspaceRef::Index(3)).unwrap();
        assert_eq!(*seen.lock().unwrap(), vec![r#"dispatch hl.dsp.focus({workspace="3"})"#]);
    }

    #[test]
    fn focus_falls_back_to_classic_syntax() {
        // Hyprland < 0.57: no conoce el dispatcher Lua, sí el clásico.
        let (hypr, seen) = fake_hyprland("old", |cmd| {
            if cmd.starts_with("dispatch hl.") {
                "Invalid dispatcher".into()
            } else {
                "ok".into()
            }
        });
        hypr.focus_workspace(&WorkspaceRef::Name("web".into())).unwrap();
        assert_eq!(
            *seen.lock().unwrap(),
            vec![r#"dispatch hl.dsp.focus({workspace="name:web"})"#, "dispatch workspace name:web"]
        );
    }

    #[test]
    fn focus_reports_error_when_both_fail() {
        let (hypr, seen) = fake_hyprland("none", |_| "error: boom".into());
        let err = hypr.focus_workspace(&WorkspaceRef::Index(9)).unwrap_err();
        assert!(err.to_string().contains("error: boom"), "{err}");
        assert_eq!(seen.lock().unwrap().len(), 2);
    }
}
