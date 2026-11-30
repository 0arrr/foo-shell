//! Reproductores de música y video, por MPRIS (`org.mpris.MediaPlayer2`).
//!
//! Casi todos los reproductores (Spotify, Firefox y Chromium con una pestaña que suena, `mpv` con su
//! complemento, VLC, `mpd` con `mpDris2`...) aparecen en el bus de la sesión con un nombre
//! `org.mpris.MediaPlayer2.<algo>` y dicen qué suenan y aceptan órdenes (pausar, siguiente...).
//!
//! Esto usa `zbus` y no una herramienta externa: `food` lo consulta varias veces por segundo y lanzar
//! un proceso por consulta sería demasiado. Habla siempre con el bus de la **sesión** (el de
//! `DBUS_SESSION_BUS_ADDRESS`).
//!
//! Un reproductor trabado no puede trabar a quien lo consulta: cada lectura corre en un hilo aparte y
//! se abandona a los pocos segundos.
//!
//! Decisiones: `docs/adr/0024-control-de-music.md`.

use std::collections::HashMap;
use std::sync::mpsc;
use std::thread;
use std::time::{Duration, Instant};

use foo_i18n::t;
use serde::{Deserialize, Serialize};
use zbus::blocking::fdo::DBusProxy;
use zbus::blocking::{Connection, ConnectionBuilder, Proxy};
use zbus::zvariant::{OwnedValue, Value};

use crate::{Error, Result};

const PREFIX: &str = "org.mpris.MediaPlayer2.";
const PATH: &str = "/org/mpris/MediaPlayer2";
const ROOT: &str = "org.mpris.MediaPlayer2";
const PLAYER: &str = "org.mpris.MediaPlayer2.Player";
const PROPERTIES: &str = "org.freedesktop.DBus.Properties";

/// Cuánto se espera a que terminen de contestar todos los reproductores.
const READ_TIMEOUT: Duration = Duration::from_secs(2);
/// Lo más largo que se acepta de cada texto: protege a la UI de un reproductor que mande
/// megabytes. Se corta por caracteres.
const MAX_TEXT: usize = 300;
const MAX_URL: usize = 1000;
/// Lo que dura como mucho una pista: una semana. Los navegadores mandan 2^32 segundos (unos 136 años)
/// para una transmisión en vivo o de duración desconocida: eso no es una duración y no hay barra.
const MAX_LENGTH_US: i64 = 7 * 24 * 3600 * 1_000_000;

/// Qué está haciendo un reproductor.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum PlaybackState {
    Playing,
    Paused,
    #[default]
    Stopped,
}

impl PlaybackState {
    fn parse(text: &str) -> PlaybackState {
        match text {
            "Playing" => PlaybackState::Playing,
            "Paused" => PlaybackState::Paused,
            _ => PlaybackState::Stopped,
        }
    }
}

/// Qué repite un reproductor.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum LoopStatus {
    /// No repite.
    #[default]
    None,
    /// Repite la pista.
    Track,
    /// Repite la lista.
    Playlist,
}

impl LoopStatus {
    fn parse(text: &str) -> Option<LoopStatus> {
        match text {
            "None" => Some(LoopStatus::None),
            "Track" => Some(LoopStatus::Track),
            "Playlist" => Some(LoopStatus::Playlist),
            _ => None,
        }
    }

    /// Como lo pide MPRIS.
    fn mpris(self) -> &'static str {
        match self {
            LoopStatus::None => "None",
            LoopStatus::Track => "Track",
            LoopStatus::Playlist => "Playlist",
        }
    }

    /// El que sigue al apretar «repetir»: nada, la lista, la pista y otra vez nada.
    pub fn next(self) -> LoopStatus {
        match self {
            LoopStatus::None => LoopStatus::Playlist,
            LoopStatus::Playlist => LoopStatus::Track,
            LoopStatus::Track => LoopStatus::None,
        }
    }
}

/// Un reproductor.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Player {
    /// El nombre en el bus sin el prefijo común (`spotify`, `firefox.instance_1_2408`): es lo que se
    /// pasa a `--player`.
    pub id: String,
    /// El nombre para mostrar (`Spotify`, `Mozilla Firefox`).
    pub name: String,
    /// El `.desktop` de la aplicación, si lo dice.
    pub desktop_entry: String,
    pub state: PlaybackState,
    pub title: String,
    /// Los artistas, separados por coma.
    pub artist: String,
    pub album: String,
    /// La carátula: un `file://`, `http://` o `https://`. Vacío si no hay o es de otro tipo.
    pub art_url: String,
    /// Duración de la pista en microsegundos. `None` si no la dice (una transmisión en vivo).
    pub length_us: Option<i64>,
    /// Posición en microsegundos, **al momento de leer**. No se repite en cada aviso de `food`: la UI
    /// la va corriendo sola mientras suena.
    pub position_us: i64,
    /// Velocidad de reproducción (1.0 es la normal).
    pub rate: f64,
    pub can_play: bool,
    pub can_pause: bool,
    pub can_next: bool,
    pub can_previous: bool,
    pub can_seek: bool,
    /// Aleatorio. `None` si el reproductor no lo dice (no lo admite).
    #[serde(default)]
    pub shuffle: Option<bool>,
    /// Repetición. `None` si el reproductor no la admite.
    #[serde(default)]
    pub loop_status: Option<LoopStatus>,
    /// Volumen del reproductor, de 0 a 1. `None` si no lo admite.
    #[serde(default)]
    pub volume: Option<f64>,
    /// El reproductor puede traer su ventana al frente.
    #[serde(default)]
    pub can_raise: bool,
}

/// Todos los reproductores que hay ahora.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Media {
    /// Se pudo hablar con el bus de la sesión.
    pub available: bool,
    /// Ordenados por `id`.
    pub players: Vec<Player>,
    /// El `id` del reproductor al que apuntan las órdenes si no se dice cuál (ver
    /// [`Media::active`]). Vacío si no hay reproductores.
    #[serde(default)]
    pub active: Option<String>,
}

impl Media {
    /// El reproductor al que apuntan las órdenes si no se dice cuál: el primero que suena, si no el
    /// primero en pausa, y si no el primero.
    pub fn active(&self) -> Option<&Player> {
        [PlaybackState::Playing, PlaybackState::Paused]
            .into_iter()
            .find_map(|state| self.players.iter().find(|p| p.state == state))
            .or_else(|| self.players.first())
    }

    /// El reproductor que se pidió por nombre. `wanted` puede ser el `id` entero, el nombre para
    /// mostrar (sin importar mayúsculas) o un pedazo de cualquiera de los dos, si es uno solo.
    pub fn find(&self, wanted: &str) -> Result<&Player> {
        let wanted = wanted.trim().to_lowercase();
        if wanted.is_empty() {
            return Err(Error::Invalid(t!("system-media-empty-player-name")));
        }
        if let Some(exact) =
            self.players.iter().find(|p| p.id.to_lowercase() == wanted || p.name.to_lowercase() == wanted)
        {
            return Ok(exact);
        }
        let partial: Vec<&Player> = self
            .players
            .iter()
            .filter(|p| p.id.to_lowercase().contains(&wanted) || p.name.to_lowercase().contains(&wanted))
            .collect();
        match partial.as_slice() {
            [one] => Ok(one),
            [] if self.players.is_empty() => {
                Err(Error::Invalid(t!("system-media-player-not-found-none", name = wanted)))
            }
            [] => {
                Err(Error::Invalid(t!("system-media-player-not-found", name = wanted, players = self.ids())))
            }
            many => {
                let players = many.iter().map(|p| p.id.as_str()).collect::<Vec<_>>().join(", ");
                Err(Error::Invalid(t!("system-media-player-ambiguous", name = wanted, players = players)))
            }
        }
    }

    fn ids(&self) -> String {
        self.players.iter().map(|p| p.id.as_str()).collect::<Vec<_>>().join(", ")
    }
}

/// Lo que se le puede pedir a un reproductor.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Action {
    PlayPause,
    Play,
    Pause,
    Stop,
    Next,
    Previous,
    /// Adelanta o atrasa esa cantidad de microsegundos.
    SeekBy(i64),
    /// Va a esa posición, en microsegundos desde el principio de la pista.
    SeekTo(i64),
    /// Prende o apaga el aleatorio.
    Shuffle(bool),
    /// Invierte el aleatorio.
    ToggleShuffle,
    /// Elige qué se repite.
    Loop(LoopStatus),
    /// Pasa al siguiente modo de repetición (ver [`LoopStatus::next`]).
    CycleLoop,
    /// El volumen del reproductor, de 0 a 1.
    Volume(f64),
    /// Sube o baja el volumen del reproductor esa fracción (de -1 a 1), sin pasarse de 0 ni de 1.
    VolumeBy(f64),
    /// Trae la ventana del reproductor al frente.
    Raise,
}

// ---- lectura de lo que dicen los reproductores ----

fn truncate(text: &str, max: usize) -> String {
    text.chars().take(max).collect()
}

/// Saca el valor de adentro de las variantes anidadas (`v` dentro de `v`).
fn inner<'a>(value: &'a Value<'a>) -> &'a Value<'a> {
    match value {
        Value::Value(boxed) => inner(boxed),
        other => other,
    }
}

fn as_text(value: &Value<'_>) -> Option<String> {
    match inner(value) {
        Value::Str(s) => Some(s.to_string()),
        Value::ObjectPath(p) => Some(p.to_string()),
        _ => None,
    }
}

fn as_bool(value: &Value<'_>) -> Option<bool> {
    match inner(value) {
        Value::Bool(b) => Some(*b),
        _ => None,
    }
}

/// Un entero con el tipo que sea: cada reproductor usa uno distinto para `mpris:length` (`x`, `t`,
/// `i`, hasta texto).
fn as_i64(value: &Value<'_>) -> Option<i64> {
    match inner(value) {
        Value::I64(n) => Some(*n),
        Value::U64(n) => i64::try_from(*n).ok(),
        Value::I32(n) => Some(i64::from(*n)),
        Value::U32(n) => Some(i64::from(*n)),
        Value::I16(n) => Some(i64::from(*n)),
        Value::U16(n) => Some(i64::from(*n)),
        Value::U8(n) => Some(i64::from(*n)),
        Value::F64(n) if n.is_finite() => Some(*n as i64),
        Value::Str(s) => s.trim().parse().ok(),
        _ => None,
    }
}

fn as_f64(value: &Value<'_>) -> Option<f64> {
    match inner(value) {
        Value::F64(n) if n.is_finite() => Some(*n),
        other => as_i64(other).map(|n| n as f64),
    }
}

/// Los artistas: una lista de textos (lo que dice la especificación) o, en algunos reproductores,
/// un solo texto.
fn as_artists(value: &Value<'_>) -> String {
    match inner(value) {
        Value::Array(items) => {
            items.iter().filter_map(as_text).filter(|a| !a.is_empty()).collect::<Vec<_>>().join(", ")
        }
        other => as_text(other).unwrap_or_default(),
    }
}

/// Deja pasar solo carátulas que la UI pueda mostrar sin sorpresas: archivos locales y direcciones
/// web. Cualquier otro esquema (`data:`...) se descarta.
fn clean_art_url(url: &str) -> String {
    let lower = url.to_ascii_lowercase();
    let ok = ["file://", "http://", "https://"].iter().any(|scheme| lower.starts_with(scheme));
    if ok && url.chars().count() <= MAX_URL {
        url.to_string()
    } else {
        String::new()
    }
}

fn get<'a>(map: &'a HashMap<String, OwnedValue>, key: &str) -> Option<&'a Value<'a>> {
    map.get(key).map(|v| &**v)
}

/// Arma un [`Player`] con lo que contestó el reproductor. `root` son las propiedades de
/// `org.mpris.MediaPlayer2`; `player`, las de `...Player`; `metadata`, la de `Metadata`.
fn build_player(
    id: &str,
    root: &HashMap<String, OwnedValue>,
    player: &HashMap<String, OwnedValue>,
    metadata: &HashMap<String, OwnedValue>,
) -> Player {
    let text =
        |key: &str| get(metadata, key).and_then(as_text).map(|t| truncate(&t, MAX_TEXT)).unwrap_or_default();
    let flag = |key: &str| get(player, key).and_then(as_bool).unwrap_or(false);
    Player {
        id: id.to_string(),
        name: get(root, "Identity")
            .and_then(as_text)
            .map(|t| truncate(&t, MAX_TEXT))
            .unwrap_or_else(|| id.to_string()),
        desktop_entry: get(root, "DesktopEntry")
            .and_then(as_text)
            .map(|t| truncate(&t, MAX_TEXT))
            .unwrap_or_default(),
        state: get(player, "PlaybackStatus")
            .and_then(as_text)
            .map(|s| PlaybackState::parse(&s))
            .unwrap_or_default(),
        title: text("xesam:title"),
        artist: get(metadata, "xesam:artist")
            .map(as_artists)
            .map(|a| truncate(&a, MAX_TEXT))
            .unwrap_or_default(),
        album: text("xesam:album"),
        art_url: get(metadata, "mpris:artUrl")
            .and_then(as_text)
            .map(|u| clean_art_url(&u))
            .unwrap_or_default(),
        // Una duración de 0, negativa o absurda es lo que mandan las transmisiones en vivo: no hay barra.
        length_us: get(metadata, "mpris:length").and_then(as_i64).filter(|n| (1..=MAX_LENGTH_US).contains(n)),
        position_us: get(player, "Position").and_then(as_i64).unwrap_or(0).max(0),
        rate: get(player, "Rate").and_then(as_f64).filter(|r| *r > 0.0).unwrap_or(1.0),
        can_play: flag("CanPlay"),
        can_pause: flag("CanPause"),
        can_next: flag("CanGoNext"),
        can_previous: flag("CanGoPrevious"),
        can_seek: flag("CanSeek"),
        // Opcionales en MPRIS: si no están, el reproductor no los admite.
        shuffle: get(player, "Shuffle").and_then(as_bool),
        loop_status: get(player, "LoopStatus").and_then(as_text).and_then(|t| LoopStatus::parse(&t)),
        volume: get(player, "Volume").and_then(as_f64).map(|v| v.clamp(0.0, 1.0)),
        can_raise: get(root, "CanRaise").and_then(as_bool).unwrap_or(false),
    }
}

/// ¿Es un reproductor de verdad? `playerctld` es un demonio de `playerctl` que **reexpone** el
/// último reproductor activo con otro nombre: contarlo mostraría lo mismo dos veces.
fn is_real_player(bus_name: &str) -> Option<&str> {
    let id = bus_name.strip_prefix(PREFIX)?;
    (!id.is_empty() && id != "playerctld").then_some(id)
}

fn properties(conn: &Connection, bus_name: &str, interface: &str) -> Option<HashMap<String, OwnedValue>> {
    let proxy = Proxy::new(conn, bus_name.to_string(), PATH, PROPERTIES).ok()?;
    proxy.call("GetAll", &(interface,)).ok()
}

/// Lee un reproductor. `None` si no contesta o no es MPRIS.
fn read_player(conn: &Connection, bus_name: &str, id: &str) -> Option<Player> {
    let player = properties(conn, bus_name, PLAYER)?;
    // Las propiedades de la raíz son opcionales: sin ellas se usa el nombre del bus.
    let root = properties(conn, bus_name, ROOT).unwrap_or_default();
    let metadata = player
        .get("Metadata")
        .and_then(|m| m.try_clone().ok())
        .and_then(|m| HashMap::<String, OwnedValue>::try_from(m).ok())
        .unwrap_or_default();
    Some(build_player(id, &root, &player, &metadata))
}

/// Los reproductores MPRIS del bus: `(nombre en el bus, id)`.
fn list_players(conn: &Connection) -> Option<Vec<(String, String)>> {
    let names = DBusProxy::new(conn).ok()?.list_names().ok()?;
    Some(
        names
            .iter()
            .filter_map(|name| Some((name.to_string(), is_real_player(name.as_str())?.to_string())))
            .collect(),
    )
}

/// Corre `work` en un hilo y espera hasta `limit`. Si se pasa, abandona el hilo (que termina solo
/// cuando el reproductor trabado conteste o se vaya) y devuelve `None`.
fn within<T: Send + 'static>(limit: Duration, work: impl FnOnce() -> T + Send + 'static) -> Option<T> {
    let (tx, rx) = mpsc::channel();
    thread::spawn(move || {
        let _ = tx.send(work());
    });
    rx.recv_timeout(limit).ok()
}

/// La conexión al bus de la sesión, para consultar y mandar órdenes. Se puede dejar abierta: `food`
/// la usa varias veces por segundo.
#[derive(Clone)]
pub struct Client {
    conn: Connection,
}

impl Client {
    /// Se conecta al bus de la sesión (`DBUS_SESSION_BUS_ADDRESS`).
    pub fn connect() -> Result<Client> {
        let conn = ConnectionBuilder::session()
            .and_then(|b| b.build())
            .map_err(|e| Error::Unavailable(t!("system-media-no-session-bus", error = e.to_string())))?;
        Ok(Client { conn })
    }

    /// Como [`Client::connect`], pero a un bus puntual (para las pruebas).
    pub fn connect_to(address: &str) -> Result<Client> {
        let conn = ConnectionBuilder::address(address).and_then(|b| b.build()).map_err(|e| {
            Error::Unavailable(t!("system-media-connect-failed", address = address, error = e.to_string()))
        })?;
        Ok(Client { conn })
    }

    /// Lee todos los reproductores. Cada uno se consulta en su propio hilo: uno trabado no se
    /// espera más de [`READ_TIMEOUT`] y no le quita nada a los que sí contestan. `None` solo si ni
    /// se pudo preguntar qué reproductores hay.
    pub fn read(&self) -> Option<Media> {
        let conn = self.conn.clone();
        let names = within(READ_TIMEOUT, move || list_players(&conn))??;

        let (tx, rx) = mpsc::channel();
        for (bus_name, id) in names {
            let (conn, tx) = (self.conn.clone(), tx.clone());
            thread::spawn(move || {
                let _ = tx.send(read_player(&conn, &bus_name, &id));
            });
        }
        drop(tx);

        let deadline = Instant::now() + READ_TIMEOUT;
        let mut players = Vec::new();
        while let Ok(answer) = rx.recv_timeout(deadline.saturating_duration_since(Instant::now())) {
            players.extend(answer);
        }
        players.sort_by(|a, b| a.id.cmp(&b.id));
        let mut media = Media { available: true, players, active: None };
        media.active = media.active().map(|p| p.id.clone());
        Some(media)
    }

    /// Le manda una orden a un reproductor: el que se nombre en `wanted` o, si no, el activo.
    /// Devuelve el `id` del reproductor al que se le mandó.
    pub fn control(&self, action: Action, wanted: Option<&str>) -> Result<String> {
        let media = self.read().ok_or_else(|| Error::Failed(t!("system-media-players-not-responding")))?;
        let player = match wanted {
            Some(name) => media.find(name)?,
            None => media.active().ok_or_else(|| Error::Unavailable(t!("system-media-no-player")))?,
        }
        .clone();
        let bus_name = format!("{PREFIX}{}", player.id);
        let conn = self.conn.clone();
        let id = player.id.clone();
        let result = within(READ_TIMEOUT, move || send(&conn, &bus_name, &player, action));
        result.ok_or_else(|| Error::Failed(t!("system-media-player-timeout", player = id.as_str())))??;
        Ok(id)
    }
}

/// Manda la orden. Antes mira si el reproductor la admite, para dar un mensaje claro.
fn send(conn: &Connection, bus_name: &str, player: &Player, action: Action) -> Result<()> {
    let refuse = |message: String| Err(Error::Failed(message));
    let call = |method: &str| call_method(conn, bus_name, player, method, &());
    match action {
        Action::PlayPause if !(player.can_play || player.can_pause) => {
            refuse(t!("system-media-cannot-play-pause", player = player.name.as_str()))
        }
        Action::PlayPause => call("PlayPause"),
        Action::Play if !player.can_play => {
            refuse(t!("system-media-cannot-play", player = player.name.as_str()))
        }
        Action::Play => call("Play"),
        Action::Pause if !player.can_pause => {
            refuse(t!("system-media-cannot-pause", player = player.name.as_str()))
        }
        Action::Pause => call("Pause"),
        Action::Stop => call("Stop"),
        Action::Next if !player.can_next => {
            refuse(t!("system-media-cannot-next", player = player.name.as_str()))
        }
        Action::Next => call("Next"),
        Action::Previous if !player.can_previous => {
            refuse(t!("system-media-cannot-previous", player = player.name.as_str()))
        }
        Action::Previous => call("Previous"),
        Action::SeekBy(_) | Action::SeekTo(_) if !player.can_seek => {
            refuse(t!("system-media-cannot-seek", player = player.name.as_str()))
        }
        Action::SeekBy(delta) => call_method(conn, bus_name, player, "Seek", &(delta,)),
        Action::SeekTo(target) => {
            // Se pide como un salto relativo desde donde esté ahora: sirve con todos los reproductores
            // (`SetPosition` pide el identificador de la pista y varios lo traen mal).
            let proxy = Proxy::new(conn, bus_name.to_string(), PATH, PROPERTIES)
                .map_err(|e| talk_failed(player, e))?;
            let now: OwnedValue = proxy.call("Get", &(PLAYER, "Position")).map_err(|e| {
                let (name, error) = (player.name.as_str(), e.to_string());
                Error::Failed(t!("system-media-position-failed", player = name, error = error))
            })?;
            let now = as_i64(&now).unwrap_or(player.position_us);
            call_method(conn, bus_name, player, "Seek", &(target - now,))
        }
        Action::Shuffle(_) | Action::ToggleShuffle if player.shuffle.is_none() => {
            refuse(t!("system-media-cannot-shuffle", player = player.name.as_str()))
        }
        Action::Shuffle(on) => set_property(conn, bus_name, player, "Shuffle", Value::from(on)),
        Action::ToggleShuffle => {
            set_property(conn, bus_name, player, "Shuffle", Value::from(!player.shuffle.unwrap_or(false)))
        }
        Action::Loop(_) | Action::CycleLoop if player.loop_status.is_none() => {
            refuse(t!("system-media-cannot-loop", player = player.name.as_str()))
        }
        Action::Loop(mode) => set_property(conn, bus_name, player, "LoopStatus", Value::from(mode.mpris())),
        Action::CycleLoop => {
            let next = player.loop_status.unwrap_or_default().next();
            set_property(conn, bus_name, player, "LoopStatus", Value::from(next.mpris()))
        }
        Action::Volume(_) | Action::VolumeBy(_) if player.volume.is_none() => {
            refuse(t!("system-media-cannot-volume", player = player.name.as_str()))
        }
        Action::Volume(level) => {
            set_property(conn, bus_name, player, "Volume", Value::from(level.clamp(0.0, 1.0)))
        }
        Action::VolumeBy(delta) => {
            let level = (player.volume.unwrap_or(0.0) + delta).clamp(0.0, 1.0);
            set_property(conn, bus_name, player, "Volume", Value::from(level))
        }
        Action::Raise if !player.can_raise => {
            refuse(t!("system-media-cannot-raise", player = player.name.as_str()))
        }
        Action::Raise => {
            let proxy =
                Proxy::new(conn, bus_name.to_string(), PATH, ROOT).map_err(|e| talk_failed(player, e))?;
            proxy.call_method("Raise", &()).map(|_| ()).map_err(|e| command_rejected(player, e))
        }
    }
}

/// Cambia una propiedad de `org.mpris.MediaPlayer2.Player`.
fn set_property(
    conn: &Connection,
    bus_name: &str,
    player: &Player,
    name: &str,
    value: Value<'_>,
) -> Result<()> {
    let proxy =
        Proxy::new(conn, bus_name.to_string(), PATH, PROPERTIES).map_err(|e| talk_failed(player, e))?;
    proxy.call_method("Set", &(PLAYER, name, value)).map(|_| ()).map_err(|e| {
        let (player, error) = (player.name.as_str(), e.to_string());
        Error::Failed(t!("system-media-property-rejected", player = player, property = name, error = error))
    })
}

/// Llama a un método de `org.mpris.MediaPlayer2.Player`.
fn call_method<B: serde::Serialize + zbus::zvariant::DynamicType>(
    conn: &Connection,
    bus_name: &str,
    player: &Player,
    method: &str,
    body: &B,
) -> Result<()> {
    let proxy = Proxy::new(conn, bus_name.to_string(), PATH, PLAYER).map_err(|e| talk_failed(player, e))?;
    proxy.call_method(method, body).map(|_| ()).map_err(|e| command_rejected(player, e))
}

/// No se pudo armar el proxy para hablar con el reproductor.
fn talk_failed(player: &Player, e: zbus::Error) -> Error {
    Error::Failed(t!("system-media-talk-failed", player = player.name.as_str(), error = e.to_string()))
}

/// El reproductor rechazó la orden.
fn command_rejected(player: &Player, e: zbus::Error) -> Error {
    Error::Failed(t!("system-media-command-rejected", player = player.name.as_str(), error = e.to_string()))
}

/// Lee los reproductores una vez (conectándose y desconectándose): para el CLI. `food` usa un
/// [`Client`] que deja abierto.
pub fn read() -> Media {
    Client::connect().ok().and_then(|c| c.read()).unwrap_or_default()
}

/// Cambia lo que el reproductor `a` dice de sí mismo respecto de `b`, **sin mirar la posición**: lo
/// que hace falta para saber si hay que avisarle a la UI. La posición avanza sola mientras suena y
/// la UI la interpola; solo un salto (alguien movió la barra) es un cambio. `elapsed_ms` es el
/// tiempo entre las dos lecturas.
pub fn changed(old: &Media, new: &Media, elapsed_ms: u64) -> bool {
    if old.available != new.available || old.players.len() != new.players.len() || old.active != new.active {
        return true;
    }
    old.players.iter().zip(&new.players).any(|(a, b)| {
        if (Player { position_us: 0, ..a.clone() }) != (Player { position_us: 0, ..b.clone() }) {
            return true;
        }
        // Lo que se esperaba que avanzara desde la lectura anterior.
        let expected = if a.state == PlaybackState::Playing {
            a.position_us as f64 + elapsed_ms as f64 * 1000.0 * a.rate
        } else {
            a.position_us as f64
        };
        (b.position_us as f64 - expected).abs() > 2_000_000.0
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::{BufRead, BufReader};
    use std::process::{Child, Command, Stdio};
    use std::sync::{Arc, Mutex};
    use zbus::zvariant::{Array, ObjectPath};

    // ---- interpretar lo que contestan los reproductores (sin D-Bus) ----

    fn ov<'a, T: Into<Value<'a>>>(v: T) -> OwnedValue {
        OwnedValue::try_from(v.into()).unwrap()
    }

    fn map(items: Vec<(&str, OwnedValue)>) -> HashMap<String, OwnedValue> {
        items.into_iter().map(|(k, v)| (k.to_string(), v)).collect()
    }

    fn artists(names: &[&str]) -> OwnedValue {
        let mut array = Array::new(zbus::zvariant::Signature::from_str_unchecked("s"));
        for name in names {
            array.append(Value::from(*name)).unwrap();
        }
        ov(Value::Array(array))
    }

    #[test]
    fn builds_a_player_from_a_typical_answer() {
        let root = map(vec![("Identity", ov("Spotify")), ("DesktopEntry", ov("spotify"))]);
        let player = map(vec![
            ("PlaybackStatus", ov("Playing")),
            ("Position", ov(83_000_000i64)),
            ("Rate", ov(1.0f64)),
            ("CanPlay", ov(true)),
            ("CanPause", ov(true)),
            ("CanGoNext", ov(true)),
            ("CanGoPrevious", ov(false)),
            ("CanSeek", ov(true)),
        ]);
        let metadata = map(vec![
            ("xesam:title", ov("Un título")),
            ("xesam:artist", artists(&["Ana", "Beto"])),
            ("xesam:album", ov("Un álbum")),
            ("mpris:artUrl", ov("https://i.scdn.co/image/abc")),
            ("mpris:length", ov(215_000_000i64)),
            ("mpris:trackid", ov(ObjectPath::try_from("/com/spotify/track/1").unwrap())),
        ]);
        let p = build_player("spotify", &root, &player, &metadata);
        assert_eq!(
            (p.id.as_str(), p.name.as_str(), p.desktop_entry.as_str()),
            ("spotify", "Spotify", "spotify")
        );
        assert_eq!(p.state, PlaybackState::Playing);
        assert_eq!(
            (p.title.as_str(), p.artist.as_str(), p.album.as_str()),
            ("Un título", "Ana, Beto", "Un álbum")
        );
        assert_eq!(p.art_url, "https://i.scdn.co/image/abc");
        assert_eq!((p.length_us, p.position_us, p.rate), (Some(215_000_000), 83_000_000, 1.0));
        assert!(p.can_play && p.can_pause && p.can_next && !p.can_previous && p.can_seek);
    }

    #[test]
    fn is_tolerant_with_what_players_get_wrong() {
        // Un reproductor que casi no dice nada: se usa el nombre del bus y valores neutros.
        let p = build_player("mpv", &HashMap::new(), &HashMap::new(), &HashMap::new());
        assert_eq!(
            (p.name.as_str(), p.state, p.title.as_str(), p.length_us, p.rate),
            ("mpv", PlaybackState::Stopped, "", None, 1.0)
        );
        assert!(!p.can_play && !p.can_seek);

        // La duración con otros tipos (`t`, `i`, texto) y el artista como un solo texto.
        for length in [ov(200_000_000u64), ov(200_000_000i64), ov("200000000"), ov(200_000_000.0f64)] {
            let m = map(vec![("mpris:length", length), ("xesam:artist", ov("Solista"))]);
            let p = build_player("x", &HashMap::new(), &HashMap::new(), &m);
            assert_eq!(p.length_us, Some(200_000_000));
            assert_eq!(p.artist, "Solista");
        }
        // Una duración de 0, negativa o de 2^32 segundos (lo que mandan Firefox y Chromium para una
        // transmisión en vivo; salió de leer un navegador real) no es una duración.
        for length in [ov(0i64), ov(-1i64), ov(4_294_967_296_000_000i64), ov(MAX_LENGTH_US + 1)] {
            let m = map(vec![("mpris:length", length)]);
            assert_eq!(build_player("x", &HashMap::new(), &HashMap::new(), &m).length_us, None);
        }
        // Una pista larguísima pero real (un audiolibro de 40 horas) sí es una duración.
        let long = map(vec![("mpris:length", ov(40i64 * 3600 * 1_000_000))]);
        assert_eq!(
            build_player("x", &HashMap::new(), &HashMap::new(), &long).length_us,
            Some(144_000_000_000)
        );
        // Una posición negativa o una velocidad absurda no pasan.
        let player = map(vec![("Position", ov(-5i64)), ("Rate", ov(0.0f64))]);
        let p = build_player("x", &HashMap::new(), &player, &HashMap::new());
        assert_eq!((p.position_us, p.rate), (0, 1.0));
        // Tipos equivocados: se ignoran, no rompen.
        let m = map(vec![("xesam:title", ov(5u32)), ("xesam:artist", ov(true)), ("mpris:artUrl", ov(1u8))]);
        let p = build_player("x", &HashMap::new(), &HashMap::new(), &m);
        assert_eq!((p.title.as_str(), p.artist.as_str(), p.art_url.as_str()), ("", "", ""));
    }

    #[test]
    fn long_texts_are_cut_and_only_safe_art_urls_pass() {
        let long = "ñ".repeat(5000);
        let m = map(vec![("xesam:title", ov(long.as_str())), ("xesam:album", ov(long.as_str()))]);
        let p = build_player("x", &HashMap::new(), &HashMap::new(), &m);
        assert_eq!(p.title.chars().count(), MAX_TEXT);
        assert_eq!(p.album.chars().count(), MAX_TEXT);
        for ok in ["file:///tmp/a.png", "http://x.org/a.png", "HTTPS://X.ORG/A.PNG"] {
            assert_eq!(clean_art_url(ok), ok);
        }
        for bad in
            ["data:image/png;base64,AAAA", "javascript:alert(1)", "ftp://x/a.png", "/tmp/a.png", "", "x"]
        {
            assert_eq!(clean_art_url(bad), "", "{bad}");
        }
        assert_eq!(clean_art_url(&format!("https://x.org/{}", "a".repeat(2000))), "", "una dirección enorme");
    }

    #[test]
    fn playerctld_and_foreign_names_are_not_players() {
        assert_eq!(is_real_player("org.mpris.MediaPlayer2.spotify"), Some("spotify"));
        assert_eq!(
            is_real_player("org.mpris.MediaPlayer2.firefox.instance_1_2408"),
            Some("firefox.instance_1_2408")
        );
        // `playerctld` reexpone al último reproductor: contarlo duplicaría todo.
        assert_eq!(is_real_player("org.mpris.MediaPlayer2.playerctld"), None);
        assert_eq!(is_real_player("org.mpris.MediaPlayer2."), None);
        assert_eq!(is_real_player("org.freedesktop.Notifications"), None);
        assert_eq!(is_real_player(":1.55"), None);
    }

    fn player(id: &str, name: &str, state: PlaybackState) -> Player {
        Player { id: id.into(), name: name.into(), state, ..Default::default() }
    }

    #[test]
    fn the_active_player_is_the_one_playing_then_paused_then_first() {
        let media = Media {
            available: true,
            players: vec![
                player("a", "A", PlaybackState::Stopped),
                player("b", "B", PlaybackState::Paused),
                player("c", "C", PlaybackState::Playing),
                player("d", "D", PlaybackState::Playing),
            ],
            ..Default::default()
        };
        assert_eq!(media.active().unwrap().id, "c", "el primero que suena");
        let no_playing =
            Media { available: true, players: media.players[..2].to_vec(), ..Default::default() };
        assert_eq!(no_playing.active().unwrap().id, "b", "sin ninguno sonando, uno en pausa");
        let only_stopped =
            Media { available: true, players: media.players[..1].to_vec(), ..Default::default() };
        assert_eq!(only_stopped.active().unwrap().id, "a");
        assert!(Media::default().active().is_none());
    }

    #[test]
    fn players_are_found_by_id_name_or_a_unique_piece() {
        let media = Media {
            available: true,
            players: vec![
                player("spotify", "Spotify", PlaybackState::Playing),
                player("firefox.instance_1_2408", "Mozilla Firefox", PlaybackState::Paused),
                player("firefox.instance_1_9999", "Mozilla Firefox", PlaybackState::Paused),
            ],
            ..Default::default()
        };
        assert_eq!(media.find("spotify").unwrap().id, "spotify");
        assert_eq!(media.find("SPOTIFY").unwrap().id, "spotify", "sin importar mayúsculas");
        assert_eq!(media.find("spot").unwrap().id, "spotify", "un pedazo único");
        assert_eq!(
            media.find("firefox.instance_1_9999").unwrap().id,
            "firefox.instance_1_9999",
            "el id entero"
        );
        foo_i18n::set_language("es");
        let ambiguous = media.find("firefox").unwrap_err().to_string();
        assert!(ambiguous.contains("ambiguo") && ambiguous.contains("instance_1_2408"), "{ambiguous}");
        let missing = media.find("vlc").unwrap_err().to_string();
        assert!(missing.contains("vlc") && missing.contains("spotify"), "dice cuáles hay: {missing}");
        assert!(media.find("  ").is_err());
        assert!(Media::default().find("x").unwrap_err().to_string().contains("ninguno"));
    }

    #[test]
    fn changed_ignores_the_position_that_advances_by_itself_but_not_a_seek() {
        let mut a = player("p", "P", PlaybackState::Playing);
        a.position_us = 10_000_000;
        let old = Media { available: true, players: vec![a.clone()], ..Default::default() };
        // 500 ms después, avanzó medio segundo: nada cambió.
        let mut b = a.clone();
        b.position_us = 10_500_000;
        assert!(!changed(
            &old,
            &Media { available: true, players: vec![b.clone()], ..Default::default() },
            500
        ));
        // Alguien movió la barra 30 s para adelante: cambió.
        b.position_us = 40_000_000;
        assert!(changed(
            &old,
            &Media { available: true, players: vec![b.clone()], ..Default::default() },
            500
        ));
        // …o para atrás.
        b.position_us = 1_000_000;
        assert!(changed(&old, &Media { available: true, players: vec![b], ..Default::default() }, 500));
        // En pausa no avanza: un salto chico ya es notorio… pero hasta 2 s se tolera.
        let mut paused = a.clone();
        paused.state = PlaybackState::Paused;
        let old_paused = Media { available: true, players: vec![paused.clone()], ..Default::default() };
        let mut same = paused.clone();
        same.position_us += 1_500_000;
        assert!(!changed(
            &old_paused,
            &Media { available: true, players: vec![same], ..Default::default() },
            500
        ));
        // Otra pista, otro estado, un reproductor que aparece o se va: cambió.
        let mut other = a.clone();
        other.title = "otra".into();
        assert!(changed(&old, &Media { available: true, players: vec![other], ..Default::default() }, 500));
        let mut stopped = a.clone();
        stopped.state = PlaybackState::Stopped;
        assert!(changed(&old, &Media { available: true, players: vec![stopped], ..Default::default() }, 500));
        assert!(changed(&old, &Media { available: true, players: vec![], ..Default::default() }, 500));
        assert!(changed(&Media::default(), &old, 500));
        assert!(!changed(&old, &old.clone(), 400));
    }

    // ---- un reproductor MPRIS de mentira, en un bus propio ----

    #[derive(Default)]
    struct State {
        shuffle: bool,
        loop_status: String,
        volume: f64,
        raised: bool,
        status: String,
        title: String,
        position: i64,
        /// Las órdenes que recibió, en orden.
        calls: Vec<String>,
        can_seek: bool,
    }

    struct Fake {
        state: Arc<Mutex<State>>,
    }

    #[zbus::interface(name = "org.mpris.MediaPlayer2.Player")]
    impl Fake {
        fn play_pause(&self) {
            let mut s = self.state.lock().unwrap();
            s.status = if s.status == "Playing" { "Paused" } else { "Playing" }.into();
            s.calls.push("PlayPause".into());
        }
        fn play(&self) {
            let mut s = self.state.lock().unwrap();
            s.status = "Playing".into();
            s.calls.push("Play".into());
        }
        fn pause(&self) {
            let mut s = self.state.lock().unwrap();
            s.status = "Paused".into();
            s.calls.push("Pause".into());
        }
        fn stop(&self) {
            self.state.lock().unwrap().calls.push("Stop".into());
        }
        fn next(&self) {
            self.state.lock().unwrap().calls.push("Next".into());
        }
        fn previous(&self) {
            self.state.lock().unwrap().calls.push("Previous".into());
        }
        fn seek(&self, offset: i64) {
            let mut s = self.state.lock().unwrap();
            s.position += offset;
            s.calls.push(format!("Seek({offset})"));
        }
        #[zbus(property)]
        fn playback_status(&self) -> String {
            self.state.lock().unwrap().status.clone()
        }
        #[zbus(property)]
        fn metadata(&self) -> HashMap<String, OwnedValue> {
            let s = self.state.lock().unwrap();
            map(vec![
                ("xesam:title", ov(s.title.as_str())),
                ("xesam:artist", artists(&["Ana"])),
                ("mpris:length", ov(200_000_000i64)),
            ])
        }
        #[zbus(property)]
        fn position(&self) -> i64 {
            self.state.lock().unwrap().position
        }
        #[zbus(property)]
        fn rate(&self) -> f64 {
            1.0
        }
        #[zbus(property)]
        fn can_play(&self) -> bool {
            true
        }
        #[zbus(property)]
        fn can_pause(&self) -> bool {
            true
        }
        #[zbus(property)]
        fn can_go_next(&self) -> bool {
            true
        }
        #[zbus(property)]
        fn can_go_previous(&self) -> bool {
            false
        }
        #[zbus(property)]
        fn can_seek(&self) -> bool {
            self.state.lock().unwrap().can_seek
        }
        #[zbus(property)]
        fn shuffle(&self) -> bool {
            self.state.lock().unwrap().shuffle
        }
        #[zbus(property)]
        fn set_shuffle(&self, on: bool) {
            let mut s = self.state.lock().unwrap();
            s.shuffle = on;
            s.calls.push(format!("Shuffle={on}"));
        }
        #[zbus(property)]
        fn loop_status(&self) -> String {
            self.state.lock().unwrap().loop_status.clone()
        }
        #[zbus(property)]
        fn set_loop_status(&self, mode: String) {
            let mut s = self.state.lock().unwrap();
            s.calls.push(format!("Loop={mode}"));
            s.loop_status = mode;
        }
        #[zbus(property)]
        fn volume(&self) -> f64 {
            self.state.lock().unwrap().volume
        }
        #[zbus(property)]
        fn set_volume(&self, level: f64) {
            let mut s = self.state.lock().unwrap();
            s.volume = level;
            s.calls.push(format!("Volume={level:.2}"));
        }
    }

    struct FakeRoot {
        state: Arc<Mutex<State>>,
    }

    #[zbus::interface(name = "org.mpris.MediaPlayer2")]
    impl FakeRoot {
        fn raise(&self) {
            let mut s = self.state.lock().unwrap();
            s.raised = true;
            s.calls.push("Raise".into());
        }
        #[zbus(property)]
        fn can_raise(&self) -> bool {
            true
        }
        #[zbus(property)]
        fn identity(&self) -> String {
            "Reproductor de prueba".into()
        }
        #[zbus(property)]
        fn desktop_entry(&self) -> String {
            "prueba".into()
        }
    }

    struct TestBus {
        child: Child,
        address: String,
    }

    impl TestBus {
        fn start() -> Option<TestBus> {
            let mut child = Command::new("dbus-daemon")
                .args(["--session", "--nofork", "--print-address=1"])
                .stdout(Stdio::piped())
                .stderr(Stdio::null())
                .spawn()
                .ok()?;
            let mut line = String::new();
            BufReader::new(child.stdout.take()?).read_line(&mut line).ok()?;
            let address = line.trim().to_string();
            (!address.is_empty()).then_some(TestBus { child, address })
        }
    }

    impl Drop for TestBus {
        fn drop(&mut self) {
            let _ = self.child.kill();
            let _ = self.child.wait();
        }
    }

    /// Un reproductor de mentira con ese nombre en el bus; devuelve la conexión (mientras viva, el
    /// reproductor está) y su estado.
    fn serve(bus: &TestBus, name: &str, status: &str, can_seek: bool) -> (Connection, Arc<Mutex<State>>) {
        let state = Arc::new(Mutex::new(State {
            status: status.into(),
            title: format!("Canción de {name}"),
            position: 30_000_000,
            loop_status: "None".into(),
            volume: 0.5,
            can_seek,
            ..Default::default()
        }));
        let conn = ConnectionBuilder::address(bus.address.as_str())
            .unwrap()
            .name(format!("{PREFIX}{name}"))
            .unwrap()
            .serve_at(PATH, FakeRoot { state: Arc::clone(&state) })
            .unwrap()
            .serve_at(PATH, Fake { state: Arc::clone(&state) })
            .unwrap()
            .build()
            .unwrap();
        (conn, state)
    }

    fn calls(state: &Arc<Mutex<State>>) -> Vec<String> {
        state.lock().unwrap().calls.clone()
    }

    #[test]
    fn reads_the_players_on_the_bus_and_skips_playerctld() {
        let Some(bus) = TestBus::start() else { return };
        let (_a, _) = serve(&bus, "zeta", "Paused", true);
        let (_b, _) = serve(&bus, "alfa", "Playing", true);
        // Un duplicado como el de `playerctl`: no tiene que contarse.
        let (_c, _) = serve(&bus, "playerctld", "Playing", true);
        let client = Client::connect_to(&bus.address).unwrap();
        let media = client.read().unwrap();
        assert!(media.available);
        let ids: Vec<&str> = media.players.iter().map(|p| p.id.as_str()).collect();
        assert_eq!(ids, ["alfa", "zeta"], "ordenados y sin playerctld");
        let alfa = &media.players[0];
        assert_eq!((alfa.name.as_str(), alfa.desktop_entry.as_str()), ("Reproductor de prueba", "prueba"));
        assert_eq!(
            (alfa.state, alfa.title.as_str(), alfa.artist.as_str()),
            (PlaybackState::Playing, "Canción de alfa", "Ana")
        );
        assert_eq!((alfa.length_us, alfa.position_us), (Some(200_000_000), 30_000_000));
        assert_eq!(media.active().unwrap().id, "alfa", "el que suena");
        assert_eq!(media.active.as_deref(), Some("alfa"), "y el estado ya lo trae dicho");
    }

    #[test]
    fn controls_the_named_player_or_the_active_one() {
        let Some(bus) = TestBus::start() else { return };
        let (_a, a) = serve(&bus, "quieto", "Paused", true);
        let (_b, b) = serve(&bus, "suena", "Playing", true);
        let client = Client::connect_to(&bus.address).unwrap();

        // Sin nombre: el que suena.
        assert_eq!(client.control(Action::PlayPause, None).unwrap(), "suena");
        assert_eq!(calls(&b), ["PlayPause"]);
        assert!(calls(&a).is_empty());
        // Con nombre (un pedazo alcanza): ese, aunque no sea el activo.
        assert_eq!(client.control(Action::Play, Some("quie")).unwrap(), "quieto");
        assert_eq!(calls(&a), ["Play"]);
        // Cada orden llega con su nombre de método.
        client.control(Action::Pause, Some("quieto")).unwrap();
        client.control(Action::Stop, Some("quieto")).unwrap();
        client.control(Action::Next, Some("quieto")).unwrap();
        assert_eq!(calls(&a), ["Play", "Pause", "Stop", "Next"]);
        // Un nombre que no existe es un error claro y no le manda nada a nadie.
        let err = client.control(Action::Next, Some("vlc")).unwrap_err().to_string();
        assert!(err.contains("vlc") && err.contains("quieto"), "{err}");
        assert_eq!(calls(&a).len(), 4);
    }

    #[test]
    fn refuses_what_the_player_says_it_cannot_do_with_a_clear_message() {
        let Some(bus) = TestBus::start() else { return };
        // `Fake` dice que no puede volver a la anterior (CanGoPrevious = false) ni saltar (can_seek).
        let (_a, a) = serve(&bus, "limitado", "Playing", false);
        let client = Client::connect_to(&bus.address).unwrap();
        foo_i18n::set_language("es");
        let err = client.control(Action::Previous, None).unwrap_err().to_string();
        assert!(err.contains("no puede volver a la anterior"), "{err}");
        let err = client.control(Action::SeekBy(5_000_000), None).unwrap_err().to_string();
        assert!(err.contains("no puede saltar"), "{err}");
        assert!(calls(&a).is_empty(), "no se le mandó nada");
    }

    #[test]
    fn shuffle_repeat_volume_and_raise_are_properties_and_methods_of_the_player() {
        let Some(bus) = TestBus::start() else { return };
        let (_a, a) = serve(&bus, "p", "Playing", true);
        let client = Client::connect_to(&bus.address).unwrap();
        let read = || client.read().unwrap().players.remove(0);
        // Lo que dice el reproductor al leerlo.
        let p = read();
        assert_eq!(
            (p.shuffle, p.loop_status, p.volume, p.can_raise),
            (Some(false), Some(LoopStatus::None), Some(0.5), true)
        );
        // Aleatorio: fijo y alternado.
        client.control(Action::Shuffle(true), None).unwrap();
        assert_eq!(read().shuffle, Some(true));
        client.control(Action::ToggleShuffle, None).unwrap();
        assert_eq!(read().shuffle, Some(false));
        // Repetición: la elegida y el ciclo nada -> lista -> pista -> nada.
        client.control(Action::Loop(LoopStatus::Track), None).unwrap();
        assert_eq!(read().loop_status, Some(LoopStatus::Track));
        client.control(Action::CycleLoop, None).unwrap();
        assert_eq!(read().loop_status, Some(LoopStatus::None));
        client.control(Action::CycleLoop, None).unwrap();
        assert_eq!(read().loop_status, Some(LoopStatus::Playlist));
        // Volumen: se acota a 0..1.
        client.control(Action::Volume(0.8), None).unwrap();
        assert_eq!(read().volume, Some(0.8));
        client.control(Action::Volume(7.0), None).unwrap();
        assert_eq!(read().volume, Some(1.0));
        client.control(Action::Volume(-1.0), None).unwrap();
        assert_eq!(read().volume, Some(0.0));
        client.control(Action::VolumeBy(0.25), None).unwrap();
        client.control(Action::VolumeBy(0.25), None).unwrap();
        assert_eq!(read().volume, Some(0.5));
        client.control(Action::VolumeBy(-2.0), None).unwrap();
        assert_eq!(read().volume, Some(0.0), "no baja de 0");
        // Traer al frente.
        client.control(Action::Raise, None).unwrap();
        assert!(a.lock().unwrap().raised);
        assert!(
            calls(&a).contains(&"Loop=Track".to_string()) && calls(&a).contains(&"Volume=1.00".to_string())
        );
    }

    #[test]
    fn what_the_player_does_not_support_is_refused_clearly() {
        // Sin las propiedades opcionales ni `CanRaise`: nada de esto se le manda.
        foo_i18n::set_language("es");
        let bare = Player { id: "x".into(), name: "X".into(), ..Default::default() };
        let media = Media { available: true, players: vec![bare.clone()], ..Default::default() };
        assert_eq!(media.players[0].shuffle, None);
        for (action, what) in [
            (Action::ToggleShuffle, "aleatorio"),
            (Action::CycleLoop, "repetición"),
            (Action::Volume(0.5), "volumen"),
            (Action::Raise, "ventana"),
        ] {
            // No hace falta bus: se rechaza antes de hablar con el reproductor.
            let Some(bus) = TestBus::start() else { return };
            let conn = Client::connect_to(&bus.address).unwrap();
            let err = send(&conn.conn, "org.mpris.MediaPlayer2.x", &bare, action).unwrap_err().to_string();
            assert!(err.contains(what), "{err}");
        }
    }

    #[test]
    fn loop_modes_cycle_and_parse() {
        let mut mode = LoopStatus::None;
        let mut seen = Vec::new();
        for _ in 0..3 {
            mode = mode.next();
            seen.push(mode);
        }
        assert_eq!(seen, [LoopStatus::Playlist, LoopStatus::Track, LoopStatus::None]);
        assert_eq!(LoopStatus::parse("Playlist"), Some(LoopStatus::Playlist));
        assert_eq!(LoopStatus::parse("playlist"), None);
        assert_eq!(LoopStatus::parse(""), None);
    }

    #[test]
    fn seeking_is_relative_to_where_the_player_is() {
        let Some(bus) = TestBus::start() else { return };
        let (_a, a) = serve(&bus, "p", "Playing", true);
        let client = Client::connect_to(&bus.address).unwrap();
        // Adelantar 10 s: un salto de +10 s.
        client.control(Action::SeekBy(10_000_000), None).unwrap();
        assert_eq!(calls(&a), ["Seek(10000000)"]);
        assert_eq!(a.lock().unwrap().position, 40_000_000);
        // Ir a los 100 s desde los 40 s: un salto de +60 s, que deja la posición en 100 s.
        client.control(Action::SeekTo(100_000_000), None).unwrap();
        assert_eq!(calls(&a).last().unwrap(), "Seek(60000000)");
        assert_eq!(a.lock().unwrap().position, 100_000_000);
        // Volver al principio: un salto negativo.
        client.control(Action::SeekTo(0), None).unwrap();
        assert_eq!(a.lock().unwrap().position, 0);
    }

    #[test]
    fn no_players_is_an_unavailable_error_not_a_panic() {
        let Some(bus) = TestBus::start() else { return };
        let client = Client::connect_to(&bus.address).unwrap();
        let media = client.read().unwrap();
        assert!(media.available && media.players.is_empty());
        let err = client.control(Action::PlayPause, None).unwrap_err();
        assert!(matches!(err, Error::Unavailable(_)), "{err}");
    }

    #[test]
    fn a_player_that_never_answers_does_not_block_the_reading() {
        let Some(bus) = TestBus::start() else { return };
        // Un nombre MPRIS en el bus cuyo dueño no contesta nunca.
        let conn = ConnectionBuilder::address(bus.address.as_str())
            .unwrap()
            .name(format!("{PREFIX}trabado"))
            .unwrap()
            .build()
            .unwrap();
        let (_ok, _) = serve(&bus, "sano", "Playing", true);
        let client = Client::connect_to(&bus.address).unwrap();
        let started = Instant::now();
        let media = client.read().expect("se pudo preguntar qué reproductores hay");
        // El trabado no contesta nunca: se lo espera hasta el límite y no más, y el sano igual aparece.
        assert!(started.elapsed() < READ_TIMEOUT + Duration::from_secs(1), "{:?}", started.elapsed());
        let ids: Vec<&str> = media.players.iter().map(|p| p.id.as_str()).collect();
        assert_eq!(ids, ["sano"], "el que no contesta se saltea y el sano se muestra");
        drop(conn);
    }

    #[test]
    fn no_session_bus_is_an_unavailable_error() {
        let err = Client::connect_to("unix:path=/no/existe/bus").err().unwrap();
        assert!(matches!(err, Error::Unavailable(_)), "{err}");
    }
}
