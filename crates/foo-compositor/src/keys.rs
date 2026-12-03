//! Los atajos de foo que tiene el compositor (`foo keys`): para la página de atajos de Ajustes.
//!
//! Solo los que existen de verdad:
//! - **niri:** el `foo-binds.kdl` que instaló `fooos` en la carpeta de niri de la persona; si no está,
//!   el del paquete (`/usr/share/foo/compositors/niri`) o el del repositorio. Solo se lee.
//! - **Hyprland:** `hyprctl binds -j`, lo que Hyprland tiene cargado.
//!
//! De cada atajo sale qué acción de foo es (por el comando `foo …` que lanza, o por la acción de niri
//! en las capturas), su nombre para personas y la combinación de teclas, las dos en el idioma de la
//! interfaz. Los atajos que no son de foo (ventanas, espacios de trabajo) no aparecen.

use std::path::{Path, PathBuf};

use foo_i18n::t;
use serde::{Deserialize, Serialize};
use serde_json::Value;

/// Un atajo de foo.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Bind {
    /// `modules`, `screenshots` o `media`.
    pub group: String,
    /// El id de la acción (`launcher`, `volume-up`, `screenshot-region`...).
    pub action: String,
    /// La acción en palabras.
    pub label: String,
    /// Las teclas en palabras: `Super + Espacio`, `Tecla de volumen +`.
    pub combo: String,
}

/// La acción de foo de un comando `foo …` (sin el `foo`): `(grupo, acción)`.
fn foo_action(args: &[&str]) -> Option<(&'static str, &'static str)> {
    Some(match args {
        ["launcher", "toggle" | "open", "emoji" | "emojis"] | ["emoji", "picker" | "toggle"] => {
            ("modules", "emoji")
        }
        ["launcher", "toggle" | "open", "clipboard"] | ["clipboard", ..] => ("modules", "clipboard"),
        ["launcher", "toggle" | "open", "--beside"] => ("modules", "launcher-beside"),
        ["launcher", "toggle" | "open", "packages"] => ("modules", "launcher-packages"),
        ["launcher", "toggle" | "open"] | ["launcher"] => ("modules", "launcher"),
        ["browser"] => ("modules", "browser"),
        ["terminal", .., "--", "claude"] => ("modules", "agent-claude"),
        ["terminal", .., "--", "opencode"] => ("modules", "agent-opencode"),
        ["terminal", ..] => ("modules", "terminal"),
        ["files", ..] => ("modules", "files"),
        ["wallpaper", "picker", ..] => ("modules", "wallpaper"),
        ["settings", ..] => ("modules", "settings"),
        ["power"] | ["power", "menu", ..] => ("modules", "power-menu"),
        ["power", "lock"] | ["lock", ..] => ("modules", "lock"),
        ["agent", "focus", ..] => ("modules", "agent-focus"),
        ["bar", "style", "toggle"] | ["bar", "toggle-style"] => ("modules", "bar-layout"),
        ["notify", "center", ..] | ["notifications", "toggle" | "open"] => ("modules", "notification-center"),
        ["screenshot", "region" | "area"] => ("screenshots", "screenshot-region"),
        ["screenshot", "screen" | "full" | "output"] => ("screenshots", "screenshot-screen"),
        ["screenshot", "window"] => ("screenshots", "screenshot-window"),
        ["screenshot"] | ["screenshot", "tool" | "menu" | "toggle"] => ("screenshots", "screenshot-tool"),
        ["volume", "up", ..] => ("media", "volume-up"),
        ["volume", "down", ..] => ("media", "volume-down"),
        ["volume", "toggle-mute" | "mute"] => ("media", "volume-mute"),
        ["mic", "toggle-mute" | "mute"] => ("media", "mic-mute"),
        ["brightness", "up", ..] => ("media", "brightness-up"),
        ["brightness", "down", ..] => ("media", "brightness-down"),
        ["media", "play-pause"] => ("media", "media-play-pause"),
        ["media", "play"] => ("media", "media-play"),
        ["media", "pause"] => ("media", "media-pause"),
        ["media", "stop"] => ("media", "media-stop"),
        ["media", "next"] => ("media", "media-next"),
        ["media", "previous"] => ("media", "media-previous"),
        _ => return None,
    })
}

/// La acción de una línea de comando completa (`foo launcher toggle`), o `None` si no es de foo.
fn command_action(argv: &[&str]) -> Option<(&'static str, &'static str)> {
    let (program, args) = argv.split_first()?;
    let program = program.rsplit('/').next().unwrap_or(program);
    (program == "foo").then(|| foo_action(args)).flatten()
}

/// La acción en palabras.
pub fn label(action: &str) -> Option<String> {
    Some(match action {
        "launcher" => t!("compositor-keys-launcher"),
        "launcher-beside" => t!("compositor-keys-launcher-beside"),
        "launcher-packages" => t!("compositor-keys-launcher-packages"),
        "browser" => t!("compositor-keys-browser"),
        "emoji" => t!("compositor-keys-emoji"),
        "clipboard" => t!("compositor-keys-clipboard"),
        "terminal" => t!("compositor-keys-terminal"),
        "files" => t!("compositor-keys-files"),
        "wallpaper" => t!("compositor-keys-wallpaper"),
        "settings" => t!("compositor-keys-settings"),
        "power-menu" => t!("compositor-keys-power-menu"),
        "lock" => t!("compositor-keys-lock"),
        "agent-focus" => t!("compositor-keys-agent-focus"),
        "agent-claude" => t!("compositor-keys-agent-claude"),
        "agent-opencode" => t!("compositor-keys-agent-opencode"),
        "bar-layout" => t!("compositor-keys-bar-layout"),
        "notification-center" => t!("compositor-keys-notification-center"),
        "screenshot-region" => t!("compositor-keys-screenshot-region"),
        "screenshot-screen" => t!("compositor-keys-screenshot-screen"),
        "screenshot-window" => t!("compositor-keys-screenshot-window"),
        "screenshot-tool" => t!("compositor-keys-screenshot-tool"),
        "volume-up" => t!("compositor-keys-volume-up"),
        "volume-down" => t!("compositor-keys-volume-down"),
        "volume-mute" => t!("compositor-keys-volume-mute"),
        "mic-mute" => t!("compositor-keys-mic-mute"),
        "brightness-up" => t!("compositor-keys-brightness-up"),
        "brightness-down" => t!("compositor-keys-brightness-down"),
        "media-play-pause" => t!("compositor-keys-media-play-pause"),
        "media-play" => t!("compositor-keys-media-play"),
        "media-pause" => t!("compositor-keys-media-pause"),
        "media-stop" => t!("compositor-keys-media-stop"),
        "media-next" => t!("compositor-keys-media-next"),
        "media-previous" => t!("compositor-keys-media-previous"),
        _ => return None,
    })
}

/// Una tecla en palabras. Los nombres son los de xkb (niri los escribe así y Hyprland también, sin
/// importar mayúsculas). Lo que no está acá sale tal cual (una letra, en mayúscula).
pub fn key_name(key: &str) -> String {
    let lower = key.to_ascii_lowercase();
    let name = match lower.as_str() {
        "mod" | "super" | "super_l" | "super_r" | "win" => "Super".to_string(),
        "ctrl" | "control" | "control_l" | "control_r" => "Ctrl".to_string(),
        "shift" | "shift_l" | "shift_r" => "Shift".to_string(),
        "alt" | "alt_l" | "alt_r" | "mod1" => "Alt".to_string(),
        "altgr" | "iso_level3_shift" => "AltGr".to_string(),
        "space" => t!("compositor-key-space"),
        "return" | "enter" | "kp_enter" => t!("compositor-key-enter"),
        "escape" => t!("compositor-key-escape"),
        "print" => t!("compositor-key-print"),
        "tab" => t!("compositor-key-tab"),
        "delete" => t!("compositor-key-delete"),
        "backspace" => t!("compositor-key-backspace"),
        "home" => t!("compositor-key-home"),
        "end" => t!("compositor-key-end"),
        "page_up" | "prior" => t!("compositor-key-page-up"),
        "page_down" | "next" => t!("compositor-key-page-down"),
        "left" => "←".to_string(),
        "right" => "→".to_string(),
        "up" => "↑".to_string(),
        "down" => "↓".to_string(),
        "slash" => "/".to_string(),
        "comma" => ",".to_string(),
        "period" => ".".to_string(),
        "minus" => "-".to_string(),
        "equal" => "=".to_string(),
        "bracketleft" => "[".to_string(),
        "bracketright" => "]".to_string(),
        "xf86audioraisevolume" => t!("compositor-key-volume-up"),
        "xf86audiolowervolume" => t!("compositor-key-volume-down"),
        "xf86audiomute" => t!("compositor-key-mute"),
        "xf86audiomicmute" => t!("compositor-key-mic-mute"),
        "xf86monbrightnessup" => t!("compositor-key-brightness-up"),
        "xf86monbrightnessdown" => t!("compositor-key-brightness-down"),
        "xf86audioplay" => t!("compositor-key-play"),
        "xf86audiopause" => t!("compositor-key-pause"),
        "xf86audiostop" => t!("compositor-key-stop"),
        "xf86audionext" => t!("compositor-key-next"),
        "xf86audioprev" => t!("compositor-key-previous"),
        _ if key.chars().count() == 1 => key.to_uppercase(),
        _ => key.to_string(),
    };
    name
}

/// `Super + Espacio`: los modificadores en un orden fijo y la tecla al final.
fn combo(modifiers: &[&str], key: &str) -> String {
    let order = ["Super", "Ctrl", "Alt", "AltGr", "Shift"];
    let mut names: Vec<String> = modifiers.iter().map(|m| key_name(m)).collect();
    names.sort_by_key(|n| order.iter().position(|o| o == n).unwrap_or(order.len()));
    names.dedup();
    names.push(key_name(key));
    names.join(" + ")
}

fn bind(group: &str, action: &str, combo: String) -> Option<Bind> {
    Some(Bind { group: group.into(), action: action.into(), label: label(action)?, combo })
}

// ---------------------------------------------------------------- niri

/// Los atajos de foo de un archivo de niri (`binds { … }`).
pub fn parse_niri(text: &str) -> Vec<Bind> {
    let Some(start) = find_binds_block(text) else { return Vec::new() };
    let mut out = Vec::new();
    let mut statement = String::new();
    let mut depth = 0usize;
    for line in text[start..].lines() {
        let line = strip_comment(line);
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        if depth == 0 && trimmed.starts_with('}') {
            break; // Fin del bloque `binds`.
        }
        statement.push_str(trimmed);
        statement.push(' ');
        depth += trimmed.matches('{').count();
        depth = depth.saturating_sub(trimmed.matches('}').count());
        if depth == 0 {
            if let Some(b) = niri_bind(statement.trim()) {
                out.push(b);
            }
            statement.clear();
        }
    }
    out
}

/// Dónde empieza lo de adentro de `binds {` (fuera de comentarios).
fn find_binds_block(text: &str) -> Option<usize> {
    let mut offset = 0;
    for line in text.split_inclusive('\n') {
        let code = strip_comment(line);
        if code.trim_start().starts_with("binds") && code.contains('{') {
            return Some(offset + line.len());
        }
        offset += line.len();
    }
    None
}

/// La línea sin el comentario `//` (fuera de comillas).
fn strip_comment(line: &str) -> &str {
    let mut quoted = false;
    let bytes = line.as_bytes();
    for (i, c) in line.char_indices() {
        match c {
            '"' if i == 0 || bytes[i - 1] != b'\\' => quoted = !quoted,
            '/' if !quoted && bytes.get(i + 1) == Some(&b'/') => return &line[..i],
            _ => {}
        }
    }
    line
}

/// Un atajo: `Mod+Space hotkey-overlay-title="…" { spawn "foo" "launcher" "toggle"; }`.
fn niri_bind(statement: &str) -> Option<Bind> {
    // `/-` comenta el nodo entero en KDL.
    if statement.starts_with("/-") {
        return None;
    }
    let keys = statement.split_whitespace().next()?;
    let open = statement.find('{')?;
    let close = statement.rfind('}')?;
    let body = statement.get(open + 1..close)?.trim().trim_end_matches(';').trim();
    let (action, rest) = body.split_once(char::is_whitespace).unwrap_or((body, ""));
    let (group, action) = match action {
        "spawn" => command_action(&quoted(rest).iter().map(String::as_str).collect::<Vec<_>>())?,
        "spawn-sh" => {
            let line = quoted(rest).into_iter().next()?;
            command_action(&line.split_whitespace().collect::<Vec<_>>())?
        }
        "screenshot" => ("screenshots", "screenshot-region"),
        "screenshot-screen" => ("screenshots", "screenshot-screen"),
        "screenshot-window" => ("screenshots", "screenshot-window"),
        _ => return None,
    };
    let mut parts: Vec<&str> = keys.split('+').collect();
    let key = parts.pop()?;
    bind(group, action, combo(&parts, key))
}

/// Los textos entre comillas de los argumentos de una acción de KDL.
fn quoted(text: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut chars = text.chars();
    while let Some(c) = chars.next() {
        if c != '"' {
            continue;
        }
        let mut s = String::new();
        while let Some(c) = chars.next() {
            match c {
                '\\' => {
                    if let Some(next) = chars.next() {
                        s.push(next);
                    }
                }
                '"' => break,
                c => s.push(c),
            }
        }
        out.push(s);
    }
    out
}

/// El `foo-binds.kdl` que hay que leer: el de la persona, el del paquete o el del repositorio.
pub fn niri_binds_file() -> Option<PathBuf> {
    let config = std::env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .filter(|p| p.is_absolute())
        .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".config")));
    let user = config.map(|c| c.join("niri/foo-binds.kdl"));
    let packaged = PathBuf::from("/usr/share/foo/compositors/niri/foo-binds.kdl");
    let repo = std::env::current_dir()
        .ok()
        .and_then(|cwd| {
            cwd.ancestors().map(|d| d.join("compositors/niri/foo-binds.kdl")).find(|p| p.is_file())
        })
        .or_else(|| Some(Path::new(env!("CARGO_MANIFEST_DIR")).join("../../compositors/niri/foo-binds.kdl")));
    user.into_iter().chain([packaged]).chain(repo).find(|p| p.is_file())
}

// ---------------------------------------------------------------- Hyprland

/// Los atajos de foo de `hyprctl binds -j`.
pub fn parse_hyprland(text: &str) -> Vec<Bind> {
    let Ok(Value::Array(list)) = serde_json::from_str::<Value>(text) else { return Vec::new() };
    list.iter()
        .filter_map(|b| {
            if b.get("submap").and_then(Value::as_str).is_some_and(|s| !s.is_empty()) {
                return None;
            }
            if b.get("dispatcher").and_then(Value::as_str)? != "exec" {
                return None;
            }
            let arg = b.get("arg").and_then(Value::as_str)?;
            let (group, action) = command_action(&arg.split_whitespace().collect::<Vec<_>>())?;
            let key = b.get("key").and_then(Value::as_str).filter(|k| !k.is_empty())?;
            let mask = b.get("modmask").and_then(Value::as_u64).unwrap_or(0);
            bind(group, action, combo(&hyprland_modifiers(mask), key))
        })
        .collect()
}

/// Los modificadores de la máscara de Hyprland (la de X11: Shift 1, Ctrl 4, Alt 8, Super 64).
fn hyprland_modifiers(mask: u64) -> Vec<&'static str> {
    [(64, "Super"), (4, "Ctrl"), (8, "Alt"), (128, "AltGr"), (1, "Shift")]
        .into_iter()
        .filter(|(bit, _)| mask & bit != 0)
        .map(|(_, name)| name)
        .collect()
}

/// Los atajos de foo del compositor que corre (ver [`crate::detect`]). Sin compositor, los del archivo
/// de niri. Nunca falla: si no se puede leer nada, la lista queda vacía.
pub fn read() -> Vec<Bind> {
    match crate::detect() {
        Some(crate::Kind::Hyprland) => hyprctl_binds().map(|t| parse_hyprland(&t)).unwrap_or_default(),
        _ => niri_binds_file()
            .and_then(|f| std::fs::read_to_string(f).ok())
            .map(|t| parse_niri(&t))
            .unwrap_or_default(),
    }
}

fn hyprctl_binds() -> Option<String> {
    let out = std::process::Command::new("hyprctl")
        .args(["binds", "-j"])
        .stdin(std::process::Stdio::null())
        .output()
        .ok()?;
    out.status.success().then(|| String::from_utf8_lossy(&out.stdout).into_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn short(binds: &[Bind]) -> Vec<(String, String, String)> {
        binds.iter().map(|b| (b.group.clone(), b.action.clone(), b.combo.clone())).collect()
    }

    fn triple(group: &str, action: &str, combo: &str) -> (String, String, String) {
        (group.into(), action.into(), combo.into())
    }

    #[test]
    fn the_repo_binds_file_gives_the_foo_actions_only() {
        foo_i18n::set_language("es");
        let text = std::fs::read_to_string(
            Path::new(env!("CARGO_MANIFEST_DIR")).join("../../compositors/niri/foo-binds.kdl"),
        )
        .unwrap();
        let binds = parse_niri(&text);
        let got = short(&binds);
        for expected in [
            triple("modules", "launcher", "Super + Espacio"),
            triple("modules", "terminal", "Super + Enter"),
            triple("modules", "launcher-beside", "Super + Ctrl + Espacio"),
            triple("modules", "browser", "Super + Ctrl + F"),
            triple("modules", "settings", "Super + H"),
            triple("modules", "files", "Super + F"),
            triple("modules", "power-menu", "Super + Supr"),
            triple("modules", "launcher-packages", "Super + Ctrl + P"),
            triple("modules", "agent-claude", "Super + Ctrl + C"),
            triple("modules", "agent-opencode", "Super + Ctrl + O"),
            triple("modules", "agent-focus", "Super + A"),
            triple("media", "volume-up", "Tecla de volumen +"),
            triple("media", "volume-mute", "Tecla de silencio"),
            triple("media", "brightness-down", "Tecla de brillo −"),
            triple("screenshots", "screenshot-region", "Impr Pant"),
            triple("screenshots", "screenshot-screen", "Ctrl + Impr Pant"),
            triple("screenshots", "screenshot-window", "Alt + Impr Pant"),
        ] {
            assert!(got.contains(&expected), "falta {expected:?} en {got:?}");
        }
        // Lo de ventanas y espacios no es de foo.
        assert!(!binds.iter().any(|b| b.combo == "Super + Q"));
        // Cada uno tiene su nombre en palabras.
        let launcher = binds.iter().find(|b| b.action == "launcher").unwrap();
        assert_eq!(launcher.label, "Lanzador de aplicaciones");
        assert!(binds
            .iter()
            .all(|b| !b.label.starts_with("compositor-") && !b.combo.contains("compositor-")));
    }

    #[test]
    fn niri_parsing_handles_comments_multiline_and_spawn_sh() {
        foo_i18n::set_language("es");
        let text = r#"
// binds { Mod+X { spawn "foo" "terminal"; } }
input { keyboard { } }
binds {
    // Mod+Z { spawn "foo" "settings"; }
    /-Mod+Y { spawn "foo" "files"; }
    Mod+Shift+Print hotkey-overlay-title="foo: region // test" {
        spawn "foo" "screenshot" "region";
    }
    Super+Alt+E { spawn-sh "foo launcher toggle emoji"; }
    Mod+V { spawn "/usr/bin/foo" "launcher" "open" "clipboard"; }
    Mod+Q { close-window; }
    Mod+P { spawn "other" "launcher"; }
}
other { Mod+N { spawn "foo" "files"; } }
"#;
        let got = short(&parse_niri(text));
        assert_eq!(
            got,
            [
                triple("screenshots", "screenshot-region", "Super + Shift + Impr Pant"),
                triple("modules", "emoji", "Super + Alt + E"),
                triple("modules", "clipboard", "Super + V"),
            ]
        );
        assert!(parse_niri("sin bloque de atajos").is_empty());
    }

    #[test]
    fn hyprland_binds_come_from_hyprctl_json() {
        foo_i18n::set_language("es");
        let json = r#"[
          {"locked":false,"modmask":64,"submap":"","key":"SPACE","dispatcher":"exec","arg":"foo launcher toggle"},
          {"locked":true,"modmask":0,"submap":"","key":"XF86AudioRaiseVolume","dispatcher":"exec","arg":"foo volume up 5"},
          {"modmask":1,"submap":"","key":"Print","dispatcher":"exec","arg":"foo screenshot region"},
          {"modmask":68,"submap":"","key":"ESCAPE","dispatcher":"exec","arg":"foo power menu"},
          {"modmask":64,"submap":"","key":"Q","dispatcher":"killactive","arg":""},
          {"modmask":64,"submap":"resize","key":"H","dispatcher":"exec","arg":"foo settings"},
          {"modmask":64,"submap":"","key":"B","dispatcher":"exec","arg":"firefox"}
        ]"#;
        assert_eq!(
            short(&parse_hyprland(json)),
            [
                triple("modules", "launcher", "Super + Espacio"),
                triple("media", "volume-up", "Tecla de volumen +"),
                triple("screenshots", "screenshot-region", "Shift + Impr Pant"),
                triple("modules", "power-menu", "Super + Ctrl + Esc"),
            ]
        );
        assert!(parse_hyprland("no es json").is_empty());
    }

    #[test]
    fn every_action_and_key_has_its_words_in_english_too() {
        let en = foo_i18n::Localizer::new("en");
        assert_eq!(en.format("compositor-key-space", &[]), "Space");
        assert_eq!(en.format("compositor-key-print", &[]), "Print Screen");
        assert_eq!(en.format("compositor-keys-launcher", &[]), "App launcher");
        foo_i18n::set_language("es");
        for action in [
            "launcher",
            "emoji",
            "clipboard",
            "terminal",
            "files",
            "wallpaper",
            "settings",
            "power-menu",
            "lock",
            "agent-focus",
            "bar-layout",
            "notification-center",
            "screenshot-region",
            "screenshot-screen",
            "screenshot-window",
            "screenshot-tool",
            "volume-up",
            "volume-down",
            "volume-mute",
            "mic-mute",
            "brightness-up",
            "brightness-down",
            "media-play-pause",
            "media-play",
            "media-pause",
            "media-stop",
            "media-next",
            "media-previous",
        ] {
            assert!(label(action).is_some(), "{action}");
        }
        assert_eq!(label("explotar"), None);
        assert_eq!(key_name("XF86AudioMicMute"), "Tecla de silenciar el micrófono");
        assert_eq!(key_name("Page_Down"), "Av Pág");
        assert_eq!(key_name("q"), "Q");
        assert_eq!(key_name("F5"), "F5");
    }
}
