//! Emojis del lanzador: la tabla, la búsqueda y el copiado al portapapeles.
//!
//! La tabla (`data/emoji.tsv`) la genera `tools/gen_emoji.py` a partir de Unicode y CLDR, con el
//! nombre en español e inglés y palabras clave de cada emoji, y va incrustada en el binario. Se
//! busca en los dos idiomas a la vez, sin distinguir mayúsculas ni acentos.
//!
//! Para verlos hace falta una fuente de emojis instalada (por ejemplo `noto-fonts-emoji`): sin ella
//! se dibujan como cuadros. Para copiarlos hace falta `wl-copy` (`wl-clipboard`) y para escribirlos en la
//! ventana que estaba enfocada, `wtype`: foo es solo para Wayland.

use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::OnceLock;
use std::time::{Duration, Instant};

use foo_i18n::t;

use crate::history::History;
use crate::search::{fold, frecency, text_score};
use crate::{Error, Result};

const DATA: &str = include_str!("../data/emoji.tsv");

#[derive(Debug, Clone)]
pub struct Emoji {
    pub emoji: String,
    /// Grupo de Unicode, en inglés (`Smileys & Emotion`).
    pub group: String,
    pub name_es: String,
    pub name_en: String,
    pub keywords: Vec<String>,
    folded_es: String,
    folded_en: String,
    folded_keywords: Vec<String>,
}

/// Todos los emojis, en el orden de Unicode (caras, personas, animales...).
pub fn all() -> &'static [Emoji] {
    static ALL: OnceLock<Vec<Emoji>> = OnceLock::new();
    ALL.get_or_init(|| parse(DATA))
}

/// Interpreta una tabla: `emoji`, grupo, nombre en español, nombre en inglés y palabras clave
/// separadas por `|`, todo separado por tabuladores. Las líneas que empiezan con `#` son comentarios.
pub fn parse(table: &str) -> Vec<Emoji> {
    table
        .lines()
        .filter(|l| !l.is_empty() && !l.starts_with('#'))
        .filter_map(|line| {
            let mut fields = line.split('\t');
            let (emoji, group, name_es, name_en) =
                (fields.next()?, fields.next()?, fields.next()?, fields.next()?);
            let keywords: Vec<String> = fields
                .next()
                .unwrap_or("")
                .split('|')
                .filter(|k| !k.is_empty())
                .map(str::to_string)
                .collect();
            Some(Emoji {
                folded_es: fold(name_es),
                folded_en: fold(name_en),
                folded_keywords: keywords.iter().map(|k| fold(k)).collect(),
                emoji: emoji.to_string(),
                group: group.to_string(),
                name_es: name_es.to_string(),
                name_en: name_en.to_string(),
                keywords,
            })
        })
        .collect()
}

/// El emoji `text`, si está en la tabla.
pub fn find(text: &str) -> Option<&'static Emoji> {
    all().iter().find(|e| e.emoji == text)
}

/// Clave con la que se anota el uso de un emoji en el historial.
pub fn history_id(emoji: &str) -> String {
    format!("emoji:{emoji}")
}

/// Busca `query` y devuelve hasta `limit` emojis, de mejor a peor. Cada palabra tiene que coincidir
/// con el nombre (en español o en inglés) o con una palabra clave; el nombre pesa más. Entre
/// coincidencias parecidas gana el que más se usa. Sin búsqueda, primero los más usados y después
/// todos en el orden de Unicode.
pub fn search<'a>(
    emojis: &'a [Emoji],
    query: &str,
    limit: usize,
    history: &History,
    now: u64,
) -> Vec<&'a Emoji> {
    let tokens: Vec<String> = fold(query).split_whitespace().map(str::to_string).collect();
    let mut scored: Vec<(f64, usize, &Emoji)> = emojis
        .iter()
        .enumerate()
        .filter_map(|(order, e)| {
            let text = if tokens.is_empty() { 0.0 } else { score(e, &tokens)? };
            Some((text + frecency(history.launches.get(&history_id(&e.emoji)), now), order, e))
        })
        .collect();
    // A igual puntaje, el orden de Unicode.
    scored.sort_by(|a, b| b.0.partial_cmp(&a.0).unwrap_or(std::cmp::Ordering::Equal).then(a.1.cmp(&b.1)));
    scored.into_iter().take(limit).map(|(_, _, e)| e).collect()
}

/// Puntaje de una palabra **entera** dentro de un texto, mejor cuanto más al principio y más corto es
/// el texto. Un nombre puede tener la palabra buscada entera (`cara sonriendo`) o solo empezar con
/// ella (`caracol`): para emojis lo primero es lo que se busca casi siempre.
fn whole_word(token: &str, text: &str) -> f64 {
    text.split(|c: char| !c.is_alphanumeric())
        .filter(|w| !w.is_empty())
        .position(|w| w == token)
        .map_or(0.0, |index| 95.0 - index as f64 - text.len() as f64 * 0.05)
}

fn score(emoji: &Emoji, tokens: &[String]) -> Option<f64> {
    let mut total = 0.0;
    for token in tokens {
        let by = |text: &str| text_score(token, text, false).max(whole_word(token, text));
        let mut best = by(&emoji.folded_es).max(0.9 * by(&emoji.folded_en));
        for keyword in &emoji.folded_keywords {
            best = best.max(0.6 * by(keyword));
        }
        if best <= 0.0 {
            return None;
        }
        total += best;
    }
    Some(total)
}

/// El comando que copia texto desde su entrada estándar al portapapeles: `wl-copy`. `None` si no
/// está instalado. foo es solo para Wayland: no hay alternativa para X11.
pub fn clipboard_command(path: &[PathBuf]) -> Option<Vec<String>> {
    path.iter()
        .any(|dir| is_executable(&dir.join("wl-copy")))
        .then(|| ["wl-copy", "--type", "text/plain"].map(String::from).to_vec())
}

fn is_executable(path: &Path) -> bool {
    use std::os::unix::fs::PermissionsExt;
    std::fs::metadata(path).is_ok_and(|m| m.is_file() && m.permissions().mode() & 0o111 != 0)
}

/// Copia un emoji de la tabla al portapapeles. Solo acepta emojis de la tabla: no es una forma de
/// escribir texto cualquiera en el portapapeles.
pub fn copy(emoji: &str, path: &[PathBuf]) -> Result<()> {
    if find(emoji).is_none() {
        return Err(Error::Invalid(t!("apps-emoji-unknown", emoji = emoji)));
    }
    let argv = clipboard_command(path).ok_or_else(|| Error::Launch(t!("apps-emoji-no-wl-copy")))?;
    let mut child = crate::spawn(
        Command::new(resolve(&argv[0], path))
            .args(&argv[1..])
            .stdin(Stdio::piped())
            .stdout(Stdio::null())
            .stderr(Stdio::null()),
    )
    .map_err(|e| {
        Error::Launch(t!("apps-emoji-run-failed", program = argv[0].as_str(), error = e.to_string()))
    })?;
    child
        .stdin
        .take()
        .ok_or_else(|| Error::Launch(t!("apps-emoji-clipboard-write-failed")))?
        .write_all(emoji.as_bytes())
        .map_err(|e| Error::Launch(t!("apps-emoji-clipboard-write-error", error = e.to_string())))?;
    // `wl-copy` se separa solo para seguir sirviendo el portapapeles y su proceso original termina
    // enseguida. Si no termina, se lo deja: ya recibió el texto.
    let deadline = Instant::now() + Duration::from_secs(3);
    while Instant::now() < deadline {
        match child.try_wait() {
            Ok(Some(status)) if !status.success() => {
                return Err(Error::Launch(t!("apps-emoji-copy-failed", program = argv[0].as_str())));
            }
            Ok(Some(_)) => return Ok(()),
            _ => std::thread::sleep(Duration::from_millis(20)),
        }
    }
    Ok(())
}

/// La ruta de `program` dentro de `path` (o el nombre solo, para que lo busque el sistema).
fn resolve(program: &str, path: &[PathBuf]) -> PathBuf {
    path.iter()
        .map(|dir| dir.join(program))
        .find(|p| is_executable(p))
        .unwrap_or_else(|| PathBuf::from(program))
}

/// Qué pasó con un emoji que se quiso pegar.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Pasted {
    /// Quedó en el portapapeles (siempre se intenta, así se puede pegar a mano con Ctrl+V).
    pub copied: bool,
    /// Se escribió en la ventana enfocada.
    pub typed: bool,
    /// Por qué no se pudo escribir (o copiar), para avisar.
    pub note: Option<String>,
}

/// Cuánto se espera antes de escribir, por defecto: lo que tarda el lanzador en cerrarse y
/// devolverle el foco a la ventana donde estabas. Si se escribe antes, las teclas caen en el
/// lanzador y se pierden.
pub const DEFAULT_PASTE_DELAY: Duration = Duration::from_millis(200);

/// Pega un emoji de la tabla en la ventana enfocada: lo copia al portapapeles y, pasado `delay`,
/// lo **escribe** con `wtype` (el protocolo de teclado virtual de Wayland). Escribirlo y no
/// simular Ctrl+V sirve también en los terminales, donde se pega con Ctrl+Shift+V.
///
/// Solo acepta emojis de la tabla (como [`copy`]): no es una forma de escribir texto cualquiera en
/// otra ventana. Si no hay `wtype` o el compositor no lo soporta, el emoji queda copiado y la nota
/// lo explica; solo es un error si no se pudo ni copiar ni escribir.
pub fn paste(emoji: &str, path: &[PathBuf], delay: Duration) -> Result<Pasted> {
    if find(emoji).is_none() {
        return Err(Error::Invalid(t!("apps-emoji-unknown", emoji = emoji)));
    }
    let copy_result = copy(emoji, path);
    let copied = copy_result.is_ok();

    // Por qué no se pudo escribir: `None` si no hay `wtype`, `Some(motivo)` si falló.
    let wtype = resolve("wtype", path);
    let typing: std::result::Result<(), Option<String>> = if is_executable(&wtype) {
        std::thread::sleep(delay);
        type_text(&wtype, emoji).map_err(Some)
    } else {
        Err(None)
    };
    let typed = typing.is_ok();

    match (copied, typed, copy_result) {
        (false, false, Err(e)) => Err(e),
        (copied, typed, _) => {
            // Si no se escribió, quedó copiado (si no, ya devolvió el error).
            let note = match typing {
                Ok(()) if !copied => Some(t!("apps-emoji-typed-not-copied")),
                Ok(()) => None,
                Err(Some(why)) => Some(t!("apps-emoji-type-failed-copied", reason = why)),
                Err(None) => Some(t!("apps-emoji-no-wtype-copied")),
            };
            Ok(Pasted { copied, typed, note })
        }
    }
}

/// Escribe `text` en la ventana enfocada con `wtype`. Si `wtype` falla devuelve lo que dijo.
///
/// `wtype` decodifica sus argumentos con la configuración regional del proceso: con la `C` de una
/// sesión sin `LANG` (frecuente al arrancar la shell desde el compositor) no puede leer un emoji y
/// falla con «Failed to deencode input argv». Se lo lanza con `LC_ALL=C.UTF-8`, que trae glibc y no
/// depende de qué locales haya generado la distribución.
fn type_text(wtype: &Path, text: &str) -> std::result::Result<(), String> {
    let mut child = crate::spawn(
        Command::new(wtype)
            .args(["--", text])
            .env("LC_ALL", "C.UTF-8")
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::piped()),
    )
    .map_err(|e| t!("apps-emoji-run-failed", program = "wtype", error = e.to_string()))?;
    let deadline = Instant::now() + Duration::from_secs(3);
    loop {
        match child.try_wait() {
            Ok(Some(status)) if status.success() => return Ok(()),
            Ok(Some(_)) => {
                let mut said = String::new();
                if let Some(mut err) = child.stderr.take() {
                    let _ = std::io::Read::read_to_string(&mut err, &mut said);
                }
                let said = said.trim();
                return Err(if said.is_empty() { t!("apps-emoji-wtype-failed") } else { said.to_string() });
            }
            Ok(None) if Instant::now() < deadline => std::thread::sleep(Duration::from_millis(10)),
            _ => {
                let _ = child.kill();
                let _ = child.wait();
                return Err(t!("apps-emoji-wtype-timeout"));
            }
        }
    }
}

/// Hay una fuente de emojis **a color** instalada (`fc-list` encuentra alguna con 😀 y `color=true`).
/// Sin ella se ven como cuadros o en blanco y negro: algunas fuentes comunes (DejaVu) dicen tener
/// el 😀 pero no alcanzan, por eso se pide que sea a color.
pub fn font_available(path: &[PathBuf]) -> bool {
    let Some(fc_list) = path.iter().map(|d| d.join("fc-list")).find(|p| is_executable(p)) else {
        // Sin `fc-list` no se puede saber: no se avisa de algo que quizás no es cierto.
        return true;
    };
    Command::new(fc_list)
        .args([":charset=1f600:color=true", "family"])
        .stdin(Stdio::null())
        .stderr(Stdio::null())
        .output()
        .map(|o| o.status.success() && !String::from_utf8_lossy(&o.stdout).trim().is_empty())
        .unwrap_or(true)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn names(found: &[&Emoji]) -> Vec<String> {
        found.iter().map(|e| e.name_es.clone()).collect()
    }

    fn find_all(query: &str) -> Vec<String> {
        names(&search(all(), query, 10, &History::default(), 0))
    }

    #[test]
    fn the_table_has_what_it_should() {
        let emojis = all();
        assert!(emojis.len() > 1800, "{}", emojis.len());
        let smile = find("😀").expect("la carita sonriente");
        assert_eq!((smile.name_es.as_str(), smile.name_en.as_str()), ("cara sonriendo", "grinning face"));
        assert!(smile.keywords.iter().any(|k| k == "feliz") && smile.keywords.iter().any(|k| k == "happy"));
        // Hay banderas, secuencias con ZWJ y nada de tonos de piel.
        assert!(find("🇦🇷").is_some());
        assert!(find("👨\u{200d}💻").is_some());
        assert!(!emojis.iter().any(|e| e.emoji.chars().any(|c| ('\u{1F3FB}'..='\u{1F3FF}').contains(&c))));
        // Todos tienen nombre y ninguno repite.
        assert!(emojis.iter().all(|e| !e.name_es.is_empty() && !e.name_en.is_empty()));
        let mut seen = std::collections::HashSet::new();
        assert!(emojis.iter().all(|e| seen.insert(e.emoji.clone())));
    }

    #[test]
    fn parses_a_table() {
        let table = "# comentario\n😀\tG\tcara\tface\tfeliz|happy\n\n🐱\tA\tgato\tcat\t\nmal formada\n";
        let parsed = parse(table);
        assert_eq!(parsed.len(), 2);
        assert_eq!(parsed[0].keywords, ["feliz", "happy"]);
        assert!(parsed[1].keywords.is_empty());
    }

    #[test]
    fn finds_by_spanish_and_english_names_and_keywords() {
        assert_eq!(find_all("gato")[0], "gato");
        assert_eq!(find_all("cat")[0], "gato");
        // Por palabra clave, sin acentos.
        assert!(find_all("corazon").iter().any(|n| n.contains("corazón")));
        // Cada palabra tiene que coincidir.
        let both = find_all("cara feliz");
        assert!(!both.is_empty() && both.iter().all(|n| !n.is_empty()));
        assert!(find_all("zzzzxq").is_empty());
    }

    #[test]
    fn a_whole_word_beats_a_longer_word_that_starts_with_it() {
        // `caracol` empieza con "cara", pero quien busca "cara" quiere caras.
        let found = names(&search(all(), "cara", 6, &History::default(), 0));
        assert!(found.iter().all(|n| n.split_whitespace().any(|w| w == "cara")), "{found:?}");
        // Con la palabra entera de otro nombre pasa lo mismo en inglés.
        let english = search(all(), "face", 6, &History::default(), 0);
        assert!(english.iter().all(|e| e.name_en.split_whitespace().any(|w| w == "face")), "{english:?}");
        // Lo que solo empieza con la palabra sigue apareciendo, pero después.
        let all_hits = names(&search(all(), "cara", 500, &History::default(), 0));
        let snail = all_hits.iter().position(|n| n == "caracol").expect("el caracol sigue estando");
        assert!(snail > 5);
    }

    #[test]
    fn an_exact_name_comes_first() {
        let found = search(all(), "fuego", 5, &History::default(), 0);
        assert_eq!(found[0].emoji, "🔥");
        let flag = search(all(), "argentina", 3, &History::default(), 0);
        assert_eq!(flag[0].emoji, "🇦🇷");
    }

    #[test]
    fn empty_query_lists_by_use_then_unicode_order() {
        let mut history = History::default();
        history.record(&history_id("🔥"), 1000);
        history.record(&history_id("🔥"), 1100);
        history.record(&history_id("🐱"), 1000);
        let found = search(all(), "", 5, &history, 1200);
        assert_eq!(found[0].emoji, "🔥");
        assert_eq!(found[1].emoji, "🐱");
        // Después, el orden de Unicode: arranca con las caras.
        assert_eq!(found[2].emoji, all()[0].emoji);
        assert_eq!(search(all(), "", usize::MAX, &history, 0).len(), all().len());
    }

    #[test]
    fn use_breaks_ties_between_similar_matches() {
        let mut history = History::default();
        let base = search(all(), "corazon", 30, &History::default(), 0);
        let last = base.last().unwrap().emoji.clone();
        for _ in 0..20 {
            history.record(&history_id(&last), 1000);
        }
        let boosted = search(all(), "corazon", 30, &history, 1000);
        let position = |list: &[&Emoji]| list.iter().position(|e| e.emoji == last).unwrap();
        assert!(position(&boosted) < position(&base));
    }

    #[test]
    fn the_clipboard_tool_is_wl_copy() {
        use std::os::unix::fs::PermissionsExt;
        let dir = std::env::temp_dir().join(format!("foo-clip-test-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let make = |name: &str| {
            let p = dir.join(name);
            std::fs::write(&p, "#!/bin/sh\n").unwrap();
            std::fs::set_permissions(&p, std::fs::Permissions::from_mode(0o755)).unwrap();
        };
        let path = [dir.clone()];
        assert!(clipboard_command(&path).is_none());
        // Las herramientas de X11 no sirven: foo es solo para Wayland.
        make("xclip");
        make("xsel");
        assert!(clipboard_command(&path).is_none());
        make("wl-copy");
        assert_eq!(clipboard_command(&path).unwrap()[0], "wl-copy");
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// Un directorio con un `wl-copy` y un `wtype` de mentira: el primero guarda lo que recibe, el
    /// segundo anota sus argumentos y lo que había en el portapapeles cuando lo llamaron.
    fn paste_world(name: &str, wl_copy: bool, wtype: Option<&str>) -> (PathBuf, Vec<PathBuf>) {
        use std::os::unix::fs::PermissionsExt;
        let dir = std::env::temp_dir().join(format!("foo-paste-test-{}-{name}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let write = |program: &str, body: String| {
            let p = dir.join(program);
            std::fs::write(&p, format!("#!/bin/sh\n{body}\n")).unwrap();
            std::fs::set_permissions(&p, std::fs::Permissions::from_mode(0o755)).unwrap();
        };
        if wl_copy {
            write("wl-copy", format!("cat > {}/clip.txt", dir.display()));
        }
        if let Some(body) = wtype {
            write("wtype", format!("echo \"$@\" > {d}/typed.txt\necho \"$LC_ALL\" > {d}/locale.txt\ncat {d}/clip.txt > {d}/clip_when_typed.txt 2>/dev/null || true\n{body}", d = dir.display()));
        }
        (dir.clone(), vec![dir])
    }

    #[test]
    fn paste_copies_then_types_the_emoji() {
        let (dir, path) = paste_world("ok", true, Some(""));
        let started = Instant::now();
        let pasted = paste("🔥", &path, Duration::from_millis(150)).unwrap();
        assert_eq!(pasted, Pasted { copied: true, typed: true, note: None });
        assert!(
            started.elapsed() >= Duration::from_millis(150),
            "tiene que esperar a que el lanzador devuelva el foco"
        );
        // `wtype -- 🔥`: el `--` evita que algo se tome por una opción.
        assert_eq!(std::fs::read_to_string(dir.join("typed.txt")).unwrap().trim(), "-- 🔥");
        // Cuando se escribió, el emoji ya estaba copiado (se copia primero).
        assert_eq!(std::fs::read_to_string(dir.join("clip_when_typed.txt")).unwrap(), "🔥");
        assert_eq!(std::fs::read_to_string(dir.join("clip.txt")).unwrap(), "🔥");
        // Con UTF-8 garantizado: wtype no puede leer un emoji en la configuración regional `C`.
        assert_eq!(std::fs::read_to_string(dir.join("locale.txt")).unwrap().trim(), "C.UTF-8");
        // Una secuencia con varios puntos de código (👨‍💻) viaja entera.
        paste("👨‍💻", &path, Duration::ZERO).unwrap();
        assert_eq!(std::fs::read_to_string(dir.join("typed.txt")).unwrap().trim(), "-- 👨‍💻");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn paste_refuses_what_is_not_in_the_table_and_runs_nothing() {
        let (dir, path) = paste_world("refuse", true, Some(""));
        for text in ["hola", "$(id)", "--help", "😀 😀", "", "🔥;ls"] {
            assert!(matches!(paste(text, &path, Duration::ZERO), Err(Error::Invalid(_))), "{text:?}");
        }
        assert!(
            !dir.join("typed.txt").exists() && !dir.join("clip.txt").exists(),
            "no se tiene que ejecutar nada"
        );
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn paste_falls_back_to_the_clipboard_when_it_cannot_type() {
        // Sin wtype: queda copiado y la nota dice qué hacer.
        let (dir, path) = paste_world("nowtype", true, None);
        let pasted = paste("🔥", &path, Duration::ZERO).unwrap();
        assert!(pasted.copied && !pasted.typed);
        let note = pasted.note.unwrap();
        assert!(note.contains("wtype") && note.contains("Ctrl+V"), "{note}");
        let _ = std::fs::remove_dir_all(&dir);

        // wtype que falla (el compositor no soporta el protocolo): se muestra lo que dijo.
        let (dir, path) = paste_world(
            "failing",
            true,
            Some("echo 'Compositor does not support the virtual keyboard protocol' >&2\nexit 1"),
        );
        let pasted = paste("🔥", &path, Duration::ZERO).unwrap();
        assert!(pasted.copied && !pasted.typed);
        assert!(
            pasted.note.unwrap().contains("does not support the virtual keyboard"),
            "se muestra lo que dijo wtype"
        );
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn paste_reports_what_failed_when_only_one_half_works() {
        // Sin wl-copy pero con wtype: se escribe igual, y se avisa que no se copió.
        foo_i18n::set_language("es");
        let (dir, path) = paste_world("nocopy", false, Some(""));
        let pasted = paste("🔥", &path, Duration::ZERO).unwrap();
        assert!(!pasted.copied && pasted.typed);
        assert!(pasted.note.unwrap().contains("no se pudo copiar"));
        let _ = std::fs::remove_dir_all(&dir);
        // Sin ninguno de los dos es un error.
        let (dir, path) = paste_world("neither", false, None);
        assert!(matches!(paste("🔥", &path, Duration::ZERO), Err(Error::Launch(_))));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn only_known_emojis_can_be_copied() {
        let path = [PathBuf::from("/no/hay/nada")];
        assert!(matches!(copy("hola", &path), Err(Error::Invalid(_))));
        assert!(matches!(copy("$(id)", &path), Err(Error::Invalid(_))));
        // Un emoji de la tabla pero sin `wl-copy`.
        assert!(matches!(copy("😀", &path), Err(Error::Launch(_))));
    }

    #[test]
    fn font_check_without_fc_list_does_not_complain() {
        assert!(font_available(&[PathBuf::from("/no/hay/nada")]));
    }
}
