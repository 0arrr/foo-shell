//! Avisos de los eventos del calendario: una notificación unos minutos antes de la hora de cada
//! evento con hora (`calendar.remind_minutes`; 0 no avisa). Un hilo mira cada 30 segundos los
//! eventos de hoy (los propios y los de los `.ics`) y manda la notificación por el servidor de
//! notificaciones de `food`. Cada evento avisa una sola vez por día. Decisiones:
//! `docs/adr/0034-calendario-con-eventos.md`.

use std::collections::HashSet;
use std::thread;
use std::time::Duration;

use foo_i18n::t;
use foo_system::dates::{format_ymd, now_local};
use foo_system::events::{self, Event};
use serde_json::json;

/// Cada cuánto se miran los eventos de hoy.
fn check_every() -> Duration {
    let ms = std::env::var("FOO_REMINDERS_CHECK_MS")
        .ok()
        .and_then(|v| v.parse::<u64>().ok())
        .filter(|ms| *ms >= 100);
    Duration::from_millis(ms.unwrap_or(30_000))
}

/// Los avisos que hay que mandar ahora: `(título, cuerpo)` de los eventos que empiezan en los
/// próximos `ahead` minutos y todavía no avisaron (`notified` recuerda los que ya).
pub fn pending(
    today: &[Event],
    now_minutes: i64,
    ahead: i64,
    notified: &mut HashSet<String>,
) -> Vec<(String, String)> {
    let mut out = Vec::new();
    for event in events::starting_soon(today, now_minutes, ahead) {
        let key = format!("{}|{}|{}", event.id, event.date, event.time.as_deref().unwrap_or(""));
        if !notified.insert(key) {
            continue;
        }
        let at = event.time.clone().unwrap_or_default();
        let minutes = at
            .split_once(':')
            .and_then(|(h, m)| Some(h.parse::<i64>().ok()? * 60 + m.parse::<i64>().ok()?))
            .map_or(0, |t| t - now_minutes);
        // Si se sabe dónde es, se dice.
        let body = match (&event.place, minutes <= 1) {
            (None, true) => t!("food-reminder-now", time = at),
            (None, false) => t!("food-reminder-soon", time = at, minutes = minutes),
            (Some(place), true) => t!("food-reminder-now-at-place", time = at, place = place),
            (Some(place), false) => {
                t!("food-reminder-soon-at-place", time = at, minutes = minutes, place = place)
            }
        };
        out.push((event.title.clone(), body));
    }
    out
}

/// Arranca el hilo.
pub fn start() {
    thread::spawn(|| {
        let mut notified: HashSet<String> = HashSet::new();
        let mut day = String::new();
        loop {
            thread::sleep(check_every());
            let Ok(config) = foo_config::load() else { continue };
            let ahead = i64::from(config.calendar.remind_minutes);
            if ahead == 0 {
                continue;
            }
            let (today, now_minutes) = now_local();
            // Con un día nuevo, se empieza de cero.
            if day != format_ymd(today) {
                day = format_ymd(today);
                notified.clear();
            }
            let todays = events::collect(&events::store_path(), &config.calendar.ics, today, today);
            for (title, body) in pending(&todays, now_minutes, ahead, &mut notified) {
                crate::notify::handle(
                    "notify",
                    &json!({ "summary": title, "body": body, "app": t!("food-reminder-app"), "icon": "appointment-soon", "timeout": 20000 }),
                );
            }
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use foo_system::events::{Repeat, Source};

    fn event(id: &str, title: &str, time: Option<&str>) -> Event {
        Event {
            id: id.into(),
            title: title.into(),
            date: "2026-12-01".into(),
            time: time.map(String::from),
            repeat: Repeat::None,
            source: Source::Local,
            end: None,
            place: (title == "Reunión").then(|| "Sala 2".to_string()),
            notes: None,
        }
    }

    #[test]
    fn each_event_reminds_once_a_day_and_only_when_it_is_close() {
        foo_i18n::set_language("es");
        let today = vec![
            event("1", "Reunión", Some("10:30")),
            event("2", "Más tarde", Some("14:00")),
            event("3", "Cumple", None),
        ];
        let mut notified = HashSet::new();
        // A las 10:00 con 15 minutos de aviso: nada todavía.
        assert!(pending(&today, 10 * 60, 15, &mut notified).is_empty());
        // A las 10:20: avisa de la reunión (en 10 minutos), no de los demás.
        let first = pending(&today, 10 * 60 + 20, 15, &mut notified);
        assert_eq!(first, [("Reunión".to_string(), "Hoy a las 10:30 (en 10 min) · Sala 2".to_string())]);
        // Un minuto después: no vuelve a avisar.
        assert!(pending(&today, 10 * 60 + 21, 15, &mut notified).is_empty());
        // Cuando está por empezar, ya había avisado: sigue en silencio; el otro avisa a su hora.
        assert!(pending(&today, 10 * 60 + 29, 15, &mut notified).is_empty());
        let later = pending(&today, 13 * 60 + 59, 15, &mut notified);
        assert_eq!(later, [("Más tarde".to_string(), "Hoy a las 14:00 (ahora)".to_string())]);
        // Un día nuevo (se vacía el registro): el mismo evento de otro día avisa de nuevo.
        notified.clear();
        assert_eq!(pending(&today, 10 * 60 + 20, 15, &mut notified).len(), 1);
    }
}
