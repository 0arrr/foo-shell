//! El servicio de D-Bus: `org.freedesktop.Notifications`.
//!
//! [`Server`] es el objeto que ven las aplicaciones (`Notify`, `CloseNotification`...). [`Service`]
//! es lo que usa `food`: arranca el servidor y ofrece lo que el usuario hace desde la UI o el CLI
//! (descartar, apretar un botón, «no molestar»), emitiendo las señales que corresponden
//! (`NotificationClosed`, `ActionInvoked`) para que las aplicaciones se enteren.
//!
//! Nunca se emite una señal con el almacén bloqueado: D-Bus puede tardar y el almacén lo usan los
//! dos lados.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, MutexGuard};

use foo_i18n::t;
use zbus::blocking::{Connection, ConnectionBuilder};
use zbus::zvariant::{OwnedValue, Structure, Value};
use zbus::SignalContext;

use crate::model::{Action, CloseReason, Urgency};
use crate::sound::{self, Sound};
use crate::store::{AppSummary, Closed, NewNotification, Settings, Snapshot, Store};
use crate::{now_ms, png, Error, Result};

/// El nombre de D-Bus que se reserva.
pub const NAME: &str = "org.freedesktop.Notifications";
/// Dónde está el objeto.
pub const PATH: &str = "/org/freedesktop/Notifications";

/// Lo más largo que se acepta de cada texto: protege a la UI de una aplicación que mande
/// megabytes. Se corta por caracteres.
const MAX_APP: usize = 100;
const MAX_SUMMARY: usize = 300;
const MAX_BODY: usize = 4000;
const MAX_LABEL: usize = 60;
const MAX_ACTIONS: usize = 6;

type Settings_ = Arc<dyn Fn() -> Settings + Send + Sync>;
type OnChange = Arc<dyn Fn() + Send + Sync>;

fn lock(store: &Mutex<Store>) -> MutexGuard<'_, Store> {
    store.lock().unwrap_or_else(|e| e.into_inner())
}

fn truncate(text: &str, max: usize) -> String {
    text.chars().take(max).collect()
}

/// Los hints de `Notify` que foo usa, ya interpretados.
#[derive(Debug, Default, PartialEq, Eq)]
struct Hints {
    urgency: Urgency,
    image: String,
    /// `image-path` con un nombre de ícono del tema (`notify-send -i firefox` lo manda así), no una
    /// ruta: va al ícono, no a la imagen (que es siempre la ruta de un archivo).
    image_icon: String,
    category: String,
    desktop_entry: String,
    transient: bool,
    resident: bool,
    progress: Option<u8>,
    action_icons: bool,
    sound: Option<Sound>,
    suppress_sound: bool,
}

/// Un entero con el tipo que sea (`i`, `u`, `x`, `y`...): cada aplicación manda el suyo.
fn int_hint(hints: &HashMap<String, OwnedValue>, key: &str) -> Option<i64> {
    let value: &Value = hints.get(key)?;
    match value {
        Value::I32(n) => Some(i64::from(*n)),
        Value::U32(n) => Some(i64::from(*n)),
        Value::I64(n) => Some(*n),
        Value::U64(n) => i64::try_from(*n).ok(),
        Value::I16(n) => Some(i64::from(*n)),
        Value::U16(n) => Some(i64::from(*n)),
        Value::U8(n) => Some(i64::from(*n)),
        Value::F64(n) if n.is_finite() => Some(*n as i64),
        _ => None,
    }
}

fn text_hint(hints: &HashMap<String, OwnedValue>, key: &str) -> Option<String> {
    let value: &Value = hints.get(key)?;
    <&str>::try_from(value).ok().map(str::to_string)
}

fn bool_hint(hints: &HashMap<String, OwnedValue>, key: &str) -> bool {
    hints.get(key).and_then(|v| bool::try_from(&**v).ok()).unwrap_or(false)
}

/// Un nombre de ícono, una ruta o una dirección `file://`: se deja como ruta o nombre.
fn plain_icon(icon: &str) -> String {
    truncate(icon.strip_prefix("file://").unwrap_or(icon), 1000)
}

/// ¿Es la ruta de un archivo (o un `file://`) y no el nombre de un ícono del tema?
fn is_path(icon: &str) -> bool {
    icon.starts_with('/') || icon.starts_with("file://")
}

/// Escribe los PNG de las imágenes que mandan las aplicaciones.
struct Images {
    dir: PathBuf,
    sequence: AtomicU64,
}

impl Images {
    /// Convierte los píxeles crudos de `image-data` (`(iiibiiay)`: ancho, alto, bytes por fila, si
    /// tiene alfa, bits por canal, canales, datos) en un PNG y devuelve su ruta. `None` si los datos
    /// no tienen sentido: una imagen rota no tiene que romper la notificación.
    fn write(&self, structure: &Structure<'_>) -> Option<String> {
        let fields = structure.fields();
        let int = |at: usize| i32::try_from(fields.get(at)?).ok();
        let (width, height, stride) = (int(0)?, int(1)?, int(2)?);
        let alpha = bool::try_from(fields.get(3)?).ok()?;
        let (bits, channels) = (int(4)?, int(5)?);
        let data: Vec<u8> = Vec::<u8>::try_from(fields.get(6)?.try_clone().ok()?).ok()?;

        if bits != 8 || width <= 0 || height <= 0 || stride <= 0 {
            return None;
        }
        let (width, height, stride, channels) =
            (width as usize, height as usize, stride as usize, channels as usize);
        // La especificación pide 3 canales sin alfa o 4 con alfa.
        if channels != if alpha { 4 } else { 3 } || stride < width.checked_mul(channels)? {
            return None;
        }
        // Las filas pueden traer relleno al final: se copian solo los píxeles.
        let row = width * channels;
        if data.len() < stride.checked_mul(height - 1)?.checked_add(row)? {
            return None;
        }
        let mut pixels = Vec::with_capacity(row.checked_mul(height)?);
        for y in 0..height {
            pixels.extend_from_slice(&data[y * stride..y * stride + row]);
        }
        let png = png::encode(width, height, channels, &pixels)?;
        let path = self.dir.join(format!("{}.png", self.sequence.fetch_add(1, Ordering::Relaxed)));
        std::fs::write(&path, png).ok()?;
        Some(path.display().to_string())
    }
}

/// Interpreta los hints. `image-data` (o sus nombres de versiones viejas) gana sobre `image-path`.
fn parse_hints(hints: &HashMap<String, OwnedValue>, images: &Images) -> Hints {
    let urgency = hints
        .get("urgency")
        .and_then(|v| u8::try_from(&**v).ok())
        .map(Urgency::from_hint)
        .unwrap_or_default();
    let from_data = ["image-data", "image_data", "icon_data"].into_iter().find_map(|key| {
        let structure: &Structure = hints.get(key)?.downcast_ref().ok()?;
        images.write(structure)
    });
    // `image-path` puede ser una ruta o el nombre de un ícono del tema (la especificación acepta los
    // dos). Un nombre no es una imagen: tratarlo como ruta dejaba la tarjeta sin ícono.
    let image_path = ["image-path", "image_path"].into_iter().find_map(|key| text_hint(hints, key));
    let image_icon = match (&from_data, &image_path) {
        (None, Some(p)) if !p.is_empty() && !is_path(p) => truncate(p, 1000),
        _ => String::new(),
    };
    let image =
        from_data.or_else(|| image_path.filter(|p| is_path(p)).map(|p| plain_icon(&p))).unwrap_or_default();
    Hints {
        urgency,
        image,
        image_icon,
        category: truncate(&text_hint(hints, "category").unwrap_or_default(), MAX_APP),
        desktop_entry: truncate(&text_hint(hints, "desktop-entry").unwrap_or_default(), MAX_APP),
        transient: bool_hint(hints, "transient"),
        resident: bool_hint(hints, "resident"),
        // El hint `value` es el porcentaje de una barra de progreso.
        progress: int_hint(hints, "value").map(|v| v.clamp(0, 100) as u8),
        action_icons: bool_hint(hints, "action-icons"),
        sound: text_hint(hints, "sound-file")
            .and_then(|f| sound::clean_file(&f))
            .or_else(|| text_hint(hints, "sound-name").and_then(|n| sound::clean_name(&n))),
        suppress_sound: bool_hint(hints, "suppress-sound"),
    }
}

/// La lista plana `[clave, texto, clave, texto...]` de `Notify` como botones.
fn parse_actions(flat: &[String]) -> Vec<Action> {
    flat.chunks_exact(2)
        .filter(|pair| !pair[0].is_empty())
        .take(MAX_ACTIONS)
        .map(|pair| Action { key: truncate(&pair[0], MAX_APP), label: truncate(&pair[1], MAX_LABEL) })
        .collect()
}

/// El objeto de D-Bus.
struct Server {
    store: Arc<Mutex<Store>>,
    settings: Settings_,
    on_change: OnChange,
    images: Images,
}

#[zbus::interface(name = "org.freedesktop.Notifications")]
impl Server {
    /// Lo que este servidor sabe hacer. `persistence`: las guarda en un historial. `body-hyperlinks`:
    /// la UI abre los enlaces `http`, `https` y `mailto` del cuerpo (ver `markup`). No declara
    /// `body-images` (el marcado de imágenes se descarta) ni `sound`.
    async fn get_capabilities(&self) -> Vec<String> {
        [
            "action-icons",
            "actions",
            "body",
            "body-hyperlinks",
            "body-markup",
            "icon-static",
            "persistence",
            "sound",
        ]
        .map(String::from)
        .to_vec()
    }

    #[allow(clippy::too_many_arguments)]
    async fn notify(
        &self,
        #[zbus(signal_context)] ctxt: SignalContext<'_>,
        app_name: String,
        replaces_id: u32,
        app_icon: String,
        summary: String,
        body: String,
        actions: Vec<String>,
        hints: HashMap<String, OwnedValue>,
        expire_timeout: i32,
    ) -> u32 {
        let hints = parse_hints(&hints, &self.images);
        let new = NewNotification {
            app: truncate(&app_name, MAX_APP),
            replaces_id,
            // El ícono de la imagen (`image-path` con un nombre) gana sobre el de la aplicación, como
            // la imagen gana sobre el ícono.
            icon: if hints.image_icon.is_empty() { plain_icon(&app_icon) } else { hints.image_icon },
            image: hints.image,
            summary: truncate(&summary, MAX_SUMMARY),
            body: truncate(&body, MAX_BODY),
            actions: parse_actions(&actions),
            urgency: hints.urgency,
            expire_timeout,
            category: hints.category,
            desktop_entry: hints.desktop_entry,
            transient: hints.transient,
            resident: hints.resident,
            progress: hints.progress,
            action_icons: hints.action_icons,
            sound: hints.sound,
            suppress_sound: hints.suppress_sound,
        };
        let settings = (self.settings)();
        let sent = lock(&self.store).notify(new, &settings, now_ms());
        if let Some(sound) = &sent.sound {
            sound::play(sound, &sound::Env::system(), settings.sound_volume);
        }
        for closed in &sent.closed {
            let _ = Self::notification_closed(&ctxt, closed.id, closed.reason.code()).await;
        }
        (self.on_change)();
        sent.id
    }

    async fn close_notification(&self, #[zbus(signal_context)] ctxt: SignalContext<'_>, id: u32) {
        let existed = lock(&self.store).close(id);
        if existed {
            let _ = Self::notification_closed(&ctxt, id, CloseReason::Closed.code()).await;
            (self.on_change)();
        }
    }

    async fn get_server_information(&self) -> (String, String, String, String) {
        ("foo".into(), "foo".into(), env!("CARGO_PKG_VERSION").into(), "1.2".into())
    }

    #[zbus(signal)]
    async fn notification_closed(ctxt: &SignalContext<'_>, id: u32, reason: u32) -> zbus::Result<()>;

    #[zbus(signal)]
    async fn action_invoked(ctxt: &SignalContext<'_>, id: u32, action_key: String) -> zbus::Result<()>;
}

/// El servidor andando. Lo crea `food` y lo usa para todo lo que viene del usuario.
pub struct Service {
    connection: Connection,
    store: Arc<Mutex<Store>>,
    settings: Settings_,
    on_change: OnChange,
}

impl Service {
    /// Reserva `org.freedesktop.Notifications` en el bus de la sesión (o en `address`, para
    /// probar contra un bus propio) y empieza a recibir notificaciones. Falla con
    /// [`Error::Unavailable`] si otro programa ya tiene el nombre (otro servidor de notificaciones)
    /// o no hay bus.
    ///
    /// `on_change` se llama cada vez que cambia algo. `image_dir` es donde se dejan los PNG de las
    /// imágenes: se vacía al arrancar.
    pub fn start(
        address: Option<&str>,
        store: Arc<Mutex<Store>>,
        settings: Arc<dyn Fn() -> Settings + Send + Sync>,
        on_change: Arc<dyn Fn() + Send + Sync>,
        image_dir: &Path,
    ) -> Result<Service> {
        let _ = std::fs::remove_dir_all(image_dir);
        std::fs::create_dir_all(image_dir).map_err(|e| {
            let (path, reason) = (image_dir.display().to_string(), e.to_string());
            Error::Unavailable(t!("notify-dir-create-failed", path = path, reason = reason))
        })?;
        let server = Server {
            store: Arc::clone(&store),
            settings: Arc::clone(&settings),
            on_change: Arc::clone(&on_change),
            images: Images { dir: image_dir.to_path_buf(), sequence: AtomicU64::new(1) },
        };
        let builder = match address {
            Some(address) => ConnectionBuilder::address(address),
            None => ConnectionBuilder::session(),
        };
        let connection = builder
            .and_then(|b| b.name(NAME))
            .and_then(|b| b.serve_at(PATH, server))
            .and_then(|b| b.build())
            .map_err(|e| match e {
                zbus::Error::NameTaken => Error::Unavailable(t!("notify-name-taken", name = NAME)),
                other => Error::Unavailable(t!("notify-register-failed", reason = other.to_string())),
            })?;
        Ok(Service { connection, store, settings, on_change })
    }

    /// El estado, para la UI, con dónde van las tarjetas según la configuración.
    pub fn snapshot(&self) -> Snapshot {
        let position = (self.settings)().position;
        Snapshot { position, ..lock(&self.store).snapshot() }
    }

    /// Las aplicaciones que notificaron (y las silenciadas), para la configuración.
    pub fn apps(&self) -> Vec<AppSummary> {
        let settings = (self.settings)();
        lock(&self.store).apps(&settings)
    }

    pub fn dnd(&self) -> bool {
        lock(&self.store).dnd()
    }

    /// Activa o desactiva «no molestar». Devuelve si cambió.
    pub fn set_dnd(&self, on: bool) -> bool {
        let changed = lock(&self.store).set_dnd(on);
        if changed {
            (self.on_change)();
        }
        changed
    }

    /// Una notificación que no viene de D-Bus sino de foo (`foo notify send`). Devuelve su
    /// identificador.
    pub fn send(&self, new: NewNotification) -> u32 {
        let settings = (self.settings)();
        let sent = lock(&self.store).notify(new, &settings, now_ms());
        if let Some(sound) = &sent.sound {
            sound::play(sound, &sound::Env::system(), settings.sound_volume);
        }
        self.emit_closed(&sent.closed);
        (self.on_change)();
        sent.id
    }

    /// El mouse está encima de una tarjeta (`on`) o se fue (`!on`): mientras está encima no
    /// vence. Devuelve si la notificación existe.
    pub fn hold(&self, id: u32, on: bool) -> bool {
        lock(&self.store).hold(id, on, now_ms())
    }

    /// El usuario descartó una notificación. Devuelve si existía.
    pub fn dismiss(&self, id: u32) -> bool {
        let existed = lock(&self.store).close(id);
        if existed {
            self.emit_closed(&[Closed { id, reason: CloseReason::Dismissed }]);
            (self.on_change)();
        }
        existed
    }

    /// El usuario descartó todas. Devuelve cuántas eran.
    pub fn clear(&self) -> usize {
        let ids = lock(&self.store).clear();
        let closed: Vec<Closed> =
            ids.iter().map(|&id| Closed { id, reason: CloseReason::Dismissed }).collect();
        self.emit_closed(&closed);
        if !ids.is_empty() {
            (self.on_change)();
        }
        ids.len()
    }

    /// El usuario apretó el botón `key` de la notificación `id`: se le avisa a la aplicación
    /// (`ActionInvoked`) y, salvo que sea residente, se descarta.
    pub fn invoke(&self, id: u32, key: &str) -> Result<()> {
        let dismissed = lock(&self.store).invoke(id, key)?;
        let _ = self.connection.emit_signal(None::<&str>, PATH, NAME, "ActionInvoked", &(id, key));
        if dismissed {
            self.emit_closed(&[Closed { id, reason: CloseReason::Dismissed }]);
        }
        (self.on_change)();
        Ok(())
    }

    /// Hay que llamarlo seguido (varias veces por segundo): hace pasar al historial las tarjetas
    /// que vencieron y se lo avisa a las aplicaciones.
    pub fn tick(&self) {
        let expired = lock(&self.store).tick(now_ms());
        if !expired.is_empty() {
            self.emit_closed(&expired);
            (self.on_change)();
        }
    }

    fn emit_closed(&self, closed: &[Closed]) {
        for c in closed {
            let _ = self.connection.emit_signal(
                None::<&str>,
                PATH,
                NAME,
                "NotificationClosed",
                &(c.id, c.reason.code()),
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::{BufRead, BufReader};
    use std::process::{Child, Command, Stdio};
    use std::sync::atomic::AtomicUsize;
    use std::sync::mpsc;
    use std::time::Duration;
    use zbus::blocking::Proxy;
    use zbus::zvariant::StructureBuilder;

    fn temp_dir(name: &str) -> PathBuf {
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        let n = NEXT.fetch_add(1, Ordering::SeqCst);
        let dir = std::env::temp_dir().join(format!("foo-notify-srv-test-{}-{n}-{name}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    // ---- hints e imágenes (sin D-Bus) ----

    fn images(name: &str) -> Images {
        Images { dir: temp_dir(name), sequence: AtomicU64::new(1) }
    }

    fn value<'a, T: Into<Value<'a>>>(v: T) -> OwnedValue {
        OwnedValue::try_from(v.into()).unwrap()
    }

    fn image_data(
        w: i32,
        h: i32,
        stride: i32,
        alpha: bool,
        bits: i32,
        channels: i32,
        data: Vec<u8>,
    ) -> OwnedValue {
        let s = StructureBuilder::new()
            .add_field(w)
            .add_field(h)
            .add_field(stride)
            .add_field(alpha)
            .add_field(bits)
            .add_field(channels)
            .add_field(data)
            .build();
        OwnedValue::try_from(Value::Structure(s)).unwrap()
    }

    #[test]
    fn parses_progress_action_icons_and_sound_hints_leniently() {
        let img = images("hints2");
        // `value` con cualquier tipo entero, acotado a 0..100.
        for (raw, expected) in [
            (value(42i32), 42u8),
            (value(7u32), 7),
            (value(55i64), 55),
            (value(250i32), 100),
            (value(-5i32), 0),
        ] {
            let mut hints = HashMap::new();
            hints.insert("value".to_string(), raw);
            assert_eq!(parse_hints(&hints, &img).progress, Some(expected));
        }
        let mut wrong = HashMap::new();
        wrong.insert("value".to_string(), value("mucho"));
        assert_eq!(parse_hints(&wrong, &img).progress, None);
        assert_eq!(parse_hints(&HashMap::new(), &img).progress, None);
        // Íconos en los botones y sonido.
        let mut hints = HashMap::new();
        hints.insert("action-icons".to_string(), value(true));
        hints.insert("sound-name".to_string(), value("message-new-instant"));
        hints.insert("suppress-sound".to_string(), value(true));
        let parsed = parse_hints(&hints, &img);
        assert!(parsed.action_icons && parsed.suppress_sound);
        assert_eq!(parsed.sound, Some(Sound::Name("message-new-instant".into())));
        // Un nombre con ruta y un archivo que no existe se descartan.
        let mut bad = HashMap::new();
        bad.insert("sound-name".to_string(), value("../../etc/passwd"));
        bad.insert("sound-file".to_string(), value("/no/existe.ogg"));
        assert_eq!(parse_hints(&bad, &img).sound, None);
    }

    #[test]
    fn parses_the_hints_foo_uses() {
        let img = images("hints");
        let mut hints = HashMap::new();
        hints.insert("urgency".to_string(), value(2u8));
        hints.insert("category".to_string(), value("email.arrived"));
        hints.insert("desktop-entry".to_string(), value("thunderbird"));
        hints.insert("transient".to_string(), value(true));
        hints.insert("image-path".to_string(), value("file:///tmp/avatar.png"));
        let parsed = parse_hints(&hints, &img);
        assert_eq!(
            parsed,
            Hints {
                urgency: Urgency::Critical,
                image: "/tmp/avatar.png".into(),
                category: "email.arrived".into(),
                desktop_entry: "thunderbird".into(),
                transient: true,
                resident: false,
                ..Hints::default()
            }
        );
        // Sin hints, todo por defecto; una urgencia rara es normal; un hint del tipo equivocado no rompe.
        assert_eq!(parse_hints(&HashMap::new(), &img), Hints::default());
        // `image-path` con un nombre de ícono (lo que manda `notify-send -i firefox`) no es una imagen.
        let mut named = HashMap::new();
        named.insert("image-path".to_string(), value("firefox"));
        let parsed = parse_hints(&named, &img);
        assert_eq!((parsed.image.as_str(), parsed.image_icon.as_str()), ("", "firefox"));
        let mut odd = HashMap::new();
        odd.insert("urgency".to_string(), value(9u8));
        odd.insert("transient".to_string(), value("sí"));
        odd.insert("category".to_string(), value(5u32));
        let parsed = parse_hints(&odd, &img);
        assert_eq!(
            (parsed.urgency, parsed.transient, parsed.category.as_str()),
            (Urgency::Normal, false, "")
        );
    }

    #[test]
    fn image_data_becomes_a_png_file() {
        let img = images("png");
        // 2 × 2 RGBA con 2 bytes de relleno al final de cada fila (stride 10).
        let mut data = Vec::new();
        for y in 0..2u8 {
            for x in 0..2u8 {
                data.extend_from_slice(&[x * 100, y * 100, 7, 255]);
            }
            data.extend_from_slice(&[0xaa, 0xbb]);
        }
        let mut hints = HashMap::new();
        hints.insert("image-data".to_string(), image_data(2, 2, 10, true, 8, 4, data));
        let path = parse_hints(&hints, &img).image;
        assert!(path.starts_with(img.dir.to_str().unwrap()) && path.ends_with(".png"), "{path}");
        let bytes = std::fs::read(&path).unwrap();
        assert_eq!(&bytes[..8], b"\x89PNG\r\n\x1a\n");
        // image-data gana sobre image-path.
        hints.insert("image-path".to_string(), value("/tmp/otra.png"));
        assert_ne!(parse_hints(&hints, &img).image, "/tmp/otra.png");
    }

    #[test]
    fn broken_image_data_is_ignored_not_fatal() {
        let img = images("broken");
        let cases = [
            image_data(2, 2, 8, true, 16, 4, vec![0; 16]), // 16 bits por canal
            image_data(2, 2, 8, true, 8, 3, vec![0; 16]),  // alfa con 3 canales
            image_data(2, 2, 6, false, 8, 3, vec![0; 11]), // RGB de 2 × 2 necesita 12 bytes y trae 11
            image_data(2, 2, 4, true, 8, 4, vec![0; 16]),  // el stride es menor que una fila
            image_data(2, 2, 8, true, 8, 4, vec![0; 3]),   // faltan datos
            image_data(0, 2, 8, true, 8, 4, vec![]),       // sin ancho
            image_data(-1, 2, 8, true, 8, 4, vec![0; 16]), // medidas negativas
            image_data(5000, 5000, 20_000, true, 8, 4, vec![0; 16]), // enorme y sin datos
            image_data(i32::MAX, i32::MAX, i32::MAX, true, 8, 4, vec![0; 16]), // desborda al multiplicar
        ];
        for bad in cases {
            let mut hints = HashMap::new();
            hints.insert("image-data".to_string(), bad);
            assert_eq!(parse_hints(&hints, &img).image, "");
        }
        // Y un hint de imagen que no es una estructura tampoco.
        let mut hints = HashMap::new();
        hints.insert("image-data".to_string(), value("no soy una imagen"));
        assert_eq!(parse_hints(&hints, &img).image, "");
        assert_eq!(std::fs::read_dir(&img.dir).unwrap().count(), 0, "no queda nada escrito");
    }

    #[test]
    fn actions_come_as_pairs_and_are_limited() {
        let flat: Vec<String> = ["default", "Abrir", "snooze", "Posponer"].map(String::from).to_vec();
        assert_eq!(
            parse_actions(&flat),
            [
                Action { key: "default".into(), label: "Abrir".into() },
                Action { key: "snooze".into(), label: "Posponer".into() }
            ]
        );
        // Un cabo suelto, una clave vacía y de más se descartan.
        assert_eq!(parse_actions(&["solo".to_string()]).len(), 0);
        assert_eq!(parse_actions(&["".to_string(), "x".to_string()]).len(), 0);
        let many: Vec<String> = (0..40).map(|i| i.to_string()).collect();
        assert_eq!(parse_actions(&many).len(), MAX_ACTIONS);
        // Los textos largos se cortan.
        let long = vec!["k".to_string(), "x".repeat(500)];
        assert_eq!(parse_actions(&long)[0].label.chars().count(), MAX_LABEL);
    }

    // ---- el servicio real, contra un bus de D-Bus propio ----

    /// Un `dbus-daemon` de sesión propio para el test: no toca el bus del usuario. `None` si no
    /// hay `dbus-daemon` (el test se saltea).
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

    fn start_service(bus: &TestBus, name: &str) -> (Service, Arc<AtomicUsize>) {
        let changes = Arc::new(AtomicUsize::new(0));
        let counter = Arc::clone(&changes);
        let service = Service::start(
            Some(&bus.address),
            Arc::new(Mutex::new(Store::default())),
            Arc::new(Settings::default),
            Arc::new(move || {
                counter.fetch_add(1, Ordering::SeqCst);
            }),
            &temp_dir(name),
        )
        .expect("el servicio arranca");
        (service, changes)
    }

    fn client(bus: &TestBus) -> Connection {
        ConnectionBuilder::address(bus.address.as_str()).unwrap().build().unwrap()
    }

    /// Llama a `Notify` como lo haría una aplicación.
    fn notify(
        conn: &Connection,
        summary: &str,
        replaces: u32,
        actions: Vec<&str>,
        hints: HashMap<&str, Value<'_>>,
    ) -> u32 {
        let proxy = Proxy::new(conn, NAME, PATH, NAME).unwrap();
        proxy
            .call(
                "Notify",
                &("prueba", replaces, "dialog-information", summary, "cuerpo", actions, hints, -1i32),
            )
            .unwrap()
    }

    /// Escucha una señal en otro hilo y devuelve un canal con lo que llegue.
    fn listen<T: for<'de> serde::Deserialize<'de> + zbus::zvariant::Type + Send + 'static>(
        bus: &TestBus,
        signal: &'static str,
    ) -> mpsc::Receiver<T> {
        let (tx, rx) = mpsc::channel();
        let listener = client(bus);
        let (ready_tx, ready_rx) = mpsc::channel();
        std::thread::spawn(move || {
            let proxy = Proxy::new(&listener, NAME, PATH, NAME).unwrap();
            let signals = proxy.receive_signal(signal).unwrap();
            ready_tx.send(()).unwrap();
            for message in signals {
                if let Ok(body) = message.body().deserialize::<T>() {
                    if tx.send(body).is_err() {
                        break;
                    }
                }
            }
        });
        ready_rx.recv_timeout(Duration::from_secs(5)).unwrap();
        rx
    }

    #[test]
    fn answers_the_basic_calls_of_the_spec() {
        let Some(bus) = TestBus::start() else { return };
        let (service, _) = start_service(&bus, "basic");
        let conn = client(&bus);
        let proxy = Proxy::new(&conn, NAME, PATH, NAME).unwrap();

        let info: (String, String, String, String) = proxy.call("GetServerInformation", &()).unwrap();
        assert_eq!((info.0.as_str(), info.1.as_str(), info.3.as_str()), ("foo", "foo", "1.2"));
        let caps: Vec<String> = proxy.call("GetCapabilities", &()).unwrap();
        for needed in
            ["action-icons", "actions", "body", "body-hyperlinks", "body-markup", "persistence", "sound"]
        {
            assert!(caps.iter().any(|c| c == needed), "falta {needed}: {caps:?}");
        }
        // Lo que NO hace, no lo declara: las aplicaciones mandarían cosas que se descartan.
        assert!(!caps.iter().any(|c| c == "body-images"), "no debería declarar body-images");

        let first = notify(&conn, "uno", 0, vec!["default", "Abrir"], HashMap::new());
        let second = notify(&conn, "dos", 0, vec![], HashMap::new());
        assert_eq!((first, second), (1, 2));
        let snapshot = service.snapshot();
        assert_eq!(snapshot.items.len(), 2);
        assert_eq!(snapshot.items[1].summary, "uno");
        assert_eq!(snapshot.items[1].actions[0].key, "default");
        assert_eq!(snapshot.items[1].icon, "dialog-information");
        // Reemplazar conserva el identificador.
        assert_eq!(notify(&conn, "uno, otra vez", first, vec![], HashMap::new()), first);
        assert_eq!(service.snapshot().items.len(), 2);
        // `notify-send -i firefox` manda el nombre en `image-path`: queda como ícono, no como imagen
        // (antes la UI lo abría como el archivo `file://firefox` y la tarjeta quedaba sin ícono).
        let mut hints = HashMap::new();
        hints.insert("image-path", Value::from("firefox"));
        let named = notify(&conn, "con ícono", 0, vec![], hints);
        let item = service.snapshot().items.into_iter().find(|i| i.id == named).unwrap();
        assert_eq!((item.icon.as_str(), item.image.as_str()), ("firefox", ""));
    }

    #[test]
    fn closing_from_either_side_emits_notification_closed_with_the_right_reason() {
        let Some(bus) = TestBus::start() else { return };
        let (service, changes) = start_service(&bus, "closed");
        let conn = client(&bus);
        let closed = listen::<(u32, u32)>(&bus, "NotificationClosed");

        // La aplicación la cierra: motivo 3.
        let a = notify(&conn, "a", 0, vec![], HashMap::new());
        let proxy = Proxy::new(&conn, NAME, PATH, NAME).unwrap();
        let _: () = proxy.call("CloseNotification", &(a,)).unwrap();
        assert_eq!(closed.recv_timeout(Duration::from_secs(5)).unwrap(), (a, 3));
        // Cerrar algo que ya no existe no es un error ni emite nada.
        let _: () = proxy.call("CloseNotification", &(a,)).unwrap();

        // El usuario la descarta: motivo 2.
        let b = notify(&conn, "b", 0, vec![], HashMap::new());
        assert!(service.dismiss(b));
        assert_eq!(closed.recv_timeout(Duration::from_secs(5)).unwrap(), (b, 2));
        assert!(!service.dismiss(b));
        assert!(changes.load(Ordering::SeqCst) >= 4, "cada cambio avisa");
        assert!(closed.recv_timeout(Duration::from_millis(300)).is_err(), "no sobran señales");
    }

    #[test]
    fn invoking_an_action_tells_the_application_and_then_closes_it() {
        let Some(bus) = TestBus::start() else { return };
        let (service, _) = start_service(&bus, "action");
        let conn = client(&bus);
        let invoked = listen::<(u32, String)>(&bus, "ActionInvoked");
        let closed = listen::<(u32, u32)>(&bus, "NotificationClosed");

        let id = notify(&conn, "x", 0, vec!["default", "Abrir"], HashMap::new());
        assert!(service.invoke(id, "nope").is_err());
        service.invoke(id, "default").unwrap();
        assert_eq!(invoked.recv_timeout(Duration::from_secs(5)).unwrap(), (id, "default".to_string()));
        assert_eq!(closed.recv_timeout(Duration::from_secs(5)).unwrap(), (id, 2));
        assert!(service.snapshot().items.is_empty());
    }

    #[test]
    fn expiry_closes_with_reason_one_and_keeps_the_history() {
        let Some(bus) = TestBus::start() else { return };
        let changes = Arc::new(AtomicUsize::new(0));
        let counter = Arc::clone(&changes);
        let service = Service::start(
            Some(&bus.address),
            Arc::new(Mutex::new(Store::default())),
            Arc::new(|| Settings { timeout_ms: 50, ..Settings::default() }),
            Arc::new(move || {
                counter.fetch_add(1, Ordering::SeqCst);
            }),
            &temp_dir("expiry"),
        )
        .unwrap();
        let conn = client(&bus);
        let closed = listen::<(u32, u32)>(&bus, "NotificationClosed");
        let id = notify(&conn, "se va", 0, vec![], HashMap::new());
        std::thread::sleep(Duration::from_millis(120));
        service.tick();
        assert_eq!(closed.recv_timeout(Duration::from_secs(5)).unwrap(), (id, 1));
        let item = &service.snapshot().items[0];
        assert!(!item.popup, "deja de ser tarjeta");
        service.tick();
        assert!(closed.recv_timeout(Duration::from_millis(300)).is_err(), "avisa una sola vez");
    }

    #[test]
    fn a_second_server_on_the_same_bus_is_refused_with_a_clear_error() {
        foo_i18n::set_language("es");
        let Some(bus) = TestBus::start() else { return };
        let (_first, _) = start_service(&bus, "first");
        let second = Service::start(
            Some(&bus.address),
            Arc::new(Mutex::new(Store::default())),
            Arc::new(Settings::default),
            Arc::new(|| {}),
            &temp_dir("second"),
        );
        match second {
            Err(Error::Unavailable(message)) => assert!(message.contains("otro programa"), "{message}"),
            other => panic!("tenía que fallar con Unavailable: {:?}", other.is_ok()),
        }
    }

    #[test]
    fn images_sent_over_dbus_are_written_and_removed_with_the_notification() {
        let Some(bus) = TestBus::start() else { return };
        let dir = temp_dir("dbus-image");
        let service = Service::start(
            Some(&bus.address),
            Arc::new(Mutex::new(Store::new(Some(dir.clone())))),
            Arc::new(Settings::default),
            Arc::new(|| {}),
            &dir,
        )
        .unwrap();
        let conn = client(&bus);
        let data = image_data(1, 1, 4, true, 8, 4, vec![255, 0, 0, 255]);
        let mut hints = HashMap::new();
        hints.insert("image-data", Value::from(data.try_clone().unwrap()));
        let id = notify(&conn, "con foto", 0, vec![], hints);
        let image = service.snapshot().items[0].image.clone();
        assert!(Path::new(&image).exists(), "{image}");
        service.dismiss(id);
        assert!(!Path::new(&image).exists(), "se borra al descartar");
    }
}
