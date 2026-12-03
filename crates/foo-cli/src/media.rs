//! `foo media`: los reproductores de música y video (MPRIS).
//!
//! No necesita `food` ni un compositor: habla directo con el bus de la sesión, así las teclas de
//! medios del compositor andan aunque la UI no esté. Si `food` corre, se le avisa al terminar una
//! orden para que la UI lo vea enseguida. Decisiones: docs/adr/0024-control-de-music.md.

use foo_i18n::t;
use foo_system::media::{Action, Client, LoopStatus, Media, PlaybackState, Player};
use foo_system::Error as SystemError;
use serde_json::json;

use crate::{nudge_food, print_json, CliError};

/// Comandos `foo media ...`. `None` si `words` no es uno de ellos.
pub fn command(words: &[&str], json: bool) -> Option<Result<(), CliError>> {
    let ["media", rest @ ..] = words else { return None };
    Some(run(rest, json))
}

/// Separa `--player NOMBRE` de lo demás.
fn split_player<'a>(args: &[&'a str]) -> Result<(Vec<&'a str>, Option<&'a str>), CliError> {
    let mut rest = Vec::new();
    let mut player = None;
    let mut iter = args.iter();
    while let Some(arg) = iter.next() {
        if *arg == "--player" {
            match iter.next() {
                Some(name) => player = Some(*name),
                None => return Err(CliError::Usage(t!("cli-media-player-missing"))),
            }
        } else {
            rest.push(*arg);
        }
    }
    Ok((rest, player))
}

fn run(args: &[&str], json: bool) -> Result<(), CliError> {
    let (rest, player) = split_player(args)?;
    match rest.as_slice() {
        [] => status(json),
        ["players"] => players(json),
        ["play"] => control(Action::Play, player, json),
        ["pause"] => control(Action::Pause, player, json),
        ["play-pause"] | ["toggle"] => control(Action::PlayPause, player, json),
        ["stop"] => control(Action::Stop, player, json),
        ["next"] => control(Action::Next, player, json),
        ["previous"] | ["prev"] => control(Action::Previous, player, json),
        ["seek", seconds] => control(Action::SeekBy(micros(seconds)?), player, json),
        ["position", seconds] => {
            let target = micros(seconds)?;
            if target < 0 {
                return Err(CliError::Usage(t!("cli-media-position-negative")));
            }
            control(Action::SeekTo(target), player, json)
        }
        ["shuffle", mode @ ("on" | "off" | "toggle")] => {
            let action = match *mode {
                "on" => Action::Shuffle(true),
                "off" => Action::Shuffle(false),
                _ => Action::ToggleShuffle,
            };
            control(action, player, json)
        }
        ["repeat", mode] => {
            let action = match *mode {
                "none" | "off" => Action::Loop(LoopStatus::None),
                "track" => Action::Loop(LoopStatus::Track),
                "playlist" => Action::Loop(LoopStatus::Playlist),
                "cycle" => Action::CycleLoop,
                _ => return Err(CliError::Usage(t!("cli-media-usage"))),
            };
            control(action, player, json)
        }
        ["volume", level] => control(volume_action(level)?, player, json),
        ["raise"] => control(Action::Raise, player, json),
        _ => Err(CliError::Usage(t!("cli-media-usage"))),
    }
}

/// `50` fija el volumen en 50 %; `+5` y `-5` lo suben o bajan 5 puntos.
fn volume_action(text: &str) -> Result<Action, CliError> {
    let number = text
        .trim_start_matches('+')
        .parse::<f64>()
        .ok()
        .filter(|n| n.is_finite() && n.abs() <= 100.0)
        .ok_or_else(|| SystemError::Invalid(t!("cli-media-volume-invalid", value = text)))?;
    let relative = text.starts_with('+') || text.starts_with('-');
    if !relative && number < 0.0 {
        return Err(SystemError::Invalid(t!("cli-media-volume-negative")).into());
    }
    Ok(if relative { Action::VolumeBy(number / 100.0) } else { Action::Volume(number / 100.0) })
}

/// Segundos (con decimales y signo) a microsegundos.
fn micros(text: &str) -> Result<i64, CliError> {
    let seconds: f64 = text
        .trim_start_matches('+')
        .parse()
        .ok()
        .filter(|s: &f64| s.is_finite() && s.abs() <= 86_400.0)
        .ok_or_else(|| SystemError::Invalid(t!("cli-media-seconds-invalid", value = text)))?;
    Ok((seconds * 1_000_000.0).round() as i64)
}

fn read() -> Result<Media, CliError> {
    let client = Client::connect()?;
    client.read().ok_or_else(|| SystemError::Failed(t!("cli-media-no-answer")).into())
}

/// `1:23` o `1:02:03`.
fn clock(us: i64) -> String {
    let total = (us.max(0) / 1_000_000) as u64;
    let (h, m, s) = (total / 3600, total % 3600 / 60, total % 60);
    if h > 0 {
        format!("{h}:{m:02}:{s:02}")
    } else {
        format!("{m}:{s:02}")
    }
}

/// El estado como lo eligen los mensajes (`playing`, `paused`, `stopped`).
fn state_key(state: PlaybackState) -> &'static str {
    match state {
        PlaybackState::Playing => "playing",
        PlaybackState::Paused => "paused",
        PlaybackState::Stopped => "stopped",
    }
}

fn describe(p: &Player) -> String {
    let untitled = t!("cli-media-untitled");
    let title = if p.title.is_empty() { untitled.as_str() } else { p.title.as_str() };
    match (p.artist.is_empty(), p.length_us) {
        (true, None) => title.to_string(),
        (false, None) => format!("{} – {title}", p.artist),
        (artist_empty, Some(len)) => {
            let who = if artist_empty { String::new() } else { format!("{} – ", p.artist) };
            format!("{who}{title}  {} / {}", clock(p.position_us), clock(len))
        }
    }
}

fn status(json: bool) -> Result<(), CliError> {
    let media = read()?;
    if json {
        return print_json(&media);
    }
    let Some(active) = media.active() else {
        println!("{}", t!("cli-media-no-players"));
        return Ok(());
    };
    let (state, title, player) = (state_key(active.state), describe(active), active.name.as_str());
    println!("{}", t!("cli-media-status", state = state, title = title, player = player));
    let mut extras = Vec::new();
    if let Some(on) = active.shuffle {
        extras.push(t!("cli-media-shuffle", on = if on { "yes" } else { "no" }));
    }
    if let Some(mode) = active.loop_status {
        let mode = match mode {
            LoopStatus::None => "none",
            LoopStatus::Track => "track",
            LoopStatus::Playlist => "playlist",
        };
        extras.push(t!("cli-media-repeat", mode = mode));
    }
    if let Some(volume) = active.volume {
        extras.push(t!("cli-media-volume", percent = (volume * 100.0).round().to_string()));
    }
    if !extras.is_empty() {
        println!("  {}", extras.join(" · "));
    }
    for other in media.players.iter().filter(|p| p.id != active.id) {
        println!("  {}", t!("cli-media-also", player = other.name.as_str(), state = state_key(other.state)));
    }
    Ok(())
}

fn players(json: bool) -> Result<(), CliError> {
    let media = read()?;
    if json {
        return print_json(&media);
    }
    if media.players.is_empty() {
        println!("{}", t!("cli-media-no-players"));
    }
    for p in &media.players {
        let mark = if media.active.as_deref() == Some(p.id.as_str()) { "*" } else { " " };
        println!("{mark} {:<28} {:<20} {}", p.id, p.name, t!("cli-media-state", state = state_key(p.state)));
    }
    Ok(())
}

fn control(action: Action, player: Option<&str>, json: bool) -> Result<(), CliError> {
    let id = Client::connect()?.control(action, player)?;
    // La UI se entera ya, sin esperar al próximo ciclo de `food` (si no corre, no pasa nada).
    nudge_food(r#"{"request":"media","fresh":true}"#);
    if json {
        return print_json(&json!({ "ok": true, "player": id }));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn seconds_become_microseconds_with_sign_and_decimals() {
        assert_eq!(micros("10").ok(), Some(10_000_000));
        assert_eq!(micros("+5").ok(), Some(5_000_000));
        assert_eq!(micros("-5").ok(), Some(-5_000_000));
        assert_eq!(micros("1.5").ok(), Some(1_500_000));
        assert_eq!(micros("0").ok(), Some(0));
        for bad in ["", "abc", "1e400", "nan", "inf", "100000", "--5"] {
            assert!(micros(bad).is_err(), "{bad:?}");
        }
    }

    #[test]
    fn volume_is_absolute_or_relative() {
        assert!(matches!(volume_action("50").ok(), Some(Action::Volume(v)) if (v - 0.5).abs() < 1e-9));
        assert!(matches!(volume_action("+5").ok(), Some(Action::VolumeBy(v)) if (v - 0.05).abs() < 1e-9));
        assert!(matches!(volume_action("-10").ok(), Some(Action::VolumeBy(v)) if (v + 0.1).abs() < 1e-9));
        for bad in ["", "alto", "101", "-101", "nan", "inf", "--5"] {
            assert!(volume_action(bad).is_err(), "{bad:?}");
        }
    }

    #[test]
    fn the_player_option_can_go_anywhere() {
        assert_eq!(
            split_player(&["next", "--player", "spotify"]).ok(),
            Some((vec!["next"], Some("spotify")))
        );
        assert_eq!(
            split_player(&["--player", "mpv", "seek", "-5"]).ok(),
            Some((vec!["seek", "-5"], Some("mpv")))
        );
        assert_eq!(split_player(&["play"]).ok(), Some((vec!["play"], None)));
        assert!(split_player(&["play", "--player"]).is_err());
    }

    #[test]
    fn clock_has_minutes_and_seconds_and_hours_only_when_needed() {
        assert_eq!(clock(0), "0:00");
        assert_eq!(clock(83_000_000), "1:23");
        assert_eq!(clock(3_723_000_000), "1:02:03");
        assert_eq!(clock(-5), "0:00");
    }

    #[test]
    fn describes_what_is_playing() {
        foo_i18n::set_language("es");
        let mut p = Player { title: "Canción".into(), artist: "Ana".into(), ..Default::default() };
        assert_eq!(describe(&p), "Ana – Canción");
        p.length_us = Some(215_000_000);
        p.position_us = 83_000_000;
        assert_eq!(describe(&p), "Ana – Canción  1:23 / 3:35");
        p.artist.clear();
        assert_eq!(describe(&p), "Canción  1:23 / 3:35");
        p.title.clear();
        p.length_us = None;
        assert_eq!(describe(&p), "(sin título)");
    }
}
