//! La lógica de las notificaciones, sin D-Bus: se prueba a fondo y no depende de ningún bus.
//!
//! El [`Store`] guarda las notificaciones (las más nuevas al final) y decide qué se muestra como
//! tarjeta, cuándo vence, qué pasa con «no molestar» y cuándo se descartan las más viejas. No
//! emite señales ni toca la UI: devuelve lo que cambió y quien lo llama (el [`crate::Service`])
//! avisa.

use std::path::PathBuf;

use foo_i18n::t;
use serde::Serialize;

use crate::model::{Action, CloseReason, Notification, Urgency};
use crate::sound::Sound;
use crate::{Error, Result};

/// Lo mínimo que le queda a una tarjeta después de soltarla (el mouse se fue): para poder terminar
/// de leerla.
pub const MIN_AFTER_HOLD_MS: u64 = 2000;

/// Cómo se comporta el almacén. Sale de la configuración (`notifications.*`).
#[derive(Debug, Clone)]
pub struct Settings {
    /// Cuánto se muestra una notificación normal, en milisegundos.
    pub timeout_ms: u64,
    /// Cuánto se muestra una de urgencia baja.
    pub low_timeout_ms: u64,
    /// Cuántas se guardan en el historial como máximo.
    pub history_max: usize,
    /// Cuántas tarjetas se muestran a la vez como máximo.
    pub max_popups: usize,
    /// Suena el sonido que pide la notificación.
    pub sound: bool,
    /// Volumen del sonido, de 0 a 100.
    pub sound_volume: u8,
    /// El sonido de las notificaciones que no piden uno (las de urgencia baja no suenan).
    pub default_sound: Option<Sound>,
    /// Con «no molestar», las críticas se muestran igual.
    pub critical_in_dnd: bool,
    /// Aplicaciones silenciadas (nombre o `.desktop`, sin distinguir mayúsculas): lo suyo va directo
    /// al historial, sin tarjeta ni sonido.
    pub muted_apps: Vec<String>,
    /// Dónde dibuja la UI las tarjetas (`top-right`, `top-center`...): solo se pasa al estado.
    pub position: String,
}

impl Settings {
    /// La aplicación está silenciada.
    pub fn is_muted(&self, app: &str, desktop_entry: &str) -> bool {
        let same = |a: &str, b: &str| !b.trim().is_empty() && a.trim().eq_ignore_ascii_case(b.trim());
        self.muted_apps.iter().any(|m| same(m, app) || same(m, desktop_entry))
    }
}

impl Default for Settings {
    fn default() -> Self {
        Settings {
            timeout_ms: 7000,
            low_timeout_ms: 4000,
            history_max: 100,
            max_popups: 4,
            sound: true,
            sound_volume: 100,
            default_sound: None,
            critical_in_dnd: true,
            muted_apps: Vec::new(),
            position: DEFAULT_POSITION.to_string(),
        }
    }
}

/// Dónde van las tarjetas si la configuración no dice otra cosa.
pub const DEFAULT_POSITION: &str = "top-right";

/// Lo que manda una aplicación en `Notify`, ya interpretado.
#[derive(Debug, Clone, Default)]
pub struct NewNotification {
    pub app: String,
    /// Si no es 0 y existe, esa notificación se reemplaza (y conserva su identificador).
    pub replaces_id: u32,
    pub icon: String,
    pub image: String,
    pub summary: String,
    pub body: String,
    pub actions: Vec<Action>,
    pub urgency: Urgency,
    /// `expire_timeout` de la especificación: milisegundos, 0 si no vence, negativo si decide el
    /// servidor.
    pub expire_timeout: i32,
    pub category: String,
    pub desktop_entry: String,
    pub transient: bool,
    pub resident: bool,
    pub progress: Option<u8>,
    pub action_icons: bool,
    /// El sonido que pide (`sound-name` o `sound-file`).
    pub sound: Option<Sound>,
    /// La aplicación pidió que no suene nada (`suppress-sound`).
    pub suppress_sound: bool,
}

/// Una notificación que se cerró, y por qué (para avisarle a la aplicación).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Closed {
    pub id: u32,
    pub reason: CloseReason,
}

/// Lo que pasó al recibir una notificación.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Sent {
    /// El identificador que se le devuelve a la aplicación.
    pub id: u32,
    /// Las que hubo que cerrar para hacer lugar (se pasaron del tope del historial).
    pub closed: Vec<Closed>,
    /// El sonido que hay que tocar: solo si la tarjeta se muestra, es nueva (un reemplazo, por
    /// ejemplo una barra de progreso que avanza, no vuelve a sonar) y la aplicación no lo suprimió.
    pub sound: Option<Sound>,
}

/// El estado completo, como lo ve la UI: `foo notify list --json`.
#[derive(Debug, Clone, Serialize)]
pub struct Snapshot {
    /// Hay un servidor de notificaciones de foo andando (si no, otro programa ocupa el nombre de
    /// D-Bus y no llega nada).
    pub available: bool,
    /// «No molestar»: las que no son críticas no se muestran como tarjeta, pero se guardan.
    pub dnd: bool,
    /// Las más nuevas primero.
    pub items: Vec<Notification>,
    /// Dónde se dibujan las tarjetas: `top-left`, `top-center`, `top-right`, `bottom-left` o
    /// `bottom-right` (la clave `notifications.position`).
    pub position: String,
}

/// Una aplicación que mandó notificaciones: `foo notify apps --json`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct AppSummary {
    /// El nombre con que se presenta (`Telegram`); es lo que se le pasa a `foo notify mute`.
    pub app: String,
    /// El ícono de su notificación más nueva que tenga uno (vacío si ninguna).
    pub icon: String,
    /// Cuántas notificaciones suyas hay en el historial.
    pub count: usize,
    /// Cuándo llegó la más nueva, en milisegundos desde 1970. `null` si no hay ninguna (una
    /// aplicación silenciada de antes).
    pub last: Option<u64>,
    /// Está silenciada.
    pub muted: bool,
}

/// Las notificaciones.
#[derive(Debug)]
pub struct Store {
    /// De la más vieja a la más nueva.
    items: Vec<Notification>,
    next_id: u32,
    dnd: bool,
    /// Dónde están los PNG de las imágenes: se borran cuando se cierra la notificación.
    image_dir: Option<PathBuf>,
}

impl Default for Store {
    fn default() -> Self {
        Store::new(None)
    }
}

impl Store {
    pub fn new(image_dir: Option<PathBuf>) -> Store {
        Store { items: Vec::new(), next_id: 1, dnd: false, image_dir }
    }

    pub fn dnd(&self) -> bool {
        self.dnd
    }

    /// Activa o desactiva «no molestar». Devuelve si cambió.
    pub fn set_dnd(&mut self, on: bool) -> bool {
        let changed = self.dnd != on;
        self.dnd = on;
        changed
    }

    pub fn get(&self, id: u32) -> Option<&Notification> {
        self.items.iter().find(|n| n.id == id)
    }

    /// El estado para la UI: las más nuevas primero.
    pub fn snapshot(&self) -> Snapshot {
        Snapshot {
            available: true,
            dnd: self.dnd,
            items: self.items.iter().rev().cloned().collect(),
            position: DEFAULT_POSITION.to_string(),
        }
    }

    /// Las aplicaciones del historial, la que notificó último primero, con las silenciadas que no
    /// tienen nada en el historial al final (para poder quitarles el silencio).
    pub fn apps(&self, settings: &Settings) -> Vec<AppSummary> {
        let mut apps: Vec<AppSummary> = Vec::new();
        // De la más nueva a la más vieja: el ícono es el de la más nueva que tenga uno.
        for n in self.items.iter().rev() {
            match apps.iter_mut().find(|a| a.app.eq_ignore_ascii_case(&n.app)) {
                Some(a) => {
                    a.count += 1;
                    a.muted |= settings.is_muted(&n.app, &n.desktop_entry);
                    if a.icon.is_empty() {
                        a.icon = n.icon.clone();
                    }
                }
                None => apps.push(AppSummary {
                    app: n.app.clone(),
                    icon: n.icon.clone(),
                    count: 1,
                    last: Some(n.time_ms),
                    muted: settings.is_muted(&n.app, &n.desktop_entry),
                }),
            }
        }
        for name in &settings.muted_apps {
            if !apps.iter().any(|a| a.app.eq_ignore_ascii_case(name.trim())) {
                let app = name.trim().to_string();
                apps.push(AppSummary { app, icon: String::new(), count: 0, last: None, muted: true });
            }
        }
        apps
    }

    fn allocate_id(&mut self) -> u32 {
        loop {
            let id = self.next_id;
            // El 0 no es un identificador válido (en `replaces_id` quiere decir "ninguna").
            self.next_id = self.next_id.checked_add(1).unwrap_or(1);
            if id != 0 && self.get(id).is_none() {
                return id;
            }
        }
    }

    /// Cuándo vence la tarjeta, o `None` si no vence.
    fn expiry(new: &NewNotification, settings: &Settings, now_ms: u64) -> Option<u64> {
        // Lo crítico no se va solo, diga lo que diga la aplicación: se tiene que ver.
        if new.urgency == Urgency::Critical || new.expire_timeout == 0 {
            return None;
        }
        let ms = match new.expire_timeout {
            ms if ms > 0 => ms as u64,
            _ if new.urgency == Urgency::Low => settings.low_timeout_ms,
            _ => settings.timeout_ms,
        };
        (ms > 0).then_some(now_ms + ms)
    }

    /// Recibe una notificación: la guarda y decide si se muestra.
    pub fn notify(&mut self, new: NewNotification, settings: &Settings, now_ms: u64) -> Sent {
        // Reemplaza solo si existe: si no, es una notificación nueva con su propio identificador.
        let replaced =
            (new.replaces_id != 0).then(|| self.items.iter().position(|n| n.id == new.replaces_id)).flatten();
        let id = match replaced {
            Some(at) => {
                let old = self.items.remove(at);
                if old.image != new.image {
                    self.remove_image(&old.image);
                }
                old.id
            }
            None => self.allocate_id(),
        };

        // Una aplicación silenciada nunca muestra tarjeta. Con «no molestar» solo se muestran las
        // críticas, y solo si la configuración lo deja (`notifications.critical_in_dnd`).
        let muted = settings.is_muted(&new.app, &new.desktop_entry);
        let shows_in_dnd = new.urgency == Urgency::Critical && settings.critical_in_dnd;
        let popup = !muted && !(self.dnd && !shows_in_dnd);
        if !popup && new.transient {
            // Una transitoria que no se puede mostrar no tiene dónde quedar.
            self.remove_image(&new.image);
            return Sent { id, closed: vec![], sound: None };
        }
        let expires_at_ms = if popup { Self::expiry(&new, settings, now_ms) } else { None };
        self.items.push(Notification {
            id,
            app: new.app,
            icon: new.icon,
            image: new.image,
            summary: new.summary,
            // El marcado se limpia acá, para todo lo que entra (D-Bus o `foo notify send`).
            body: crate::markup::sanitize(&new.body),
            urgency: new.urgency,
            actions: new.actions,
            category: new.category,
            desktop_entry: new.desktop_entry,
            time_ms: now_ms,
            popup,
            transient: new.transient,
            resident: new.resident,
            progress: new.progress.map(|p| p.min(100)),
            action_icons: new.action_icons,
            expires_at_ms,
            held_ms: None,
        });
        // Si la aplicación no pidió sonido, el de por defecto (salvo en las de urgencia baja).
        let wanted = new
            .sound
            .or_else(|| (new.urgency != Urgency::Low).then(|| settings.default_sound.clone()).flatten());
        let sound = (settings.sound && popup && replaced.is_none() && !new.suppress_sound)
            .then_some(wanted)
            .flatten();

        let mut closed = Vec::new();
        // Demasiadas tarjetas a la vez: la más vieja pasa al historial (sin avisarle a la
        // aplicación: sigue abierta).
        let max_popups = settings.max_popups.max(1);
        while self.items.iter().filter(|n| n.popup).count() > max_popups {
            if let Some(oldest) = self.items.iter_mut().find(|n| n.popup) {
                oldest.popup = false;
                oldest.expires_at_ms = None;
            }
        }
        // Historial lleno: se descartan las más viejas que no se estén mostrando.
        let history_max = settings.history_max.max(1);
        while self.items.len() > history_max {
            let at = self.items.iter().position(|n| !n.popup).unwrap_or(0);
            let gone = self.items.remove(at);
            self.remove_image(&gone.image);
            closed.push(Closed { id: gone.id, reason: CloseReason::Undefined });
        }
        Sent { id, closed, sound }
    }

    /// Detiene (`on`) o retoma (`!on`) el vencimiento de una tarjeta: mientras el mouse está encima
    /// no se tiene que ir. Al soltarla sigue con lo que le faltaba, pero con al menos
    /// [`MIN_AFTER_HOLD_MS`] para poder terminar de leerla. Devuelve si la notificación existe.
    pub fn hold(&mut self, id: u32, on: bool, now_ms: u64) -> bool {
        let Some(n) = self.items.iter_mut().find(|n| n.id == id) else { return false };
        if !n.popup {
            return true;
        }
        if on {
            if let Some(at) = n.expires_at_ms.take() {
                n.held_ms = Some(at.saturating_sub(now_ms));
            }
        } else if let Some(left) = n.held_ms.take() {
            n.expires_at_ms = Some(now_ms + left.max(MIN_AFTER_HOLD_MS));
        }
        true
    }

    /// Cierra una notificación (la descartó el usuario o la cerró la aplicación). Devuelve si
    /// existía.
    pub fn close(&mut self, id: u32) -> bool {
        match self.items.iter().position(|n| n.id == id) {
            Some(at) => {
                let gone = self.items.remove(at);
                self.remove_image(&gone.image);
                true
            }
            None => false,
        }
    }

    /// Descarta todas. Devuelve los identificadores.
    pub fn clear(&mut self) -> Vec<u32> {
        let ids: Vec<u32> = self.items.iter().map(|n| n.id).collect();
        for n in std::mem::take(&mut self.items) {
            self.remove_image(&n.image);
        }
        ids
    }

    /// Pasa las tarjetas que ya vencieron al historial y devuelve cuáles (hay que avisarle a las
    /// aplicaciones que se cerraron por vencimiento). Una transitoria que vence se descarta del
    /// todo. A una vencida se le quitan los botones: la aplicación ya sabe que se cerró y no
    /// espera una respuesta.
    pub fn tick(&mut self, now_ms: u64) -> Vec<Closed> {
        let mut expired = Vec::new();
        for n in self.items.iter_mut().filter(|n| n.popup) {
            if n.expires_at_ms.is_some_and(|at| at <= now_ms) {
                n.popup = false;
                n.expires_at_ms = None;
                n.actions.clear();
                expired.push(Closed { id: n.id, reason: CloseReason::Expired });
            }
        }
        let transient: Vec<u32> =
            self.items.iter().filter(|n| n.transient && !n.popup).map(|n| n.id).collect();
        for id in transient {
            self.close(id);
        }
        expired
    }

    /// El usuario apretó el botón `key` de la notificación `id`. Devuelve si hay que descartarla
    /// (las `resident` se quedan, solo dejan de mostrarse como tarjeta). Falla si la notificación
    /// o el botón no existen.
    pub fn invoke(&mut self, id: u32, key: &str) -> Result<bool> {
        let n = self
            .items
            .iter_mut()
            .find(|n| n.id == id)
            .ok_or_else(|| Error::Invalid(t!("notify-not-found", id = id.to_string())))?;
        if !n.actions.iter().any(|a| a.key == key) {
            return Err(Error::Invalid(t!("notify-action-not-found", id = id.to_string(), key = key)));
        }
        if n.resident {
            n.popup = false;
            n.expires_at_ms = None;
            return Ok(false);
        }
        self.close(id);
        Ok(true)
    }

    /// Borra el PNG de una imagen, solo si está en la carpeta de imágenes de foo.
    fn remove_image(&self, image: &str) {
        let Some(dir) = &self.image_dir else { return };
        let path = std::path::Path::new(image);
        if !image.is_empty() && path.starts_with(dir) {
            let _ = std::fs::remove_file(path);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn new(summary: &str) -> NewNotification {
        NewNotification {
            app: "app".into(),
            summary: summary.into(),
            expire_timeout: -1,
            ..Default::default()
        }
    }

    fn settings() -> Settings {
        Settings {
            timeout_ms: 7000,
            low_timeout_ms: 4000,
            history_max: 100,
            max_popups: 4,
            sound: true,
            sound_volume: 100,
            default_sound: None,
            critical_in_dnd: true,
            muted_apps: Vec::new(),
            position: DEFAULT_POSITION.to_string(),
        }
    }

    fn ids(store: &Store) -> Vec<u32> {
        store.snapshot().items.iter().map(|n| n.id).collect()
    }

    fn with(sound: Option<Sound>, suppress: bool, progress: Option<u8>) -> NewNotification {
        NewNotification { sound, suppress_sound: suppress, progress, ..new("x") }
    }

    #[test]
    fn progress_is_kept_clamped_and_replacing_updates_it_without_a_second_sound() {
        let mut store = Store::default();
        let s = settings();
        let chime = Some(Sound::Name("message".into()));
        let first = store.notify(with(chime.clone(), false, Some(10)), &s, 1000);
        assert_eq!(first.sound, chime, "la primera vez suena");
        assert_eq!(store.get(first.id).unwrap().progress, Some(10));
        // Una barra que avanza reemplaza a la misma notificación y no vuelve a sonar.
        let update = NewNotification { replaces_id: first.id, ..with(chime.clone(), false, Some(60)) };
        let second = store.notify(update, &s, 2000);
        assert_eq!((second.id, second.sound), (first.id, None));
        assert_eq!(store.get(first.id).unwrap().progress, Some(60));
        // Se acota a 100.
        let over = store.notify(with(None, false, Some(200)), &s, 3000);
        assert_eq!(store.get(over.id).unwrap().progress, Some(100));
        assert_eq!(store.notify(new("sin barra"), &s, 3000).id.min(1), 1);
        assert_eq!(store.snapshot().items.iter().filter(|n| n.progress.is_none()).count(), 1);
    }

    #[test]
    fn sound_only_plays_when_the_card_shows_and_nothing_suppresses_it() {
        let chime = Some(Sound::Name("message".into()));
        let s = settings();
        let mut store = Store::default();
        assert_eq!(store.notify(with(chime.clone(), true, None), &s, 1).sound, None, "la app lo suprimió");
        assert_eq!(store.notify(with(None, false, None), &s, 1).sound, None, "no pidió sonido");
        let muted = Settings { sound: false, ..settings() };
        assert_eq!(store.notify(with(chime.clone(), false, None), &muted, 1).sound, None, "sonido apagado");
        // Con «no molestar», una normal no suena y una crítica sí.
        store.set_dnd(true);
        assert_eq!(store.notify(with(chime.clone(), false, None), &s, 1).sound, None);
        let critical = NewNotification { urgency: Urgency::Critical, ..with(chime.clone(), false, None) };
        assert_eq!(store.notify(critical, &s, 1).sound, chime);
    }

    #[test]
    fn critical_ones_in_dnd_follow_the_setting() {
        let chime = Some(Sound::Name("message".into()));
        let critical = || NewNotification { urgency: Urgency::Critical, ..with(chime.clone(), false, None) };
        let mut store = Store::default();
        store.set_dnd(true);
        let shown = store.notify(critical(), &settings(), 1);
        assert!(store.get(shown.id).unwrap().popup && shown.sound.is_some(), "por defecto se muestran");
        let quiet = Settings { critical_in_dnd: false, ..settings() };
        let hidden = store.notify(critical(), &quiet, 2);
        assert!(!store.get(hidden.id).unwrap().popup, "va directo al historial");
        assert_eq!(hidden.sound, None);
        // Sin «no molestar» la opción no cambia nada.
        store.set_dnd(false);
        let normal = store.notify(critical(), &quiet, 3);
        assert!(store.get(normal.id).unwrap().popup);
    }

    #[test]
    fn muted_apps_go_straight_to_history_without_sound() {
        let chime = Some(Sound::Name("message".into()));
        let s = Settings { muted_apps: vec!["telegram".into(), "org.gnome.Evolution".into()], ..settings() };
        let mut store = Store::default();
        let from = |app: &str, desktop: &str, urgency: Urgency| NewNotification {
            app: app.into(),
            desktop_entry: desktop.into(),
            urgency,
            ..with(chime.clone(), false, None)
        };
        let muted = store.notify(from("Telegram", "", Urgency::Normal), &s, 1);
        assert!(!store.get(muted.id).unwrap().popup, "sin distinguir mayúsculas");
        assert_eq!(muted.sound, None);
        // Por el `.desktop`, y aunque sea crítica.
        let by_desktop = store.notify(from("Evolution", "org.gnome.Evolution", Urgency::Critical), &s, 2);
        assert!(!store.get(by_desktop.id).unwrap().popup);
        // Las demás, normal.
        let other = store.notify(from("Firefox", "firefox", Urgency::Normal), &s, 3);
        assert!(store.get(other.id).unwrap().popup && other.sound.is_some());
        // Una transitoria silenciada no tiene dónde quedar.
        let transient = NewNotification { transient: true, ..from("Telegram", "", Urgency::Normal) };
        let gone = store.notify(transient, &s, 4);
        assert!(store.get(gone.id).is_none());
    }

    #[test]
    fn apps_that_notified_newest_first_with_counts_and_muted_ones() {
        let s = Settings { muted_apps: vec!["Discord".into(), "telegram".into()], ..settings() };
        let mut store = Store::default();
        let from = |app: &str, icon: &str| NewNotification { app: app.into(), icon: icon.into(), ..new("x") };
        store.notify(from("Telegram", "telegram"), &s, 1000);
        store.notify(from("Firefox", ""), &s, 2000);
        store.notify(from("Telegram", ""), &s, 3000);
        store.notify(from("firefox", "firefox"), &s, 4000);
        let apps = store.apps(&s);
        let rows: Vec<_> =
            apps.iter().map(|a| (a.app.as_str(), a.icon.as_str(), a.count, a.last, a.muted)).collect();
        assert_eq!(
            rows,
            [
                // Se agrupan sin distinguir mayúsculas; el nombre y el ícono son los de la más nueva.
                ("firefox", "firefox", 2, Some(4000), false),
                ("Telegram", "telegram", 2, Some(3000), true),
                // Silenciada y sin nada en el historial: igual aparece, para poder quitarle el silencio.
                ("Discord", "", 0, None, true),
            ]
        );
        assert_eq!(
            serde_json::to_string(&apps[2]).unwrap(),
            r#"{"app":"Discord","icon":"","count":0,"last":null,"muted":true}"#
        );
        assert!(Store::default().apps(&settings()).is_empty());
    }

    #[test]
    fn the_default_sound_is_for_notifications_that_ask_for_none() {
        let chime = Some(Sound::Name("message".into()));
        let ping = Some(Sound::Name("ping".into()));
        let with_default = Settings { default_sound: ping.clone(), ..settings() };
        let mut store = Store::default();
        // Sin pedir sonido: suena el de por defecto.
        assert_eq!(store.notify(with(None, false, None), &with_default, 1).sound, ping);
        // Si la aplicación pide el suyo, gana el suyo.
        assert_eq!(store.notify(with(chime.clone(), false, None), &with_default, 1).sound, chime);
        // Una de urgencia baja no suena con el de por defecto (pero sí con uno que ella pida).
        let low = NewNotification { urgency: Urgency::Low, ..with(None, false, None) };
        assert_eq!(store.notify(low, &with_default, 1).sound, None);
        let low_asks = NewNotification { urgency: Urgency::Low, ..with(chime.clone(), false, None) };
        assert_eq!(store.notify(low_asks, &with_default, 1).sound, chime);
        // `suppress-sound`, el sonido apagado y un reemplazo siguen mandando.
        assert_eq!(store.notify(with(None, true, None), &with_default, 1).sound, None);
        let muted = Settings { sound: false, ..with_default.clone() };
        assert_eq!(store.notify(with(None, false, None), &muted, 1).sound, None);
        let first = store.notify(with(None, false, None), &with_default, 1);
        let update = NewNotification { replaces_id: first.id, ..with(None, false, Some(50)) };
        assert_eq!(store.notify(update, &with_default, 2).sound, None, "actualizar no vuelve a sonar");
        // Sin sonido por defecto (lo normal), nada suena.
        assert_eq!(store.notify(with(None, false, None), &settings(), 1).sound, None);
    }

    #[test]
    fn holding_a_card_stops_its_expiry_and_releasing_resumes_with_what_was_left() {
        let mut store = Store::default();
        let s = settings(); // 7000 ms
        let id = store.notify(new("a"), &s, 0).id;
        // A los 5 s el mouse se queda encima: le faltaban 2 s.
        assert!(store.hold(id, true, 5000));
        assert_eq!(store.get(id).unwrap().expires_at_ms, None);
        // Pasa un buen rato: no vence.
        assert!(store.tick(60_000).is_empty());
        assert!(store.get(id).unwrap().popup);
        // Al soltar a los 60 s sigue con 2 s (lo que faltaba, que es justo el mínimo).
        assert!(store.hold(id, false, 60_000));
        assert_eq!(store.get(id).unwrap().expires_at_ms, Some(62_000));
        assert!(store.tick(61_999).is_empty());
        assert_eq!(store.tick(62_000).len(), 1, "vence");
        // Si casi había vencido, le quedan al menos 2 s para leerla.
        let late = store.notify(new("b"), &s, 100_000).id;
        store.hold(late, true, 106_900); // faltaban 100 ms
        store.hold(late, false, 200_000);
        assert_eq!(store.get(late).unwrap().expires_at_ms, Some(200_000 + MIN_AFTER_HOLD_MS));
        // Soltar sin haber detenido no cambia nada; detener dos veces tampoco.
        let again = store.notify(new("c"), &s, 300_000).id;
        let before = store.get(again).unwrap().expires_at_ms;
        store.hold(again, false, 301_000);
        assert_eq!(store.get(again).unwrap().expires_at_ms, before);
        store.hold(again, true, 301_000);
        store.hold(again, true, 305_000);
        store.hold(again, false, 306_000);
        assert_eq!(
            store.get(again).unwrap().expires_at_ms,
            Some(306_000 + 6000),
            "lo que faltaba al primer hold"
        );
        // Una crítica no vence y detenerla no inventa un vencimiento; una que no existe, no.
        let critical = NewNotification { urgency: Urgency::Critical, ..new("d") };
        let crit = store.notify(critical, &s, 0).id;
        store.hold(crit, true, 10);
        store.hold(crit, false, 20);
        assert_eq!(store.get(crit).unwrap().expires_at_ms, None);
        assert!(!store.hold(9999, true, 0));
    }

    #[test]
    fn ids_start_at_one_and_never_repeat_or_use_zero() {
        let mut store = Store::default();
        let a = store.notify(new("a"), &settings(), 0).id;
        let b = store.notify(new("b"), &settings(), 0).id;
        assert_eq!((a, b), (1, 2));
        // Al dar la vuelta se salta el 0 y los que están en uso.
        store.next_id = u32::MAX;
        assert_eq!(store.allocate_id(), u32::MAX);
        let after = store.allocate_id();
        assert_ne!(after, 0);
        assert_eq!(after, 3, "el 1 y el 2 están en uso: sigue con el 3");
    }

    #[test]
    fn the_body_is_sanitized_on_the_way_in() {
        let mut store = Store::default();
        let id = store
            .notify(
                NewNotification {
                    body: "hola <b>mundo</b><img src=\"https://x.example/p.png\">".into(),
                    ..new("x")
                },
                &settings(),
                0,
            )
            .id;
        assert_eq!(store.get(id).unwrap().body, "hola <b>mundo</b>");
    }

    #[test]
    fn newest_first_in_the_snapshot() {
        let mut store = Store::default();
        for s in ["a", "b", "c"] {
            store.notify(new(s), &settings(), 0);
        }
        let summaries: Vec<String> = store.snapshot().items.iter().map(|n| n.summary.clone()).collect();
        assert_eq!(summaries, ["c", "b", "a"]);
    }

    #[test]
    fn replacing_keeps_the_id_and_moves_it_to_the_front() {
        let mut store = Store::default();
        let a = store.notify(new("a"), &settings(), 0).id;
        store.notify(new("b"), &settings(), 0);
        let again = store.notify(NewNotification { replaces_id: a, ..new("a, otra vez") }, &settings(), 100);
        assert_eq!(again.id, a, "un reemplazo conserva el identificador");
        let items = store.snapshot().items;
        assert_eq!(items.len(), 2, "no se duplica");
        assert_eq!((items[0].id, items[0].summary.as_str()), (a, "a, otra vez"));
        assert_eq!(items[0].time_ms, 100);
        // Un reemplazo de algo que no existe es una notificación nueva (y no usa el número pedido).
        let fresh = store.notify(NewNotification { replaces_id: 999, ..new("x") }, &settings(), 0);
        assert_ne!(fresh.id, 999);
        assert_eq!(store.snapshot().items.len(), 3);
    }

    #[test]
    fn a_replaced_notification_shows_again_even_if_it_had_expired() {
        let mut store = Store::default();
        let id = store.notify(new("progreso 10%"), &settings(), 0).id;
        store.tick(8000);
        assert!(!store.get(id).unwrap().popup);
        store.notify(NewNotification { replaces_id: id, ..new("progreso 80%") }, &settings(), 9000);
        let n = store.get(id).unwrap();
        assert!(n.popup, "una actualización vuelve a mostrarse");
        assert_eq!(n.expires_at_ms, Some(9000 + 7000));
    }

    #[test]
    fn timeouts_follow_urgency_and_the_application() {
        let mut store = Store::default();
        let cases = [
            (Urgency::Normal, -1, Some(7000)),
            (Urgency::Low, -1, Some(4000)),
            // Una crítica no vence nunca, ni aunque la aplicación pida un tiempo.
            (Urgency::Critical, -1, None),
            (Urgency::Critical, 3000, None),
            // La aplicación elige un tiempo, o que no venza.
            (Urgency::Normal, 2500, Some(2500)),
            (Urgency::Low, 2500, Some(2500)),
            (Urgency::Normal, 0, None),
        ];
        for (urgency, timeout, expected) in cases {
            let id = store
                .notify(NewNotification { urgency, expire_timeout: timeout, ..new("x") }, &settings(), 0)
                .id;
            assert_eq!(store.get(id).unwrap().expires_at_ms, expected, "{urgency:?} con {timeout}");
        }
    }

    #[test]
    fn expiry_moves_the_card_to_the_history_and_reports_it() {
        let mut store = Store::default();
        let id = store
            .notify(
                NewNotification {
                    actions: vec![Action { key: "default".into(), label: "Abrir".into() }],
                    ..new("x")
                },
                &settings(),
                0,
            )
            .id;
        assert!(store.tick(6999).is_empty(), "todavía no");
        let closed = store.tick(7000);
        assert_eq!(closed, [Closed { id, reason: CloseReason::Expired }]);
        let n = store.get(id).unwrap();
        assert!(!n.popup, "deja de ser una tarjeta");
        assert!(n.actions.is_empty(), "la aplicación ya sabe que se cerró: no espera respuesta");
        assert!(store.tick(99_999).is_empty(), "no avisa dos veces");
        assert!(store.get(id).is_some(), "queda en el historial");
    }

    #[test]
    fn transient_notifications_are_not_kept() {
        let mut store = Store::default();
        let id = store.notify(NewNotification { transient: true, ..new("t") }, &settings(), 0).id;
        assert!(store.get(id).unwrap().popup);
        assert_eq!(store.tick(7000).len(), 1);
        assert!(store.get(id).is_none(), "al vencer desaparece del todo");
    }

    #[test]
    fn do_not_disturb_keeps_quiet_notifications_out_of_the_popups_but_not_the_critical_ones() {
        let mut store = Store::default();
        assert!(store.set_dnd(true));
        assert!(!store.set_dnd(true), "repetirlo no cambia nada");
        let quiet = store.notify(new("normal"), &settings(), 0).id;
        let loud =
            store.notify(NewNotification { urgency: Urgency::Critical, ..new("crítica") }, &settings(), 0).id;
        let low = store.notify(NewNotification { urgency: Urgency::Low, ..new("baja") }, &settings(), 0).id;
        assert!(!store.get(quiet).unwrap().popup && !store.get(low).unwrap().popup);
        assert!(store.get(loud).unwrap().popup, "lo crítico siempre se ve");
        // Quedan en el historial, y sin vencimiento: no hay tarjeta que vencer.
        assert_eq!(store.get(quiet).unwrap().expires_at_ms, None);
        assert_eq!(ids(&store).len(), 3);
        // Una transitoria con «no molestar» no tiene dónde quedar.
        let t = store.notify(NewNotification { transient: true, ..new("t") }, &settings(), 0).id;
        assert!(store.get(t).is_none());
        // Al apagarlo, lo nuevo vuelve a mostrarse y lo viejo no se reactiva.
        store.set_dnd(false);
        let after = store.notify(new("después"), &settings(), 0).id;
        assert!(store.get(after).unwrap().popup && !store.get(quiet).unwrap().popup);
    }

    #[test]
    fn only_a_few_popups_at_once_the_older_ones_go_to_the_history() {
        let mut store = Store::default();
        let s = Settings { max_popups: 2, ..settings() };
        let a = store.notify(new("a"), &s, 0).id;
        let b = store.notify(new("b"), &s, 0).id;
        let sent = store.notify(new("c"), &s, 0);
        assert!(sent.closed.is_empty(), "no se le avisa a la aplicación: sigue abierta");
        assert!(!store.get(a).unwrap().popup, "la más vieja deja de ser tarjeta");
        assert!(store.get(b).unwrap().popup && store.get(sent.id).unwrap().popup);
        assert_eq!(store.get(a).unwrap().expires_at_ms, None);
        assert_eq!(store.snapshot().items.len(), 3, "pero sigue en el historial");
    }

    #[test]
    fn the_history_has_a_limit_and_drops_the_oldest_first() {
        let mut store = Store::default();
        let s = Settings { history_max: 3, max_popups: 1, ..settings() };
        let first = store.notify(new("1"), &s, 0).id;
        store.notify(new("2"), &s, 0);
        store.notify(new("3"), &s, 0);
        let sent = store.notify(new("4"), &s, 0);
        assert_eq!(sent.closed, [Closed { id: first, reason: CloseReason::Undefined }]);
        assert_eq!(store.snapshot().items.len(), 3);
        assert!(store.get(first).is_none());
        // Lo que se está mostrando no se descarta mientras haya otra cosa que descartar.
        let sent = store.notify(new("5"), &s, 0);
        assert_eq!(sent.closed.len(), 1);
        assert!(store.get(sent.id).unwrap().popup);
    }

    #[test]
    fn close_and_clear_report_what_they_removed() {
        let mut store = Store::default();
        let a = store.notify(new("a"), &settings(), 0).id;
        let b = store.notify(new("b"), &settings(), 0).id;
        assert!(store.close(a));
        assert!(!store.close(a), "cerrar dos veces no es un error ni cambia nada");
        assert_eq!(store.clear(), [b]);
        assert!(store.snapshot().items.is_empty());
        assert!(store.clear().is_empty());
    }

    #[test]
    fn invoking_an_action_dismisses_the_notification_unless_it_is_resident() {
        foo_i18n::set_language("es");
        let mut store = Store::default();
        let action = vec![Action { key: "default".into(), label: "Abrir".into() }];
        let a = store.notify(NewNotification { actions: action.clone(), ..new("a") }, &settings(), 0).id;
        assert!(store.invoke(a, "default").unwrap(), "se descarta");
        assert!(store.get(a).is_none());
        // Una residente se queda, pero deja de mostrarse como tarjeta.
        let r =
            store.notify(NewNotification { actions: action, resident: true, ..new("r") }, &settings(), 0).id;
        assert!(!store.invoke(r, "default").unwrap());
        let n = store.get(r).unwrap();
        assert!(!n.popup && n.expires_at_ms.is_none());
        // Lo que no existe es un error claro.
        assert!(store.invoke(999, "default").is_err());
        assert!(store.invoke(r, "otra").unwrap_err().to_string().contains("no tiene la acción"));
    }

    #[test]
    fn images_are_deleted_with_their_notification_but_only_inside_the_image_folder() {
        let dir = std::env::temp_dir().join(format!("foo-notify-store-test-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let outside = std::env::temp_dir().join(format!("foo-notify-outside-{}.png", std::process::id()));
        std::fs::write(&outside, "x").unwrap();
        let inside = dir.join("1.png");
        std::fs::write(&inside, "x").unwrap();

        let mut store = Store::new(Some(dir.clone()));
        let a = store
            .notify(NewNotification { image: inside.display().to_string(), ..new("a") }, &settings(), 0)
            .id;
        let b = store
            .notify(NewNotification { image: outside.display().to_string(), ..new("b") }, &settings(), 0)
            .id;
        store.close(a);
        store.close(b);
        assert!(!inside.exists(), "la imagen de foo se borra");
        assert!(outside.exists(), "un archivo de afuera no se toca nunca");
        let _ = std::fs::remove_file(&outside);
        let _ = std::fs::remove_dir_all(&dir);
    }
}
