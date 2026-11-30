//! Traduce lo que mandan los hooks de un agente a acciones sobre el [`Registry`](crate::Registry).
//!
//! Claude Code llama al comando del hook con un JSON por la entrada estándar (`hook_event_name`,
//! `session_id`, `cwd`, `tool_name`, `tool_input`, `agent_id`…; campos cotejados con
//! code.claude.com/docs/en/hooks). Acá se lo pasa a estados de los foodies. El mapeo vive en Rust y
//! no en el `settings.json` del agente para poder probarlo y para que cambiarlo no obligue a tocar
//! la configuración de nadie.
//!
//! **Privacidad:** de lo que trae el hook solo se usa el nombre de la herramienta, el nombre del
//! archivo (sin carpetas), el programa que corre Bash (la primera palabra, sin argumentos), el
//! dominio de una página y el tipo de subagente. Nunca el texto del pedido, el comando entero ni lo
//! que se busca: pueden tener datos privados y la barra los mostraría.
//!
//! **Subagentes (crías):** `SubagentStart` crea la sesión `<sesión>/<agent_id>` con `parent` y
//! `SubagentStop` la borra. Las herramientas que usa un subagente traen `agent_id` y mueven a su
//! cría, no a su agente.

use foo_i18n::t;
use serde_json::Value;

use crate::{clean_text, Activity, ActivityKind, Error, Report, Result, State};

/// Nombre con el que Claude Code figura en las sesiones.
pub const CLAUDE: &str = "claude";

/// Qué hacer con el registro después de un hook.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Action {
    Set(Report),
    Clear { agent: String, session: String },
}

/// Traduce el JSON de un hook de Claude Code. Una lista vacía si el evento no cambia nada.
pub fn claude(input: &str) -> Result<Vec<Action>> {
    let event: Value = serde_json::from_str(input)
        .map_err(|e| Error::Invalid(t!("agent-hook-invalid-json", reason = e.to_string())))?;
    let text = |key: &str| event.get(key).and_then(Value::as_str).filter(|s| !s.trim().is_empty());

    let name = text("hook_event_name")
        .ok_or_else(|| Error::Invalid(t!("agent-hook-missing-field", field = "hook_event_name")))?;
    let session = text("session_id").unwrap_or("default").to_string();
    let project = text("cwd").and_then(base_name).and_then(clean_text);
    let agent_id = text("agent_id");
    // La sesión que se mueve: la del subagente si el evento viene de uno, si no la principal.
    let who = match agent_id {
        Some(id) => child_id(&session, id),
        None => session.clone(),
    };
    let parent = agent_id.map(|_| session.clone());

    let report = |state: State, activity: Option<Activity>| {
        Action::Set(
            Report::new(CLAUDE, &who, state)
                .activity(activity)
                .parent(parent.clone())
                .project(project.clone()),
        )
    };

    let actions = match name {
        "SessionStart" => vec![report(State::Hello, None)],
        "UserPromptSubmit" => vec![report(State::Thinking, None)],
        "PreToolUse" => {
            let tool = text("tool_name").unwrap_or("");
            let (state, activity) = tool_state(tool, event.get("tool_input"));
            vec![report(state, activity)]
        }
        // Entre una herramienta y la siguiente el agente está pensando.
        "PostToolUse" => vec![report(State::Thinking, None)],
        "PostToolUseFailure" => {
            let activity = text("tool_name").and_then(|t| Activity::new(ActivityKind::Failed, t));
            vec![report(State::Error, activity)]
        }
        "PermissionRequest" => {
            let activity = text("tool_name").and_then(|t| Activity::new(ActivityKind::Permission, t));
            vec![report(State::Waiting, activity)]
        }
        "Notification" => match notification_state(&event) {
            Some(state) => vec![report(state, None)],
            None => vec![],
        },
        // Nace una cría: el agente queda delegando y la cría, pensando.
        "SubagentStart" => match agent_id {
            Some(id) => {
                let kind = text("agent_type").unwrap_or("subagent");
                vec![
                    Action::Set(
                        Report::new(CLAUDE, &session, State::Delegating)
                            .activity(Activity::new(ActivityKind::Delegating, kind))
                            .project(project.clone()),
                    ),
                    Action::Set(
                        Report::new(CLAUDE, &child_id(&session, id), State::Thinking)
                            .parent(Some(session.clone()))
                            .project(project.clone()),
                    ),
                ]
            }
            None => vec![],
        },
        "SubagentStop" => match agent_id {
            Some(id) => vec![
                Action::Clear { agent: CLAUDE.into(), session: child_id(&session, id) },
                Action::Set(Report::new(CLAUDE, &session, State::Thinking).project(project.clone())),
            ],
            None => vec![],
        },
        "Stop" => vec![report(State::Done, None)],
        // El turno terminó por un error de la API (límite de uso, autenticación, servidor...).
        "StopFailure" => vec![report(State::Error, None)],
        "SessionEnd" => vec![Action::Clear { agent: CLAUDE.into(), session }],
        _ => vec![],
    };
    Ok(actions)
}

/// La sesión de una cría: la de su agente más el id del subagente.
pub fn child_id(session: &str, agent_id: &str) -> String {
    format!("{session}/{agent_id}")
}

fn base_name(path: &str) -> Option<&str> {
    path.trim_end_matches('/').rsplit('/').next().filter(|n| !n.is_empty())
}

/// El estado de una herramienta y qué está tocando.
fn tool_state(tool: &str, input: Option<&Value>) -> (State, Option<Activity>) {
    let field = |key: &str| input.and_then(|i| i.get(key)).and_then(Value::as_str);
    let file = field("file_path").or_else(|| field("notebook_path")).and_then(base_name);
    let act = |kind: ActivityKind, target: Option<&str>| target.and_then(|t| Activity::new(kind, t));
    match tool {
        "Read" | "NotebookRead" => (State::Reading, act(ActivityKind::Reading, file)),
        "Grep" | "Glob" | "LS" | "ListMcpResourcesTool" | "ReadMcpResourceTool" => {
            (State::Reading, act(ActivityKind::Searching, field("path").and_then(base_name)))
        }
        "Edit" | "Write" | "MultiEdit" | "NotebookEdit" => {
            (State::Building, act(ActivityKind::Editing, file))
        }
        "Bash" => (State::Running, act(ActivityKind::Running, field("command").and_then(program))),
        "BashOutput" | "KillShell" | "KillBash" => (State::Running, None),
        "WebSearch" => (State::Browsing, None),
        "WebFetch" => (State::Browsing, act(ActivityKind::Browsing, field("url").and_then(host))),
        "Agent" | "Task" => (State::Delegating, act(ActivityKind::Delegating, field("subagent_type"))),
        _ => match tool.strip_prefix("mcp__").and_then(|rest| rest.split("__").next()) {
            Some(server) => (State::Running, act(ActivityKind::Running, Some(server))),
            None => (State::Thinking, None),
        },
    }
}

/// El programa de un comando de Bash: la primera palabra que no es una variable, sin carpeta. Nada
/// del resto (argumentos, tuberías) llega a la barra.
fn program(command: &str) -> Option<&str> {
    let word = command.split_whitespace().find(|w| !w.contains('=') && *w != "sudo" && *w != "env")?;
    let name = base_name(word)?;
    name.chars().all(|c| c.is_ascii_alphanumeric() || "._+-".contains(c)).then_some(name)
}

/// El dominio de una dirección web (`https://wiki.archlinux.org/x` → `wiki.archlinux.org`).
fn host(url: &str) -> Option<&str> {
    let rest = url.split_once("://").map_or(url, |(_, r)| r);
    let host = rest.split(['/', '?', '#']).next()?;
    let host = host.rsplit('@').next()?.split(':').next()?;
    (!host.is_empty()).then_some(host)
}

/// Claude manda `Notification` por varios motivos: necesita permiso o una respuesta, o lleva un rato
/// esperando. Las versiones viejas no traen `notification_type`: se mira el mensaje.
fn notification_state(event: &Value) -> Option<State> {
    let kind = event.get("notification_type").and_then(Value::as_str).unwrap_or("");
    let message = event.get("message").and_then(Value::as_str).unwrap_or("").to_lowercase();
    match kind {
        "permission_prompt" | "elicitation_dialog" | "elicitation_url_dialog" | "agent_needs_input" => {
            Some(State::Waiting)
        }
        "idle_prompt" => Some(State::Idle),
        "" if message.contains("permission") => Some(State::Waiting),
        "" if message.contains("waiting for your input") => Some(State::Idle),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn set(state: State, activity: Option<(ActivityKind, &str)>) -> Vec<Action> {
        vec![Action::Set(
            Report::new("claude", "abc123", state)
                .activity(activity.and_then(|(k, t)| Activity::new(k, t)))
                .project(Some("proyecto".into())),
        )]
    }

    fn event(name: &str, extra: &str) -> String {
        format!(
            r#"{{"session_id":"abc123","transcript_path":"/home/u/.claude/projects/p/abc123.jsonl","cwd":"/home/u/proyecto","permission_mode":"default","hook_event_name":"{name}"{extra}}}"#
        )
    }

    fn pre(tool: &str, input: &str) -> Vec<Action> {
        claude(&event(
            "PreToolUse",
            &format!(r#","tool_name":"{tool}","tool_input":{input},"tool_use_id":"toolu_1""#),
        ))
        .unwrap()
    }

    #[test]
    fn a_turn_goes_through_hello_thinking_tools_and_done() {
        assert_eq!(
            claude(&event("SessionStart", r#","source":"startup""#)).unwrap(),
            set(State::Hello, None)
        );
        assert_eq!(
            claude(&event("UserPromptSubmit", r#","prompt":"borrá todo""#)).unwrap(),
            set(State::Thinking, None)
        );
        assert_eq!(
            claude(&event("PostToolUse", r#","tool_name":"Edit""#)).unwrap(),
            set(State::Thinking, None)
        );
        assert_eq!(claude(&event("Stop", r#","stop_hook_active":false"#)).unwrap(), set(State::Done, None));
    }

    #[test]
    fn tools_map_to_states_and_activities() {
        use ActivityKind::*;
        assert_eq!(
            pre("Read", r#"{"file_path":"/home/u/p/src/main.rs"}"#),
            set(State::Reading, Some((Reading, "main.rs")))
        );
        assert_eq!(
            pre("Grep", r#"{"pattern":"secreto","path":"/home/u/p/src"}"#),
            set(State::Reading, Some((Searching, "src")))
        );
        assert_eq!(pre("Glob", r#"{"pattern":"**/*.rs"}"#), set(State::Reading, None));
        assert_eq!(
            pre("Edit", r#"{"file_path":"/home/u/p/src/lib.rs","old_string":"a","new_string":"b"}"#),
            set(State::Building, Some((Editing, "lib.rs")))
        );
        assert_eq!(
            pre("NotebookEdit", r#"{"notebook_path":"/home/u/p/a.ipynb"}"#),
            set(State::Building, Some((Editing, "a.ipynb")))
        );
        assert_eq!(
            pre("Bash", r#"{"command":"cargo test --workspace","description":"tests"}"#),
            set(State::Running, Some((Running, "cargo")))
        );
        assert_eq!(pre("WebSearch", r#"{"query":"algo privado"}"#), set(State::Browsing, None));
        assert_eq!(
            pre("WebFetch", r#"{"url":"https://user:pw@wiki.archlinux.org:443/title/Niri?x=1"}"#),
            set(State::Browsing, Some((Browsing, "wiki.archlinux.org")))
        );
        assert_eq!(
            pre("Agent", r#"{"subagent_type":"Explore","description":"x","prompt":"y"}"#),
            set(State::Delegating, Some((Delegating, "Explore")))
        );
        assert_eq!(pre("mcp__engram__mem_save", "{}"), set(State::Running, Some((Running, "engram"))));
        assert_eq!(pre("TodoWrite", r#"{"todos":[]}"#), set(State::Thinking, None));
    }

    #[test]
    fn the_command_the_prompt_and_the_query_never_reach_the_bar() {
        let all = |actions: Vec<Action>| format!("{actions:?}");
        let bash = all(pre("Bash", r#"{"command":"curl -H 'Authorization: Bearer s3cr3t' https://x"}"#));
        assert!(
            bash.contains("curl") && !bash.contains("s3cr3t") && !bash.contains("Authorization"),
            "{bash}"
        );
        assert!(!all(pre("Bash", r#"{"command":"TOKEN=s3cr3t ./deploy.sh"}"#)).contains("s3cr3t"));
        assert!(
            !all(pre("Bash", r#"{"command":"$(cat secret)"}"#)).contains("secret"),
            "algo raro no se muestra"
        );
        assert!(!all(claude(&event("UserPromptSubmit", r#","prompt":"mi clave es s3cr3t""#)).unwrap())
            .contains("s3cr3t"));
        assert!(!all(pre("Grep", r#"{"pattern":"s3cr3t"}"#)).contains("s3cr3t"));
        assert!(!all(pre("WebSearch", r#"{"query":"s3cr3t"}"#)).contains("s3cr3t"));
    }

    #[test]
    fn a_subagent_is_born_works_and_leaves_as_a_child() {
        let start = claude(&event("SubagentStart", r#","agent_id":"ag7","agent_type":"Explore""#)).unwrap();
        assert_eq!(
            start,
            vec![
                Action::Set(
                    Report::new("claude", "abc123", State::Delegating)
                        .activity(Activity::new(ActivityKind::Delegating, "Explore"))
                        .project(Some("proyecto".into()))
                ),
                Action::Set(
                    Report::new("claude", "abc123/ag7", State::Thinking)
                        .parent(Some("abc123".into()))
                        .project(Some("proyecto".into()))
                ),
            ]
        );
        // Lo que hace el subagente mueve a la cría, no al agente.
        let read = claude(&event(
            "PreToolUse",
            r#","agent_id":"ag7","agent_type":"Explore","tool_name":"Read","tool_input":{"file_path":"/p/a.rs"}"#,
        ))
        .unwrap();
        assert_eq!(
            read,
            vec![Action::Set(
                Report::new("claude", "abc123/ag7", State::Reading)
                    .activity(Activity::new(ActivityKind::Reading, "a.rs"))
                    .parent(Some("abc123".into()))
                    .project(Some("proyecto".into()))
            )]
        );
        let stop = claude(&event("SubagentStop", r#","agent_id":"ag7","agent_type":"Explore""#)).unwrap();
        assert_eq!(stop[0], Action::Clear { agent: "claude".into(), session: "abc123/ag7".into() });
        assert!(matches!(&stop[1], Action::Set(r) if r.session == "abc123" && r.state == State::Thinking));
    }

    #[test]
    fn notifications_and_permissions() {
        let n = |extra: &str| claude(&event("Notification", extra)).unwrap();
        assert_eq!(
            n(
                r#","message":"Claude needs your permission to use Bash","notification_type":"permission_prompt""#
            ),
            set(State::Waiting, None)
        );
        assert_eq!(n(r#","message":"Claude needs your permission to use Edit""#), set(State::Waiting, None));
        assert_eq!(
            n(r#","message":"Claude is waiting for your input","notification_type":"idle_prompt""#),
            set(State::Idle, None)
        );
        assert_eq!(n(r#","message":"x","notification_type":"agent_needs_input""#), set(State::Waiting, None));
        assert_eq!(n(r#","message":"x","notification_type":"auth_success""#), vec![]);
        assert_eq!(n(r#","message":"needs permission","notification_type":"plugin_notification""#), vec![]);
        assert_eq!(
            claude(&event("PermissionRequest", r#","tool_name":"Bash","tool_input":{"command":"rm -rf x"}"#))
                .unwrap(),
            set(State::Waiting, Some((ActivityKind::Permission, "Bash")))
        );
    }

    #[test]
    fn failures_are_errors() {
        assert_eq!(
            claude(&event("StopFailure", r#","error":"rate_limit""#)).unwrap(),
            set(State::Error, None)
        );
        assert_eq!(
            claude(&event("PostToolUseFailure", r#","tool_name":"WebFetch","error":"timeout""#)).unwrap(),
            set(State::Error, Some((ActivityKind::Failed, "WebFetch")))
        );
    }

    #[test]
    fn session_end_clears_the_session() {
        assert_eq!(
            claude(&event("SessionEnd", r#","reason":"exit""#)).unwrap(),
            vec![Action::Clear { agent: "claude".into(), session: "abc123".into() }]
        );
    }

    #[test]
    fn events_that_change_nothing() {
        assert_eq!(claude(&event("SubagentStop", "")).unwrap(), vec![]);
        assert_eq!(claude(&event("PreCompact", "")).unwrap(), vec![]);
        assert_eq!(claude(&event("EventoDelFuturo", "")).unwrap(), vec![]);
    }

    #[test]
    fn missing_session_and_cwd_have_defaults() {
        assert_eq!(
            claude(r#"{"hook_event_name":"UserPromptSubmit"}"#).unwrap(),
            vec![Action::Set(Report::new("claude", "default", State::Thinking))]
        );
    }

    #[test]
    fn garbage_is_an_error() {
        assert!(claude("no es json").is_err());
        assert!(claude("{}").is_err());
        assert!(claude(r#"{"hook_event_name":5}"#).is_err());
    }
}
