//! Adaptador de Hyprland.
//!
//! Pedidos: `$XDG_RUNTIME_DIR/hypr/$HYPRLAND_INSTANCE_SIGNATURE/.socket.sock`
//! (una conexión por pedido; `j/<cosa>` devuelve JSON).
//! Eventos: `.socket2.sock` en el mismo directorio, una línea `evento>>datos` por evento.

use std::env;
use std::io::{BufRead, BufReader, Read, Write};
use std::os::unix::net::UnixStream;
use std::path::{Path, PathBuf};

use foo_i18n::t;
use serde::de::DeserializeOwned;
use serde::Deserialize;

use crate::display::{self, DisplayOutput};
use crate::keyboard::short_name;
use crate::model::non_empty;
use crate::screenshot;
use crate::{Change, Compositor, Error, Event, Keyboard, Output, Result, Window, Workspace, WorkspaceRef};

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

    /// Con `grim` y `slurp`; la ventana enfocada, por la posición que da `activewindow`.
    fn screenshot(&self, target: screenshot::Target, file: &Path) -> Result<screenshot::Delivery> {
        let output = self.outputs().ok().and_then(|o| o.into_iter().find(|o| o.focused)).map(|o| o.name);
        let window = match target {
            screenshot::Target::Window => {
                let active: HActiveWindow = self.query("activewindow")?;
                screenshot::geometry(active.at[0], active.at[1], active.size[0], active.size[1])
            }
            _ => None,
        };
        screenshot::with_grim(target, output.as_deref(), window, file)
    }

    /// `dispatch dpms off|on`. Sin verificar con la sintaxis Lua de Hyprland >= 0.57.
    fn power_outputs(&self, on: bool) -> Result<()> {
        let state = if on { "on" } else { "off" };
        self.dispatch(
            &format!("dispatch hl.dsp.dpms({{action=\"{state}\"}})"),
            &format!("dispatch dpms {state}"),
        )
    }

    fn keyboard(&self) -> Result<Keyboard> {
        let devices: HDevices = self.query("devices")?;
        Ok(convert_keyboard(&devices.keyboards))
    }

    /// `hyprctl switchxkblayout all next`: no es un `dispatch`, así que no cambió con la sintaxis Lua.
    fn next_keyboard_layout(&self) -> Result<()> {
        let reply = self.request(NEXT_LAYOUT)?;
        if reply.trim() == "ok" {
            Ok(())
        } else {
            Err(Error::Protocol(format!("hyprland: {}", reply.trim())))
        }
    }

    /// `monitors all`: también los apagados, que `monitors` no lista.
    fn displays(&self) -> Result<Vec<DisplayOutput>> {
        Ok(display::hyprland::convert(self.query("monitors all")?))
    }

    /// `keyword monitor <regla>` con la regla completa del monitor (Hyprland no cambia un solo
    /// ajuste). Sin verificar con la configuración en Lua de Hyprland >= 0.57 (ADR 0012).
    fn configure_output(&self, name: &str, change: &Change) -> Result<()> {
        let outputs = self.displays()?;
        let output = outputs.iter().find(|o| o.name == name).ok_or_else(|| {
            Error::InvalidArgument(t!(
                "compositor-display-output-unknown",
                output = name,
                outputs = outputs.iter().map(|o| o.name.as_str()).collect::<Vec<_>>().join(", ")
            ))
        })?;
        let command = format!("keyword monitor {}", display::hyprland::rule(output, change));
        let reply = self.request(&command)?;
        if reply.trim() == "ok" {
            Ok(())
        } else {
            let reason = reply.trim().to_string();
            Err(Error::Protocol(t!("compositor-display-command-failed", command = command, reason = reason)))
        }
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
                // Un teclado que no se pudo leer no corta la escucha: se corrige con el próximo evento.
                Raw::KeyboardDirty => match self.keyboard() {
                    Ok(keyboard) => Event::KeyboardLayoutsChanged { keyboard },
                    Err(_) => continue,
                },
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
    #[serde(default)]
    pid: i64,
}

/// `j/activewindow`: dónde está la ventana enfocada (en píxeles lógicos globales).
#[derive(Debug, Deserialize)]
struct HActiveWindow {
    #[serde(default)]
    at: [i64; 2],
    #[serde(default)]
    size: [i64; 2],
}

fn default_true() -> bool {
    true
}

/// `j/devices`: solo los teclados.
#[derive(Debug, Deserialize)]
struct HDevices {
    #[serde(default)]
    keyboards: Vec<HKeyboard>,
}

#[derive(Debug, Deserialize)]
struct HKeyboard {
    /// Los códigos de xkb separados por coma: `"us,es"`.
    #[serde(default)]
    layout: String,
    /// El nombre largo de la activa: `"English (US)"`.
    #[serde(default)]
    active_keymap: String,
    /// El índice de la activa (solo en las versiones nuevas de Hyprland).
    #[serde(default)]
    active_layout_index: Option<u32>,
    /// Es el teclado principal (el que manda en la barra).
    #[serde(default)]
    main: bool,
}

/// El pedido de `hyprctl switchxkblayout all next`.
const NEXT_LAYOUT: &str = "switchxkblayout all next";

/// La distribución del teclado principal (o del primero, si ninguno está marcado como principal).
/// `layouts` son los códigos de xkb; el nombre largo es el de `active_keymap`. Si Hyprland no da el
/// índice de la activa, se busca el código que tenga el mismo nombre corto que `active_keymap`.
fn convert_keyboard(keyboards: &[HKeyboard]) -> Keyboard {
    let Some(main) = keyboards.iter().find(|k| k.main).or(keyboards.first()) else {
        return Keyboard::default();
    };
    let layouts: Vec<String> =
        main.layout.split(',').map(str::trim).filter(|l| !l.is_empty()).map(String::from).collect();
    let short = short_name(&main.active_keymap);
    let current = main
        .active_layout_index
        .filter(|i| (*i as usize) < layouts.len())
        .or_else(|| layouts.iter().position(|l| short_name(l) == short).map(|i| i as u32))
        .unwrap_or(0);
    let name = if main.active_keymap.is_empty() {
        layouts.get(current as usize).cloned().unwrap_or_default()
    } else {
        main.active_keymap.clone()
    };
    Keyboard { short: short_name(&name), name, current, layouts }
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
                pid: u32::try_from(c.pid).ok().filter(|p| *p > 0),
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
    /// Cambió la distribución del teclado (o se recargó la configuración): hay que pedirla.
    KeyboardDirty,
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
        // activelayout>>TECLADO,DISTRIBUCIÓN (llega por cada teclado: food descarta lo que no cambia)
        "activelayout" | "configreloaded" => Some(Raw::KeyboardDirty),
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
        assert_eq!(
            parse_line("activelayout>>at-translated-set-2-keyboard,Spanish"),
            Some(Raw::KeyboardDirty)
        );
        assert_eq!(parse_line("configreloaded>>"), Some(Raw::KeyboardDirty));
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
               "focusHistoryID":0,"pid":4242},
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
        assert_eq!(windows[0].pid, Some(4242));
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
    fn converts_the_main_keyboard() {
        let devices: HDevices = serde_json::from_str(
            r#"{"mice":[],"keyboards":[
                {"address":"0x1","name":"power-button","layout":"us","active_keymap":"English (US)","main":false},
                {"address":"0x2","name":"at-translated-set-2-keyboard","layout":"us,es","variant":",",
                 "active_keymap":"Spanish","capsLock":false,"numLock":true,"main":true}
            ]}"#,
        )
        .unwrap();
        let k = convert_keyboard(&devices.keyboards);
        assert_eq!(k.layouts, ["us", "es"]);
        assert_eq!((k.current, k.name.as_str(), k.short.as_str()), (1, "Spanish", "ES"));

        // Con el índice que dan las versiones nuevas, manda el índice.
        let k = convert_keyboard(&[HKeyboard {
            layout: "latam,us".into(),
            active_keymap: "Spanish (Latin American)".into(),
            active_layout_index: Some(0),
            main: false,
        }]);
        assert_eq!((k.current, k.short.as_str()), (0, "LA"));

        assert_eq!(convert_keyboard(&[]), Keyboard::default());
    }

    #[test]
    fn next_layout_is_a_plain_command() {
        let (hypr, seen) = fake_hyprland("layout", |_| "ok".into());
        hypr.next_keyboard_layout().unwrap();
        assert_eq!(*seen.lock().unwrap(), vec!["switchxkblayout all next"]);
        let (hypr, _) = fake_hyprland("layout-error", |_| "device not found".into());
        assert!(hypr.next_keyboard_layout().is_err());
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
