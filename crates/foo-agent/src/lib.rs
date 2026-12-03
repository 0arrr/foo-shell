//! Estado de los agentes de IA (Claude Code, Codex, OpenCode, Gemini CLI…) para foo: lo que muestran
//! los foodies (ADR 0006).
//!
//! Cada sesión de un agente reporta en qué anda (`thinking`, `building`…) y qué está tocando
//! (`activity`), y foo la muestra con su foodie: el primer agente trae a Robotín y los siguientes,
//! otra especie. Los subagentes son sesiones con `parent` (las crías). No hay inferencia: el estado lo
//! dicen los hooks de cada agente (ver [`hook`]).
//!
//! Este crate no hace entrada/salida ni mira el reloj: lo usan `food` (que guarda el [`Registry`]) y
//! `foo` (que traduce los hooks), y se prueba entero sin procesos.

use std::fmt;
use std::str::FromStr;

use foo_i18n::t;
use serde::{Deserialize, Serialize};

pub mod connect;
pub mod hook;
pub mod install;
pub mod skills;

/// Largo máximo de `activity.target` y del proyecto, en caracteres.
pub const TARGET_MAX: usize = 60;
/// Largo máximo del nombre del agente y del id de sesión, en caracteres.
pub const NAME_MAX: usize = 96;
/// Sesiones que se recuerdan a la vez; si llega otra, se descarta la más vieja.
pub const MAX_SESSIONS: usize = 32;
/// Cuántos procesos «padre» se guardan de cada sesión (alcanza de sobra para hook → agente → shell →
/// terminal, incluso con un multiplexor en el medio).
pub const MAX_PIDS: usize = 16;
/// Cuánto sin novedades hasta descartar una sesión (milisegundos). Cubre al agente que se
/// mata sin avisar: sin esto, su último estado quedaría para siempre.
pub const SESSION_TTL_MS: u64 = 10 * 60 * 1000;
/// Cuánto quieto (`idle` o `done`) hasta que el foodie se duerme (milisegundos).
pub const SLEEP_AFTER_MS: u64 = 5 * 60 * 1000;

/// Las especies de foodies, en el orden en que llegan: el primer agente trae a Robotín.
pub const SPECIES: [&str; 8] = ["robot", "drop", "cat", "owl", "ghost", "bunny", "octopus", "mushroom"];

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Error {
    /// Un argumento no es válido (estado desconocido, nombre vacío...).
    Invalid(String),
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::Invalid(msg) => write!(f, "{msg}"),
        }
    }
}

impl std::error::Error for Error {}

pub type Result<T> = std::result::Result<T, Error>;

/// Lo que está haciendo un agente: los 13 estados de los foodies. Se serializa en minúsculas.
///
/// `sleeping` lo calcula [`Registry::status`] cuando un agente quieto pasa [`SLEEP_AFTER_MS`] sin
/// novedades, pero también se puede mandar. La UI trata los estados que no conoce como `thinking`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum State {
    /// Recién empezó la sesión.
    Hello,
    /// Entre turnos, esperando un mensaje.
    #[default]
    Idle,
    Sleeping,
    Thinking,
    /// Lee o busca en archivos.
    Reading,
    /// Edita o escribe archivos.
    Building,
    /// Corre comandos o herramientas (Bash, MCP).
    Running,
    /// Busca o lee en la web.
    Browsing,
    /// Lanzó un subagente.
    Delegating,
    /// Necesita a la persona (un permiso, una pregunta).
    Waiting,
    /// Terminó el turno.
    Done,
    Error,
    /// La sesión se está cerrando.
    Bye,
}

impl State {
    pub const ALL: [State; 13] = [
        State::Hello,
        State::Idle,
        State::Sleeping,
        State::Thinking,
        State::Reading,
        State::Building,
        State::Running,
        State::Browsing,
        State::Delegating,
        State::Waiting,
        State::Done,
        State::Error,
        State::Bye,
    ];

    pub fn as_str(self) -> &'static str {
        match self {
            State::Hello => "hello",
            State::Idle => "idle",
            State::Sleeping => "sleeping",
            State::Thinking => "thinking",
            State::Reading => "reading",
            State::Building => "building",
            State::Running => "running",
            State::Browsing => "browsing",
            State::Delegating => "delegating",
            State::Waiting => "waiting",
            State::Done => "done",
            State::Error => "error",
            State::Bye => "bye",
        }
    }

    /// Qué tan importante es mostrar este estado cuando hay varias sesiones. Lo que pide atención
    /// de la persona (`waiting`, `error`) le gana a lo que está trabajando.
    pub fn priority(self) -> u8 {
        match self {
            State::Waiting => 12,
            State::Error => 11,
            State::Running => 10,
            State::Building => 9,
            State::Browsing => 8,
            State::Reading => 7,
            State::Delegating => 6,
            State::Thinking => 5,
            State::Hello => 4,
            State::Done => 3,
            State::Idle => 2,
            State::Sleeping => 1,
            State::Bye => 0,
        }
    }

    /// Si el agente está quieto (y con el tiempo se duerme).
    pub fn is_resting(self) -> bool {
        matches!(self, State::Idle | State::Done)
    }
}

impl fmt::Display for State {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl FromStr for State {
    type Err = Error;

    fn from_str(s: &str) -> Result<Self> {
        State::ALL.into_iter().find(|state| state.as_str() == s).ok_or_else(|| {
            let valid: Vec<&str> = State::ALL.iter().map(|s| s.as_str()).collect();
            Error::Invalid(t!("agent-state-unknown", state = s, valid = valid.join(", ")))
        })
    }
}

/// Qué está tocando: la UI lo traduce (`foodie-detail-<kind>`), así que va como dato y no como texto.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ActivityKind {
    Editing,
    Reading,
    Searching,
    Running,
    Browsing,
    Delegating,
    Permission,
    Failed,
}

impl ActivityKind {
    pub const ALL: [ActivityKind; 8] = [
        ActivityKind::Editing,
        ActivityKind::Reading,
        ActivityKind::Searching,
        ActivityKind::Running,
        ActivityKind::Browsing,
        ActivityKind::Delegating,
        ActivityKind::Permission,
        ActivityKind::Failed,
    ];

    pub fn as_str(self) -> &'static str {
        match self {
            ActivityKind::Editing => "editing",
            ActivityKind::Reading => "reading",
            ActivityKind::Searching => "searching",
            ActivityKind::Running => "running",
            ActivityKind::Browsing => "browsing",
            ActivityKind::Delegating => "delegating",
            ActivityKind::Permission => "permission",
            ActivityKind::Failed => "failed",
        }
    }
}

impl FromStr for ActivityKind {
    type Err = Error;

    fn from_str(s: &str) -> Result<Self> {
        ActivityKind::ALL.into_iter().find(|k| k.as_str() == s).ok_or_else(|| {
            let valid: Vec<&str> = ActivityKind::ALL.iter().map(|k| k.as_str()).collect();
            Error::Invalid(t!("agent-activity-unknown", kind = s, valid = valid.join(", ")))
        })
    }
}

/// La actividad: el tipo y sobre qué (un archivo sin carpetas, un programa, un dominio, una herramienta).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Activity {
    pub kind: ActivityKind,
    pub target: String,
}

impl Activity {
    /// `None` si `target` queda vacío después de limpiarlo.
    pub fn new(kind: ActivityKind, target: &str) -> Option<Activity> {
        clean_text(target).map(|target| Activity { kind, target })
    }
}

/// Un agente trabajando en una sesión.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Session {
    pub agent: String,
    pub session: String,
    pub state: State,
    pub activity: Option<Activity>,
    /// La especie de su foodie (ver [`SPECIES`]); no cambia mientras viva la sesión.
    pub species: String,
    /// La sesión que lo lanzó, si es un subagente (una cría).
    pub parent: Option<String>,
    /// La carpeta en la que trabaja (solo el nombre).
    pub project: Option<String>,
    /// Desde cuándo está en este estado, en milisegundos desde la época Unix.
    pub since_ms: u64,
    /// Última novedad, en milisegundos desde la época Unix.
    pub updated_ms: u64,
    /// Los procesos de los que viene el agente, del más cercano al más lejano (el que corrió el hook,
    /// el agente, la shell, la terminal…). Con esto `foo agent focus` encuentra su ventana: la que
    /// tiene alguno de estos `pid`. Vacío si el agente no lo mandó.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub pids: Vec<u32>,
}

/// Lo que manda un agente (un hook o `foo agent set`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Report {
    pub agent: String,
    pub session: String,
    pub state: State,
    pub activity: Option<Activity>,
    /// Solo se aplica si viene: un reporte sin `parent` no le saca el padre a una cría.
    pub parent: Option<String>,
    pub project: Option<String>,
    /// Solo se aplica si viene (no vacío), como `parent`.
    pub pids: Vec<u32>,
}

impl Report {
    pub fn new(agent: &str, session: &str, state: State) -> Report {
        Report {
            agent: agent.to_string(),
            session: session.to_string(),
            state,
            activity: None,
            parent: None,
            project: None,
            pids: Vec::new(),
        }
    }

    pub fn activity(mut self, activity: Option<Activity>) -> Report {
        self.activity = activity;
        self
    }

    pub fn parent(mut self, parent: Option<String>) -> Report {
        self.parent = parent;
        self
    }

    pub fn project(mut self, project: Option<String>) -> Report {
        self.project = project;
        self
    }

    /// Como mucho [`MAX_PIDS`]; los `0` se descartan.
    pub fn pids(mut self, pids: Vec<u32>) -> Report {
        self.pids = pids.into_iter().filter(|p| *p > 0).take(MAX_PIDS).collect();
        self
    }
}

/// Estado global más el detalle de cada sesión. Es lo que devuelven `foo agent status --json` y
/// `{"request":"agent"}`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Status {
    /// El estado de mayor prioridad entre las sesiones (`idle` si no hay ninguna).
    pub state: State,
    /// El agente de esa sesión.
    pub agent: Option<String>,
    pub activity: Option<Activity>,
    /// Más reciente primero.
    pub sessions: Vec<Session>,
}

/// Lo que la UI tiene que ver de una sesión (todo menos las horas). Sirve para no avisar de un `set`
/// que repite lo que ya se sabía.
type Fingerprint =
    (Vec<(String, String, State, Option<Activity>, Option<String>, Option<String>)>, Option<String>);

/// Las sesiones conocidas.
#[derive(Debug, Clone, Default)]
pub struct Registry {
    sessions: Vec<Session>,
}

impl Registry {
    pub fn new() -> Self {
        Self::default()
    }

    /// Registra o actualiza una sesión. Devuelve `true` si cambió algo que la UI tenga que ver;
    /// repetir el mismo estado solo renueva la hora y devuelve `false`.
    pub fn set(&mut self, report: Report, now_ms: u64) -> Result<bool> {
        let agent = clean_name("agent", &report.agent)?;
        let session = clean_name("session", &report.session)?;
        let parent = match report.parent.as_deref() {
            Some(p) => Some(clean_name("parent", p)?),
            None => None,
        };
        let project = report.project.as_deref().and_then(clean_text);
        let before = self.fingerprint();

        match self.sessions.iter_mut().find(|s| s.agent == agent && s.session == session) {
            Some(existing) => {
                if existing.state != report.state {
                    existing.since_ms = now_ms;
                }
                existing.state = report.state;
                existing.activity = report.activity;
                if parent.is_some() {
                    existing.parent = parent;
                }
                if project.is_some() {
                    existing.project = project;
                }
                if !report.pids.is_empty() {
                    existing.pids = report.pids;
                }
                existing.updated_ms = now_ms;
            }
            None => {
                let species = self.free_species();
                // Una cría sin proyecto propio hereda el de su agente.
                let project = project.or_else(|| {
                    parent.as_ref().and_then(|p| {
                        self.sessions
                            .iter()
                            .find(|s| s.agent == agent && &s.session == p)
                            .and_then(|s| s.project.clone())
                    })
                });
                self.sessions.push(Session {
                    agent,
                    session,
                    state: report.state,
                    activity: report.activity,
                    species,
                    parent,
                    project,
                    since_ms: now_ms,
                    updated_ms: now_ms,
                    pids: report.pids,
                });
                if self.sessions.len() > MAX_SESSIONS {
                    if let Some(oldest) =
                        self.sessions.iter().enumerate().min_by_key(|(_, s)| s.updated_ms).map(|(i, _)| i)
                    {
                        self.sessions.remove(oldest);
                    }
                }
            }
        }
        Ok(before != self.fingerprint())
    }

    /// La primera especie que no tiene ninguna sesión viva (Robotín para la primera).
    fn free_species(&self) -> String {
        SPECIES
            .iter()
            .find(|sp| !self.sessions.iter().any(|s| s.species == **sp))
            .unwrap_or(&SPECIES[self.sessions.len() % SPECIES.len()])
            .to_string()
    }

    /// Borra las sesiones que coinciden (`None` coincide con todas) y sus crías. Devuelve `true` si
    /// borró alguna.
    pub fn clear(&mut self, agent: Option<&str>, session: Option<&str>) -> bool {
        let before = self.sessions.len();
        let matches =
            |s: &Session| agent.map_or(true, |a| a == s.agent) && session.map_or(true, |x| x == s.session);
        let gone: Vec<(String, String)> = self
            .sessions
            .iter()
            .filter(|s| matches(s))
            .map(|s| (s.agent.clone(), s.session.clone()))
            .collect();
        self.sessions.retain(|s| {
            !matches(s)
                && !gone.iter().any(|(a, id)| *a == s.agent && s.parent.as_deref() == Some(id.as_str()))
        });
        before != self.sessions.len()
    }

    /// Descarta las sesiones que no dieron señales en `ttl_ms`. Devuelve `true` si descartó alguna.
    pub fn expire(&mut self, now_ms: u64, ttl_ms: u64) -> bool {
        let before = self.sessions.len();
        self.sessions.retain(|s| now_ms.saturating_sub(s.updated_ms) <= ttl_ms);
        before != self.sessions.len()
    }

    /// Si alguna sesión quieta se durmió o se va a dormir (para que `food` avise a la UI a tiempo).
    pub fn next_sleep_ms(&self, now_ms: u64) -> Option<u64> {
        self.sessions
            .iter()
            .filter(|s| s.state.is_resting())
            .map(|s| s.since_ms + SLEEP_AFTER_MS)
            .filter(|at| *at > now_ms)
            .min()
    }

    /// El estado de todo a la hora `now_ms`: los quietos de hace más de [`SLEEP_AFTER_MS`] duermen.
    pub fn status(&self, now_ms: u64) -> Status {
        let mut sessions: Vec<Session> = self
            .sessions
            .iter()
            .cloned()
            .map(|mut s| {
                if s.state.is_resting() && now_ms.saturating_sub(s.since_ms) >= SLEEP_AFTER_MS {
                    s.state = State::Sleeping;
                }
                s
            })
            .collect();
        // A igual prioridad gana la más reciente.
        let top = sessions.iter().max_by_key(|s| (s.state.priority(), s.updated_ms)).cloned();
        sessions.sort_by_key(|s| std::cmp::Reverse(s.updated_ms));
        Status {
            state: top.as_ref().map(|s| s.state).unwrap_or_default(),
            agent: top.as_ref().map(|s| s.agent.clone()),
            activity: top.and_then(|s| s.activity),
            sessions,
        }
    }

    fn fingerprint(&self) -> Fingerprint {
        let top = self.sessions.iter().max_by_key(|s| (s.state.priority(), s.updated_ms));
        let sessions = self
            .sessions
            .iter()
            .map(|s| {
                (
                    s.agent.clone(),
                    s.session.clone(),
                    s.state,
                    s.activity.clone(),
                    s.parent.clone(),
                    s.project.clone(),
                )
            })
            .collect();
        (sessions, top.map(|s| s.agent.clone()))
    }
}

/// Un nombre (agente o sesión) sin espacios en los bordes, ni vacío, ni largo, ni con
/// caracteres de control.
pub fn clean_name(what: &str, raw: &str) -> Result<String> {
    let name = raw.trim();
    if name.is_empty() {
        return Err(Error::Invalid(t!("agent-name-empty", what = what)));
    }
    if name.chars().count() > NAME_MAX {
        return Err(Error::Invalid(t!("agent-name-too-long", what = what, max = NAME_MAX)));
    }
    if name.chars().any(char::is_control) {
        return Err(Error::Invalid(t!("agent-name-control-chars", what = what)));
    }
    Ok(name.to_string())
}

/// Deja un texto corto en una sola línea y de a lo sumo [`TARGET_MAX`] caracteres. `None` si queda
/// vacío.
pub fn clean_text(raw: &str) -> Option<String> {
    let line: String = raw.chars().map(|c| if c.is_control() { ' ' } else { c }).collect();
    let line = line.trim();
    if line.is_empty() {
        return None;
    }
    if line.chars().count() <= TARGET_MAX {
        return Some(line.to_string());
    }
    let cut: String = line.chars().take(TARGET_MAX - 1).collect();
    Some(format!("{}…", cut.trim_end()))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn set(r: &mut Registry, agent: &str, session: &str, state: State, now: u64) -> bool {
        r.set(Report::new(agent, session, state), now).unwrap()
    }

    #[test]
    fn pids_are_kept_until_a_report_brings_new_ones() {
        let mut r = Registry::new();
        r.set(Report::new("claude", "a", State::Building).pids(vec![900, 0, 800, 500]), 1).unwrap();
        assert_eq!(r.status(1).sessions[0].pids, vec![900, 800, 500]);
        // Un reporte sin procesos (`foo agent set` de otro lado) no los borra, ni cambia lo que ve la UI.
        assert!(!r.set(Report::new("claude", "a", State::Building), 2).unwrap());
        assert_eq!(r.status(2).sessions[0].pids, vec![900, 800, 500]);
        r.set(Report::new("claude", "a", State::Building).pids(vec![7]), 3).unwrap();
        assert_eq!(r.status(3).sessions[0].pids, vec![7]);
        let many: Vec<u32> = (1..100).collect();
        r.set(Report::new("claude", "b", State::Building).pids(many), 4).unwrap();
        assert_eq!(r.status(4).sessions.iter().find(|s| s.session == "b").unwrap().pids.len(), MAX_PIDS);
        // En el JSON solo aparece si hay alguno: el contrato de `foo agent status --json` suma, no cambia.
        let json = serde_json::to_value(r.status(4)).unwrap();
        assert_eq!(json["sessions"][0]["pids"].as_array().map(Vec::len), Some(MAX_PIDS));
        let mut empty = Registry::new();
        empty.set(Report::new("claude", "c", State::Idle), 1).unwrap();
        assert!(serde_json::to_value(empty.status(1)).unwrap()["sessions"][0].get("pids").is_none());
    }

    #[test]
    fn state_json_is_lowercase_and_stable() {
        assert_eq!(serde_json::to_string(&State::Building).unwrap(), r#""building""#);
        assert_eq!(serde_json::from_str::<State>(r#""waiting""#).unwrap(), State::Waiting);
        for state in State::ALL {
            assert_eq!(state.as_str().parse::<State>().unwrap(), state);
            assert_eq!(serde_json::to_string(&state).unwrap(), format!("\"{state}\""));
        }
        for kind in ActivityKind::ALL {
            assert_eq!(kind.as_str().parse::<ActivityKind>().unwrap(), kind);
            assert_eq!(serde_json::to_string(&kind).unwrap(), format!("\"{}\"", kind.as_str()));
        }
    }

    #[test]
    fn the_thirteen_states_of_the_design() {
        let names: Vec<_> = State::ALL.iter().map(|s| s.as_str()).collect();
        assert_eq!(
            names,
            [
                "hello",
                "idle",
                "sleeping",
                "thinking",
                "reading",
                "building",
                "running",
                "browsing",
                "delegating",
                "waiting",
                "done",
                "error",
                "bye"
            ]
        );
    }

    #[test]
    fn unknown_state_lists_the_valid_ones() {
        foo_i18n::set_language("es");
        let err = "bailando".parse::<State>().unwrap_err().to_string();
        assert!(err.contains("bailando") && err.contains("building") && err.contains("waiting"), "{err}");
        assert!("Building".parse::<State>().is_err(), "distingue mayúsculas");
        assert!("coding".parse::<ActivityKind>().is_err());
    }

    #[test]
    fn what_needs_the_person_wins() {
        let order = [
            State::Waiting,
            State::Error,
            State::Running,
            State::Building,
            State::Browsing,
            State::Reading,
            State::Delegating,
            State::Thinking,
            State::Hello,
            State::Done,
            State::Idle,
            State::Sleeping,
            State::Bye,
        ];
        for pair in order.windows(2) {
            assert!(pair[0].priority() > pair[1].priority(), "{} > {}", pair[0], pair[1]);
        }
    }

    #[test]
    fn empty_registry_is_idle() {
        let status = Registry::new().status(0);
        assert_eq!(status.state, State::Idle);
        assert_eq!((status.agent, status.activity), (None, None));
        assert!(status.sessions.is_empty());
    }

    #[test]
    fn the_first_agent_brings_robotin_and_the_next_ones_other_species() {
        let mut r = Registry::new();
        set(&mut r, "claude", "a", State::Hello, 1);
        set(&mut r, "codex", "b", State::Hello, 2);
        set(&mut r, "opencode", "c", State::Hello, 3);
        let species = |r: &Registry, id: &str| {
            r.status(4).sessions.into_iter().find(|s| s.session == id).unwrap().species
        };
        assert_eq!(species(&r, "a"), "robot");
        assert_eq!(species(&r, "b"), "drop");
        assert_eq!(species(&r, "c"), "cat");
        // La especie no cambia con los estados, y la que queda libre se reusa.
        set(&mut r, "claude", "a", State::Building, 5);
        assert_eq!(species(&r, "a"), "robot");
        r.clear(Some("claude"), Some("a"));
        set(&mut r, "gemini", "d", State::Hello, 6);
        assert_eq!(species(&r, "d"), "robot");
    }

    #[test]
    fn a_subagent_is_a_child_that_inherits_the_project_and_leaves_with_its_parent() {
        let mut r = Registry::new();
        r.set(Report::new("claude", "a", State::Thinking).project(Some("foo".into())), 1).unwrap();
        r.set(Report::new("claude", "a/sub1", State::Reading).parent(Some("a".into())), 2).unwrap();
        let child = r.status(3).sessions.into_iter().find(|s| s.session == "a/sub1").unwrap();
        assert_eq!(child.parent.as_deref(), Some("a"));
        assert_eq!(child.project.as_deref(), Some("foo"));
        assert_eq!(child.species, "drop");
        // Un reporte sin `parent` no le saca el padre.
        r.set(Report::new("claude", "a/sub1", State::Building), 4).unwrap();
        assert_eq!(
            r.status(5).sessions.iter().find(|s| s.session == "a/sub1").unwrap().parent.as_deref(),
            Some("a")
        );
        assert!(r.clear(Some("claude"), Some("a")));
        assert!(r.status(6).sessions.is_empty(), "la cría se va con su agente");
    }

    #[test]
    fn highest_priority_wins_across_sessions() {
        let mut r = Registry::new();
        set(&mut r, "claude", "a", State::Thinking, 1);
        set(&mut r, "opencode", "b", State::Building, 2);
        assert_eq!(r.status(3).state, State::Building);
        assert_eq!(r.status(3).agent.as_deref(), Some("opencode"));
        set(&mut r, "claude", "a", State::Waiting, 3);
        assert_eq!(r.status(4).state, State::Waiting);
        assert_eq!(r.status(4).agent.as_deref(), Some("claude"));
        set(&mut r, "claude", "a", State::Thinking, 4);
        assert_eq!(r.status(5).state, State::Building);
    }

    #[test]
    fn ties_go_to_the_most_recent() {
        let mut r = Registry::new();
        set(&mut r, "claude", "a", State::Building, 10);
        set(&mut r, "opencode", "b", State::Building, 20);
        assert_eq!(r.status(21).agent.as_deref(), Some("opencode"));
        set(&mut r, "claude", "a", State::Building, 30);
        assert_eq!(r.status(31).agent.as_deref(), Some("claude"));
    }

    #[test]
    fn sessions_are_listed_most_recent_first() {
        let mut r = Registry::new();
        set(&mut r, "claude", "a", State::Idle, 1);
        set(&mut r, "claude", "b", State::Idle, 3);
        set(&mut r, "claude", "c", State::Idle, 2);
        let ids: Vec<_> = r.status(4).sessions.into_iter().map(|s| s.session).collect();
        assert_eq!(ids, ["b", "c", "a"]);
    }

    #[test]
    fn resting_agents_fall_asleep_after_five_minutes() {
        let mut r = Registry::new();
        set(&mut r, "claude", "a", State::Done, 1_000);
        set(&mut r, "codex", "b", State::Building, 1_000);
        assert_eq!(r.status(1_000 + SLEEP_AFTER_MS - 1).sessions[0].state, State::Done);
        let later = r.status(1_000 + SLEEP_AFTER_MS);
        let a = later.sessions.iter().find(|s| s.session == "a").unwrap();
        assert_eq!(a.state, State::Sleeping);
        assert_eq!(
            later.sessions.iter().find(|s| s.session == "b").unwrap().state,
            State::Building,
            "trabajando no se duerme"
        );
        assert_eq!(r.next_sleep_ms(2_000), Some(1_000 + SLEEP_AFTER_MS));
        assert_eq!(r.next_sleep_ms(1_000 + SLEEP_AFTER_MS), None);
    }

    #[test]
    fn since_changes_only_with_the_state() {
        let mut r = Registry::new();
        set(&mut r, "claude", "a", State::Building, 1);
        set(&mut r, "claude", "a", State::Building, 5);
        assert_eq!(r.status(6).sessions[0].since_ms, 1);
        set(&mut r, "claude", "a", State::Running, 7);
        assert_eq!(r.status(8).sessions[0].since_ms, 7);
    }

    #[test]
    fn repeating_the_same_report_is_not_a_change() {
        let mut r = Registry::new();
        let edit = |file: &str| {
            Report::new("claude", "a", State::Building).activity(Activity::new(ActivityKind::Editing, file))
        };
        assert!(r.set(edit("main.rs"), 1).unwrap());
        assert!(!r.set(edit("main.rs"), 2).unwrap());
        // La hora sí se renueva: la sesión no vence mientras haya señales.
        assert_eq!(r.status(3).sessions[0].updated_ms, 2);
        assert!(r.set(edit("lib.rs"), 3).unwrap());
    }

    #[test]
    fn clear_by_session_agent_or_all() {
        let mut r = Registry::new();
        set(&mut r, "claude", "a", State::Building, 1);
        set(&mut r, "claude", "b", State::Building, 2);
        set(&mut r, "opencode", "a", State::Building, 3);
        assert!(r.clear(Some("claude"), Some("a")));
        assert_eq!(r.status(4).sessions.len(), 2);
        assert!(!r.clear(Some("claude"), Some("a")), "ya no estaba");
        assert!(r.clear(Some("claude"), None));
        assert_eq!(r.status(4).sessions.len(), 1);
        assert!(r.clear(None, None));
        assert_eq!(r.status(4).state, State::Idle);
        assert!(!r.clear(None, None));
    }

    #[test]
    fn stale_sessions_expire() {
        let mut r = Registry::new();
        set(&mut r, "claude", "viejo", State::Building, 0);
        set(&mut r, "claude", "nuevo", State::Thinking, 900);
        assert!(!r.expire(500, 1_000));
        assert!(r.expire(1_500, 1_000));
        assert_eq!(r.status(1_500).sessions.len(), 1);
        assert!(!r.expire(0, 1_000), "la hora no puede ir hacia atrás");
    }

    #[test]
    fn the_oldest_session_is_dropped_past_the_limit() {
        let mut r = Registry::new();
        for i in 0..MAX_SESSIONS as u64 + 1 {
            set(&mut r, "claude", &format!("s{i}"), State::Idle, i + 1);
        }
        let sessions = r.status(100).sessions;
        assert_eq!(sessions.len(), MAX_SESSIONS);
        assert!(sessions.iter().all(|s| s.session != "s0"));
    }

    #[test]
    fn names_are_validated() {
        let mut r = Registry::new();
        assert!(r.set(Report::new("", "a", State::Idle), 1).is_err());
        assert!(r.set(Report::new("claude", "   ", State::Idle), 1).is_err());
        assert!(r.set(Report::new("claude", &"x".repeat(NAME_MAX + 1), State::Idle), 1).is_err());
        assert!(r.set(Report::new("cla\nude", "a", State::Idle), 1).is_err());
        assert!(r.set(Report::new(" claude ", "a", State::Idle), 1).is_ok());
        assert_eq!(r.status(2).sessions[0].agent, "claude");
    }

    #[test]
    fn texts_are_one_short_line() {
        assert_eq!(clean_text("  main.rs  ").as_deref(), Some("main.rs"));
        assert_eq!(clean_text("una\nlínea\ttres").as_deref(), Some("una línea tres"));
        assert_eq!(clean_text("   \n "), None);
        let long = clean_text(&"ñ".repeat(200)).unwrap();
        assert_eq!(long.chars().count(), TARGET_MAX);
        assert!(long.ends_with('…'));
        assert_eq!(Activity::new(ActivityKind::Editing, "  "), None);
    }

    #[test]
    fn status_json_shape_is_stable() {
        let mut r = Registry::new();
        let report = Report::new("claude", "abc123", State::Building)
            .activity(Activity::new(ActivityKind::Editing, "main.rs"))
            .project(Some("foo".into()));
        r.set(report, 1_764_340_000_000).unwrap();
        let json = serde_json::to_string(&r.status(1_764_340_000_001)).unwrap();
        assert_eq!(
            json,
            r#"{"state":"building","agent":"claude","activity":{"kind":"editing","target":"main.rs"},"sessions":[{"agent":"claude","session":"abc123","state":"building","activity":{"kind":"editing","target":"main.rs"},"species":"robot","parent":null,"project":"foo","since_ms":1764340000000,"updated_ms":1764340000000}]}"#
        );
        assert_eq!(
            serde_json::to_string(&Registry::new().status(0)).unwrap(),
            r#"{"state":"idle","agent":null,"activity":null,"sessions":[]}"#
        );
    }
}
