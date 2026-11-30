//! Los reproductores de música y video (MPRIS) dentro de `food`.
//!
//! Un hilo propio (aparte del que sondea el sistema: un reproductor lento no tiene que atrasar el
//! audio ni la batería) consulta a los reproductores cada 400 ms y avisa con
//! `{"event":"media_changed"}` cuando cambia algo que importa (otra pista, play y pausa, un
//! reproductor que aparece o se va, un salto en la barra). **La posición que avanza sola mientras
//! suena no avisa**: la UI la va corriendo con `position_us` y `read_at_ms`. Protocolo:
//! docs/protocolo-food.md. Decisiones: docs/adr/0024-control-de-music.md.

use std::sync::{Arc, Mutex, OnceLock};
use std::thread;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use foo_i18n::t;
use foo_system::media::{self, Client, Media};
use serde_json::{json, Value};

/// El aviso que reciben los suscriptores cuando cambia algo de los reproductores.
pub const CHANGED: &str = r#"{"event":"media_changed"}"#;

/// Cada cuánto se consulta a los reproductores.
const POLL: Duration = Duration::from_millis(400);
/// Cuánto se espera para volver a intentar conectarse al bus de la sesión.
const RECONNECT: Duration = Duration::from_secs(2);
/// Cuántas lecturas fallidas seguidas hacen falta para dar por muerta la conexión y rehacerla.
const MAX_FAILURES: u32 = 10;

/// Lo último que se leyó.
#[derive(Default)]
struct Shared {
    media: Media,
    /// Cuándo se leyó (milisegundos desde 1970): la UI lo usa para correr la posición.
    read_at_ms: u64,
}

fn shared() -> &'static Mutex<Shared> {
    static SHARED: OnceLock<Mutex<Shared>> = OnceLock::new();
    SHARED.get_or_init(Mutex::default)
}

fn now_ms() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_millis() as u64).unwrap_or(0)
}

/// Guarda lo que se leyó y avisa si cambió algo que importa.
fn store(shared: &Mutex<Shared>, next: Media, now_ms: u64, notify: &dyn Fn(&str)) {
    let changed = match shared.lock() {
        Ok(mut current) => {
            let changed = media::changed(&current.media, &next, now_ms.saturating_sub(current.read_at_ms));
            current.media = next;
            current.read_at_ms = now_ms;
            changed
        }
        Err(_) => false,
    };
    if changed {
        notify(CHANGED);
    }
}

/// Arranca el hilo que consulta a los reproductores. `broadcast` manda una línea a los suscriptores.
pub fn start(broadcast: Arc<dyn Fn(&str) + Send + Sync>) {
    thread::spawn(move || loop {
        let Ok(client) = Client::connect() else {
            thread::sleep(RECONNECT);
            continue;
        };
        let mut failures = 0;
        while failures < MAX_FAILURES {
            match client.read() {
                Some(media) => {
                    failures = 0;
                    store(shared(), media, now_ms(), &*broadcast);
                }
                None => failures += 1,
            }
            thread::sleep(POLL);
        }
    });
}

/// Atiende el pedido `media`. Con `"fresh":true` lee en el momento en vez de usar lo último que
/// sondeó el hilo: lo piden `foo media ...` al terminar una orden, para que la UI lo vea ya.
pub fn handle(request: &Value, notify: &dyn Fn(&str)) -> Value {
    if request.get("fresh").and_then(Value::as_bool) == Some(true) {
        if let Some(media) = Client::connect().ok().and_then(|c| c.read()) {
            store(shared(), media, now_ms(), notify);
        }
    }
    let Ok(current) = shared().lock() else {
        return json!({ "error": t!("food-state-unavailable") });
    };
    match serde_json::to_value(&current.media) {
        Ok(mut state) => {
            state["read_at_ms"] = json!(current.read_at_ms);
            json!({ "ok": state })
        }
        Err(e) => json!({ "error": e.to_string() }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use foo_system::media::{PlaybackState, Player};
    use std::sync::atomic::{AtomicUsize, Ordering};

    fn media_with(title: &str, position_us: i64, state: PlaybackState) -> Media {
        let player = Player {
            id: "p".into(),
            name: "P".into(),
            title: title.into(),
            position_us,
            state,
            rate: 1.0,
            ..Default::default()
        };
        Media { available: true, players: vec![player], active: Some("p".into()) }
    }

    /// Guarda varias lecturas seguidas y cuenta cuántos avisos salieron.
    fn notices(reads: Vec<(Media, u64)>) -> usize {
        let shared = Mutex::new(Shared::default());
        let count = AtomicUsize::new(0);
        let notify = |line: &str| {
            assert_eq!(line, CHANGED);
            count.fetch_add(1, Ordering::SeqCst);
        };
        for (media, at) in reads {
            store(&shared, media, at, &notify);
        }
        count.load(Ordering::SeqCst)
    }

    #[test]
    fn the_first_reading_and_real_changes_notify_but_the_advancing_position_does_not() {
        let playing = |t: &str, pos| media_with(t, pos, PlaybackState::Playing);
        // Primera lectura (de nada a un reproductor): avisa. Después, 400 ms más de reproducción
        // (la posición avanzó lo esperado): no avisa.
        assert_eq!(
            notices(vec![
                (playing("a", 0), 1000),
                (playing("a", 400_000), 1400),
                (playing("a", 800_000), 1800)
            ]),
            1
        );
        // Otra pista: avisa.
        assert_eq!(notices(vec![(playing("a", 0), 1000), (playing("b", 400_000), 1400)]), 2);
        // Una pausa: avisa; y en pausa la posición quieta no avisa.
        let paused = |pos| media_with("a", pos, PlaybackState::Paused);
        assert_eq!(
            notices(vec![(playing("a", 0), 1000), (paused(400_000), 1400), (paused(400_000), 1800)]),
            2
        );
        // Alguien movió la barra 60 s: avisa.
        assert_eq!(notices(vec![(playing("a", 0), 1000), (playing("a", 60_000_000), 1400)]), 2);
        // Sin reproductores, quieto: avisa la primera vez (apareció el bus) y nada más.
        let empty = Media { available: true, ..Default::default() };
        assert_eq!(notices(vec![(empty.clone(), 1000), (empty.clone(), 1400), (empty, 1800)]), 1);
    }

    #[test]
    fn the_state_carries_when_it_was_read() {
        let shared = Mutex::new(Shared::default());
        store(&shared, media_with("a", 5, PlaybackState::Playing), 123_456, &|_| {});
        let current = shared.lock().unwrap();
        assert_eq!(current.read_at_ms, 123_456);
        assert_eq!(current.media.players[0].title, "a");
    }
}
