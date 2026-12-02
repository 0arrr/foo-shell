//! `foo agent`: el estado de los agentes de IA (lo que muestran los foodies).
//!
//! Todo pasa por `food`, que guarda las sesiones. Los hooks de Claude Code llaman a
//! `foo agent hook claude`. Modelo y protocolo: docs/adr/0006-foodies.md.

use std::io::{self, BufRead, BufReader, Read, Write};
use std::os::unix::net::UnixStream;
use std::path::{Path, PathBuf};
use std::time::Duration;

use foo_agent::hook::{self, Action};
use foo_agent::{install, ActivityKind, Report, Session, State, Status};
use foo_apps::Error as AppsError;
use foo_compositor::Window;
use foo_config::Error as ConfigError;
use foo_i18n::t;
use serde_json::{json, Value};

use crate::{fud_request, CliError};

/// Lo más que se lee de la entrada estándar de un hook.
const HOOK_INPUT_MAX: u64 = 1 << 20;
/// Cuánto espera un hook a `food`. Nunca tiene que frenar al agente.
const HOOK_TIMEOUT: Duration = Duration::from_millis(500);

/// Comandos `foo agent ...`. `None` si `words` no es uno de ellos.
pub fn command(words: &[&str], json: bool) -> Option<Result<(), CliError>> {
    let ["agent", rest @ ..] = words else { return None };
    Some(match rest {
        ["set", args @ ..] => set(args, json),
        ["clear", args @ ..] => clear(args, json),
        ["status"] => status(json),
        ["focus", args @ ..] => focus(args, json),
        ["install-hooks", args @ ..] => install_hooks(args, json),
        // Un hook no puede romper nunca al agente: pase lo que pase, sale con 0. Claude Code
        // toma el código 2 (el de "uso incorrecto" de `foo`) como orden de bloquear la acción,
        // así que ni un hook mal escrito puede salir con error.
        ["hook", rest @ ..] => {
            match rest {
                ["claude"] => {
                    let _ = hook_claude();
                }
                _ => eprintln!("foo: {}", t!("cli-agent-hook-unknown", hook = rest.join(" "))),
            }
            Ok(())
        }
        _ => Err(usage()),
    })
}

fn usage() -> CliError {
    CliError::Usage(t!("cli-agent-usage"))
}

/// Las opciones `--agent`, `--session`, `--activity`, `--target`, `--parent` y `--project`, y las
/// palabras sueltas.
#[derive(Default)]
struct Options<'a> {
    positional: Vec<&'a str>,
    agent: Option<&'a str>,
    session: Option<&'a str>,
    activity: Option<&'a str>,
    target: Option<&'a str>,
    parent: Option<&'a str>,
    project: Option<&'a str>,
}

impl Options<'_> {
    fn has_report_fields(&self) -> bool {
        self.activity.is_some() || self.target.is_some() || self.parent.is_some() || self.project.is_some()
    }
}

fn options<'a>(args: &[&'a str]) -> Result<Options<'a>, CliError> {
    let mut out = Options::default();
    let mut it = args.iter().copied();
    while let Some(arg) = it.next() {
        let slot = match arg {
            "--agent" => &mut out.agent,
            "--session" => &mut out.session,
            "--activity" => &mut out.activity,
            "--target" => &mut out.target,
            "--parent" => &mut out.parent,
            "--project" => &mut out.project,
            _ if arg.starts_with("--") => {
                return Err(CliError::Usage(t!("cli-unknown-option", option = arg)));
            }
            _ => {
                out.positional.push(arg);
                continue;
            }
        };
        *slot = Some(it.next().ok_or_else(|| CliError::Usage(t!("cli-option-missing-value", option = arg)))?);
    }
    Ok(out)
}

fn set(args: &[&str], json: bool) -> Result<(), CliError> {
    let opts = options(args)?;
    let [state] = opts.positional.as_slice() else { return Err(usage()) };
    // Se valida acá para que un estado mal escrito sea un error de uso (2) y no dependa de `food`.
    let state: State = state.parse().map_err(|e: foo_agent::Error| CliError::Usage(e.to_string()))?;

    // `--activity` y `--target` van juntos: la UI muestra «Editando main.rs».
    let activity = match (opts.activity, opts.target) {
        (Some(kind), Some(target)) => {
            let kind: ActivityKind =
                kind.parse().map_err(|e: foo_agent::Error| CliError::Usage(e.to_string()))?;
            Some(json!({ "kind": kind, "target": target }))
        }
        (None, None) => None,
        _ => return Err(CliError::Usage(t!("cli-agent-activity-needs-target"))),
    };
    let mut request = json!({ "request": "agent_set", "state": state, "agent": opts.agent.unwrap_or("cli") });
    let fields = [("session", opts.session), ("parent", opts.parent), ("project", opts.project)];
    for (key, value) in fields {
        if let Some(value) = value {
            request[key] = value.into();
        }
    }
    if let Some(activity) = activity {
        request["activity"] = activity;
    }
    request["pids"] = json!(ancestors());
    print_reply(&fud_request(&request)?, json, false)
}

fn clear(args: &[&str], json: bool) -> Result<(), CliError> {
    let opts = options(args)?;
    if !opts.positional.is_empty() || opts.has_report_fields() {
        return Err(usage());
    }
    let mut request = json!({ "request": "agent_clear" });
    if let Some(agent) = opts.agent {
        request["agent"] = agent.into();
    }
    if let Some(session) = opts.session {
        request["session"] = session.into();
    }
    print_reply(&fud_request(&request)?, json, false)
}

fn status(json: bool) -> Result<(), CliError> {
    print_reply(&fud_request(&json!({ "request": "agent" }))?, json, true)
}

/// `foo agent focus [--agent NOMBRE] [--session ID]`: enfoca la ventana donde corre el agente. Sin
/// `--session`, la del que más necesita a la persona (el mismo orden que el estado global: primero
/// el que espera un permiso, después el que falló...).
fn focus(args: &[&str], json: bool) -> Result<(), CliError> {
    let opts = options(args)?;
    if !opts.positional.is_empty() || opts.has_report_fields() {
        return Err(usage());
    }
    let reply = fud_request(&json!({ "request": "agent" }))?;
    let status: Status = serde_json::from_value(reply.get("ok").cloned().unwrap_or(Value::Null))
        .map_err(|e| CliError::Food(t!("cli-food-bad-reply", error = e.to_string())))?;
    let compositor = foo_compositor::connect()?;
    let windows = compositor.windows()?;
    let Some(id) = pick_window(&status.sessions, &windows, opts.agent, opts.session) else {
        return Err(CliError::Apps(AppsError::NotFound(t!("cli-agent-focus-not-found"))));
    };
    compositor.focus_window(id)?;
    if json {
        println!("{}", json!({ "ok": true, "window": id }));
    }
    Ok(())
}

/// La ventana de un agente. Con `session`, esa sesión (si es una cría sin procesos propios, la de
/// su padre); sin ella, la primera que tenga ventana entre las sesiones ordenadas por prioridad y,
/// a igual prioridad, la más reciente. `agent` filtra en los dos casos.
fn pick_window(
    sessions: &[Session],
    windows: &[Window],
    agent: Option<&str>,
    session: Option<&str>,
) -> Option<u64> {
    let of_agent = |s: &&Session| agent.map_or(true, |a| a == s.agent);
    let mut candidates: Vec<&Session> = match session {
        Some(id) => {
            let found = sessions.iter().filter(of_agent).find(|s| s.session == id)?;
            let parent = found
                .parent
                .as_deref()
                .and_then(|p| sessions.iter().find(|s| s.agent == found.agent && s.session == p));
            std::iter::once(found).chain(parent).collect()
        }
        None => {
            let mut all: Vec<&Session> = sessions.iter().filter(of_agent).collect();
            all.sort_by_key(|s| std::cmp::Reverse((s.state.priority(), s.updated_ms)));
            all
        }
    };
    candidates.dedup_by(|a, b| a.agent == b.agent && a.session == b.session);
    candidates.into_iter().find_map(|s| window_of(s, windows))
}

/// La ventana que tiene alguno de los procesos de la sesión, empezando por el más cercano. Si una
/// terminal muestra varias ventanas desde un solo proceso (`foot --server`, kitty con una sola
/// instancia), gana la que tiene el nombre del proyecto en el título; si no, la primera.
fn window_of(session: &Session, windows: &[Window]) -> Option<u64> {
    session.pids.iter().find_map(|pid| {
        let mine: Vec<&Window> = windows.iter().filter(|w| w.pid == Some(*pid)).collect();
        let by_project = session.project.as_deref().and_then(|project| {
            mine.iter().find(|w| w.title.as_deref().is_some_and(|t| t.contains(project)))
        });
        by_project.or(mine.first()).map(|w| w.id)
    })
}

/// Los procesos de los que viene `foo`, del padre hacia arriba y sin el 1: el que corrió el hook, el
/// agente, la shell, la terminal... Se leen de `/proc`; si algo falla, la lista se corta ahí.
fn ancestors() -> Vec<u32> {
    let mut out = Vec::new();
    let mut pid = std::os::unix::process::parent_id();
    while pid > 1 && out.len() < foo_agent::MAX_PIDS {
        out.push(pid);
        match std::fs::read_to_string(format!("/proc/{pid}/stat")).ok().as_deref().and_then(parent_pid) {
            Some(parent) => pid = parent,
            None => break,
        }
    }
    out
}

/// El padre en una línea de `/proc/<pid>/stat`: el segundo campo después del nombre, que va entre
/// paréntesis y puede tener espacios y paréntesis.
fn parent_pid(stat: &str) -> Option<u32> {
    stat[stat.rfind(')')? + 1..].split_whitespace().nth(1)?.parse().ok()
}

/// Muestra el estado que devolvió `food`. Con `--json` siempre; sin él, solo `status`
/// escribe algo (los demás comandos callan si salieron bien).
fn print_reply(reply: &Value, json: bool, always: bool) -> Result<(), CliError> {
    let ok = reply.get("ok").cloned().unwrap_or(Value::Null);
    if json {
        let text = serde_json::to_string_pretty(&ok)
            .map_err(|e| CliError::Food(t!("cli-food-bad-reply", error = e.to_string())))?;
        println!("{text}");
    } else if always {
        let status: Status = serde_json::from_value(ok)
            .map_err(|e| CliError::Food(t!("cli-food-bad-reply", error = e.to_string())))?;
        print!("{}", human(&status));
    }
    Ok(())
}

/// El nombre del estado en el idioma de la persona (el de los globos de los foodies).
fn state_name(state: State) -> String {
    foo_i18n::tr(&format!("foodie-state-{state}"), &[])
}

/// Lo que está tocando, como lo dice la etiqueta del foodie («Editando main.rs»).
fn activity_text(activity: Option<&foo_agent::Activity>) -> String {
    activity
        .map(|a| {
            format!(
                "  {}",
                foo_i18n::tr(
                    &format!("foodie-detail-{}", a.kind.as_str()),
                    &[("target", a.target.as_str().into())]
                )
            )
        })
        .unwrap_or_default()
}

fn human(status: &Status) -> String {
    let mut out = match &status.agent {
        Some(agent) => {
            format!("{}  {agent}{}\n", state_name(status.state), activity_text(status.activity.as_ref()))
        }
        None => format!("{}\n", state_name(status.state)),
    };
    for s in &status.sessions {
        let indent = if s.parent.is_some() { "    " } else { "  " };
        let species = foo_i18n::tr(&format!("foodie-species-{}", s.species), &[]);
        out.push_str(&format!(
            "{indent}{species}  {}/{}  {}{}\n",
            s.agent,
            s.session,
            state_name(s.state),
            activity_text(s.activity.as_ref())
        ));
    }
    out
}

/// Lee el JSON de un hook de Claude Code por la entrada estándar y se lo pasa a `food`.
fn hook_claude() -> Result<(), String> {
    let mut input = String::new();
    std::io::stdin().take(HOOK_INPUT_MAX).read_to_string(&mut input).map_err(|e| e.to_string())?;
    let pids = ancestors();
    for action in hook::claude(&input).map_err(|e| e.to_string())? {
        send_with_timeout(&request_for(action, &pids))?;
    }
    Ok(())
}

/// El pedido a `food` para una acción de un hook (`pids`: de dónde viene, ver [`ancestors`]).
fn request_for(action: Action, pids: &[u32]) -> Value {
    match action {
        Action::Set(Report { agent, session, state, activity, parent, project, .. }) => {
            let mut request =
                json!({ "request": "agent_set", "state": state, "agent": agent, "session": session });
            if !pids.is_empty() {
                request["pids"] = json!(pids);
            }
            if let Some(activity) = activity {
                request["activity"] = json!(activity);
            }
            if let Some(parent) = parent {
                request["parent"] = parent.into();
            }
            if let Some(project) = project {
                request["project"] = project.into();
            }
            request
        }
        Action::Clear { agent, session } => {
            json!({ "request": "agent_clear", "agent": agent, "session": session })
        }
    }
}

/// Manda un pedido a `food` sin esperar de más. Si `food` no está, no es un problema.
fn send_with_timeout(request: &Value) -> Result<(), String> {
    let runtime =
        std::env::var_os("XDG_RUNTIME_DIR").map(std::path::PathBuf::from).unwrap_or_else(std::env::temp_dir);
    let mut stream = UnixStream::connect(runtime.join("foo").join("food.sock")).map_err(|e| e.to_string())?;
    stream.set_write_timeout(Some(HOOK_TIMEOUT)).map_err(|e| e.to_string())?;
    stream.set_read_timeout(Some(HOOK_TIMEOUT)).map_err(|e| e.to_string())?;
    writeln!(stream, "{request}").map_err(|e| e.to_string())?;
    // Se espera la respuesta para que `food` termine de procesar antes de que el hook salga.
    let mut line = String::new();
    BufReader::new(stream).read_line(&mut line).map_err(|e| e.to_string())?;
    Ok(())
}

/// La configuración de Claude Code: `$CLAUDE_CONFIG_DIR/settings.json` o `~/.claude/settings.json`.
fn claude_settings_path() -> PathBuf {
    if let Some(dir) = std::env::var_os("CLAUDE_CONFIG_DIR") {
        return PathBuf::from(dir).join("settings.json");
    }
    let home = std::env::var_os("HOME").map(PathBuf::from).unwrap_or_default();
    home.join(".claude").join("settings.json")
}

use foo_agent::install::Installed;

fn file_error(path: &Path, what: impl std::fmt::Display) -> CliError {
    CliError::Config(ConfigError::Io(io::Error::new(
        io::ErrorKind::InvalidData,
        format!("{}: {what}", path.display()),
    )))
}

/// Agrega los hooks de foo a la configuración de Claude Code (ver `foo_agent::install::install_file`).
fn install_into(path: &Path, dry_run: bool) -> Result<Installed, CliError> {
    install::install_file(path, dry_run).map_err(|e| file_error(path, e))
}

fn install_hooks(args: &[&str], json: bool) -> Result<(), CliError> {
    let mut path = None;
    let mut dry_run = false;
    let mut it = args.iter().copied();
    while let Some(arg) = it.next() {
        match arg {
            "--dry-run" => dry_run = true,
            "--settings" => {
                let value = it
                    .next()
                    .ok_or_else(|| CliError::Usage(t!("cli-option-missing-value", option = "--settings")))?;
                path = Some(PathBuf::from(value));
            }
            _ => return Err(CliError::Usage(t!("cli-unknown-option", option = arg))),
        }
    }
    let done = install_into(&path.unwrap_or_else(claude_settings_path), dry_run)?;
    let changed = !done.added.is_empty();
    // Los hooks llaman a `foo` por nombre (y terminan con `|| true`): si no está en el PATH fallan
    // sin hacer ruido, y los foodies nunca se enteran de nada.
    if !dry_run && !on_path("foo", &std::env::var("PATH").unwrap_or_default()) {
        eprintln!("{}", t!("cli-agent-not-on-path"));
    }

    if json {
        let out = serde_json::json!({
            "settings": done.path,
            "added": done.added,
            "changed": changed,
            "dry_run": done.dry_run,
            "backup": done.backup,
        });
        println!("{out}");
        return Ok(());
    }
    let events = done.added.join(", ");
    let path = done.path.display().to_string();
    match (changed, done.dry_run) {
        (false, _) => println!("{}", t!("cli-agent-hooks-already-installed", path = path)),
        (true, true) => println!("{}", t!("cli-agent-hooks-dry-run", events = events, path = path)),
        (true, false) => {
            println!("{}", t!("cli-agent-hooks-installed", path = path, events = events));
            if let Some(backup) = done.backup {
                println!("{}", t!("cli-agent-hooks-backup", path = backup.display().to_string()));
            }
        }
    }
    Ok(())
}

/// ¿Hay un ejecutable `name` en alguno de los directorios de `path_var`?
fn on_path(name: &str, path_var: &str) -> bool {
    std::env::split_paths(path_var)
        .any(|dir| std::fs::metadata(dir.join(name)).map(|m| m.is_file()).unwrap_or(false))
}

#[cfg(test)]
mod tests {
    use super::*;
    use foo_agent::Registry;
    use std::fs;

    fn session(id: &str, state: State, updated_ms: u64, pids: &[u32]) -> Session {
        Session {
            agent: "claude".into(),
            session: id.into(),
            state,
            activity: None,
            species: "robot".into(),
            parent: None,
            project: Some("foo".into()),
            since_ms: 0,
            updated_ms,
            pids: pids.to_vec(),
        }
    }

    fn window(id: u64, pid: u32, title: &str) -> Window {
        Window {
            id,
            title: Some(title.into()),
            app_id: Some("foot".into()),
            workspace_id: Some(1),
            focused: false,
            floating: false,
            pid: Some(pid),
        }
    }

    #[test]
    fn parent_pid_reads_proc_stat_even_with_odd_names() {
        assert_eq!(parent_pid("4242 (claude) S 4100 4242 4100 0 -1"), Some(4100));
        assert_eq!(parent_pid("77 (a b) (c)) R 12 77 77"), Some(12));
        assert_eq!(parent_pid("roto"), None);
        assert_eq!(parent_pid("5 (x) S"), None);
    }

    #[test]
    fn ancestors_starts_at_the_parent() {
        let pids = ancestors();
        assert_eq!(pids.first().copied(), Some(std::os::unix::process::parent_id()).filter(|p| *p > 1));
        assert!(pids.len() <= foo_agent::MAX_PIDS && !pids.contains(&1));
    }

    #[test]
    fn focus_picks_the_window_of_the_session() {
        // El hook (900) corre adentro de claude (800), en una shell (700) de la terminal (500).
        let sessions = vec![session("a", State::Building, 2, &[900, 800, 700, 500])];
        let windows = vec![window(1, 400, "firefox"), window(2, 500, "~/foo")];
        assert_eq!(pick_window(&sessions, &windows, None, Some("a")), Some(2));
        assert_eq!(pick_window(&sessions, &windows, Some("claude"), None), Some(2));
        assert_eq!(pick_window(&sessions, &windows, Some("codex"), None), None);
        assert_eq!(pick_window(&sessions, &windows, None, Some("nope")), None);
        // Sin procesos (un agente viejo que no los manda), no hay ventana.
        assert_eq!(pick_window(&[session("a", State::Building, 2, &[])], &windows, None, None), None);
    }

    #[test]
    fn focus_without_session_goes_to_the_one_that_needs_you() {
        let sessions = vec![
            session("busy", State::Building, 9, &[10]),
            session("asks", State::Waiting, 1, &[20]),
            session("gone", State::Waiting, 5, &[30]),
        ];
        let windows = vec![window(1, 10, "a"), window(2, 20, "b")];
        // `gone` espera y es la más reciente, pero su ventana ya no está: sigue con `asks`.
        assert_eq!(pick_window(&sessions, &windows, None, None), Some(2));
    }

    #[test]
    fn a_little_one_goes_to_its_parent_window() {
        let mut child = session("a/1", State::Reading, 3, &[]);
        child.parent = Some("a".into());
        let sessions = vec![session("a", State::Delegating, 2, &[800, 500]), child];
        assert_eq!(pick_window(&sessions, &[window(2, 500, "~")], None, Some("a/1")), Some(2));
    }

    #[test]
    fn one_terminal_process_with_many_windows_prefers_the_project() {
        let sessions = vec![session("a", State::Building, 2, &[800, 500])];
        let windows =
            vec![window(1, 500, "~/otra"), window(2, 500, "claude: ~/src/foo"), window(3, 500, "htop")];
        assert_eq!(pick_window(&sessions, &windows, None, None), Some(2));
        let mut no_project = sessions.clone();
        no_project[0].project = None;
        assert_eq!(pick_window(&no_project, &windows, None, None), Some(1));
    }

    #[test]
    fn hook_requests_carry_the_pids() {
        let set = Action::Set(Report::new("claude", "s", State::Building));
        assert_eq!(request_for(set, &[900, 800])["pids"], json!([900, 800]));
        let set = Action::Set(Report::new("claude", "s", State::Building));
        assert!(request_for(set, &[]).get("pids").is_none());
    }

    #[test]
    fn on_path_finds_a_binary_only_in_listed_dirs() {
        let dir = std::env::temp_dir().join(format!("foo-onpath-{}", std::process::id()));
        std::fs::create_dir_all(&dir).expect("directorio temporal");
        std::fs::write(dir.join("foo-prueba"), b"").expect("archivo");
        let listed = dir.to_string_lossy().into_owned();
        assert!(on_path("foo-prueba", &listed));
        assert!(!on_path("foo-prueba", "/nonexistent-dir"));
        assert!(!on_path("foo-otro", &listed));
        assert!(!on_path("foo-prueba", ""));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn options_are_parsed_in_any_order() {
        let o = options(&["building", "--activity", "editing", "--agent", "opencode", "--target", "main.rs"])
            .ok()
            .expect("opciones válidas");
        assert_eq!(o.positional, ["building"]);
        assert_eq!((o.agent, o.session), (Some("opencode"), None));
        assert_eq!((o.activity, o.target), (Some("editing"), Some("main.rs")));
        assert!(options(&["building", "--target"]).is_err(), "falta el valor");
        assert!(options(&["building", "--nope", "x"]).is_err(), "opción desconocida");
    }

    #[test]
    fn usage_errors() {
        assert!(matches!(command(&["agent"], false), Some(Err(CliError::Usage(_)))));
        assert!(matches!(command(&["agent", "set"], false), Some(Err(CliError::Usage(_)))));
        assert!(matches!(command(&["agent", "set", "a", "b"], false), Some(Err(CliError::Usage(_)))));
        // Un estado inventado es un error de uso, no del daemon.
        assert!(matches!(command(&["agent", "set", "bailando"], false), Some(Err(CliError::Usage(_)))));
        assert!(matches!(
            command(&["agent", "clear", "--target", "x"], false),
            Some(Err(CliError::Usage(_)))
        ));
        // Una actividad va con su objetivo, y tiene que existir.
        let half = command(&["agent", "set", "building", "--activity", "editing"], false);
        assert!(matches!(half, Some(Err(CliError::Usage(_)))));
        let bad = command(&["agent", "set", "building", "--activity", "dancing", "--target", "x"], false);
        assert!(matches!(bad, Some(Err(CliError::Usage(_)))));
        // Los hooks nunca fallan, ni mal escritos: un 2 haría que Claude Code bloquee la acción.
        for words in [&["agent", "hook", "otro"][..], &["agent", "hook"], &["agent", "hook", "claude", "x"]] {
            assert!(matches!(command(words, false), Some(Ok(()))), "{words:?}");
        }
        assert!(command(&["status"], false).is_none());
    }

    #[test]
    fn human_output() {
        foo_i18n::set_language("es");
        let mut r = Registry::new();
        assert_eq!(human(&r.status(0)), "Esperando\n");
        let edit = foo_agent::Activity::new(ActivityKind::Editing, "main.rs");
        r.set(Report::new("claude", "a", State::Building).activity(edit), 2).unwrap();
        r.set(Report::new("opencode", "b", State::Thinking), 1).unwrap();
        r.set(Report::new("claude", "a/x", State::Reading).parent(Some("a".into())), 3).unwrap();
        assert_eq!(
            human(&r.status(4)),
            "Construyendo  claude  Editando main.rs\n    Gato  claude/a/x  Leyendo\n  Robotín  claude/a  Construyendo  Editando main.rs\n  Gota  opencode/b  Pensando\n"
                .replace("Gato", "Michi")
        );
    }
    fn temp(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("foo-install-hooks-{}-{name}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).expect("carpeta temporal");
        dir.join("settings.json")
    }

    fn read(path: &Path) -> Value {
        serde_json::from_str(&fs::read_to_string(path).expect("archivo")).expect("JSON")
    }

    #[test]
    fn install_creates_the_file_and_is_idempotent() {
        let path = temp("create");
        let first = install_into(&path, false).ok().expect("instalar");
        assert_eq!(first.added.len(), install::EVENTS.len());
        assert!(first.backup.is_none(), "no había nada que copiar");
        let written = fs::read_to_string(&path).expect("archivo");
        assert!(written.ends_with('\n'));

        let second = install_into(&path, false).ok().expect("instalar de nuevo");
        assert!(second.added.is_empty());
        assert_eq!(fs::read_to_string(&path).expect("archivo"), written, "no se reescribe");
    }

    #[test]
    fn install_keeps_the_rest_and_backs_up_once() {
        let path = temp("backup");
        let original =
            r#"{"model":"opus","hooks":{"Stop":[{"hooks":[{"type":"command","command":"otro"}]}]}}"#;
        fs::write(&path, original).expect("escribir");

        let done = install_into(&path, false).ok().expect("instalar");
        let backup = done.backup.expect("copia del original");
        assert_eq!(fs::read_to_string(&backup).expect("copia"), original);
        let settings = read(&path);
        assert_eq!(settings["model"], "opus");
        assert_eq!(settings["hooks"]["Stop"][0]["hooks"][0]["command"], "otro");
        assert_eq!(settings["hooks"]["Stop"].as_array().map(Vec::len), Some(2));

        // Una segunda corrida no cambia nada ni pisa la copia.
        let again = install_into(&path, false).ok().expect("instalar de nuevo");
        assert!(again.added.is_empty() && again.backup.is_none());
        assert_eq!(fs::read_to_string(&backup).expect("copia"), original);
    }

    #[test]
    fn dry_run_writes_nothing() {
        let path = temp("dry");
        let done = install_into(&path, true).ok().expect("simular");
        assert_eq!(done.added.len(), install::EVENTS.len());
        assert!(!path.exists());

        fs::write(&path, "{}").expect("escribir");
        install_into(&path, true).ok().expect("simular");
        assert_eq!(fs::read_to_string(&path).expect("archivo"), "{}");
        assert!(!path.with_file_name("settings.json.foo-backup").exists());
    }

    #[test]
    fn invalid_settings_are_left_alone() {
        let path = temp("invalid");
        for bad in ["{ no es json", "[]", r#"{"hooks":{"Stop":"x"}}"#] {
            fs::write(&path, bad).expect("escribir");
            assert!(install_into(&path, false).is_err(), "{bad}");
            assert_eq!(fs::read_to_string(&path).expect("archivo"), bad, "no se toca");
        }
        // Un archivo vacío se trata como `{}`.
        fs::write(&path, "  \n").expect("escribir");
        assert!(install_into(&path, false).is_ok());
    }

    #[test]
    fn install_hooks_usage() {
        assert!(matches!(
            command(&["agent", "install-hooks", "--nope"], false),
            Some(Err(CliError::Usage(_)))
        ));
        assert!(matches!(
            command(&["agent", "install-hooks", "--settings"], false),
            Some(Err(CliError::Usage(_)))
        ));
    }
}
