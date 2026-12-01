//! El buscador del lanzador: junta aplicaciones, ventanas abiertas, archivos, paquetes y comandos
//! en una sola lista de resultados.
//!
//! La UI tiene una pestaña por tipo ([`Tab`]); sin pestaña (el CLI) se buscan aplicaciones y
//! ventanas abiertas. Un prefijo escrito pasa por encima de la pestaña (los del diseño, ADR 0016):
//!
//! | Se escribe | Busca |
//! |---|---|
//! | `:texto` | emojis |
//! | `!texto` | paquetes (repositorios, AUR y Flatpak) |
//! | `;texto` | el historial del portapapeles |
//!
//! Y, solo con `launcher.extras` (lo que foo tenía y el diseño no):
//!
//! | Se escribe | Busca |
//! |---|---|
//! | `w texto` | solo ventanas abiertas |
//! | `f texto` | solo archivos y carpetas |
//! | `e texto` | emojis |
//! | `p texto` | paquetes |
//! | `> comando` | ofrece ejecutar el comando |
//! | `>> comando` | ofrece ejecutarlo dentro de un terminal |
//!
//! Cada resultado trae `action`: el comando de `foo` que lo activa (`["launch", id]`,
//! `["focus", "window", "12"]`, `["open", ruta]`, `["run", comando]`,
//! `["package", "install", nombre]`, `["emoji", "paste", emoji]`). Así la UI no tiene que saber qué hace cada tipo: ejecuta
//! `foo <action>`.

use std::path::Path;

use foo_i18n::t;
use serde::{Deserialize, Serialize};

use crate::clipboard::{Clip, ClipKind};
use crate::desktop::App;
use crate::emoji;
use crate::files::{self, Index};
use crate::history::History;
use crate::packages;
use crate::search;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Kind {
    App,
    Window,
    File,
    Folder,
    Command,
    Package,
    Emoji,
    /// Una entrada del historial del portapapeles.
    Clip,
}

/// Un resultado.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Item {
    pub kind: Kind,
    pub title: String,
    pub subtitle: Option<String>,
    /// Nombre de ícono del tema (o ruta), si se conoce.
    pub icon: Option<String>,
    /// Argumentos de `foo` que activan el resultado.
    pub action: Vec<String>,
    /// Una etiqueta corta que la UI muestra en vez del nombre del tipo (`instalado`, `AUR`...).
    pub tag: Option<String>,
    /// La otra acción del resultado: «Quitar» en un paquete instalado, borrar una entrada del
    /// portapapeles (Supr).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub secondary: Option<Vec<String>>,
    /// Un paquete: sus datos, para dibujar el repositorio y la descripción por separado.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub package: Option<packages::Package>,
    /// Una entrada del portapapeles: qué es (texto, código, color o imagen).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub clip: Option<ClipKind>,
}

impl Item {
    fn new(
        kind: Kind,
        title: String,
        subtitle: Option<String>,
        icon: Option<String>,
        action: Vec<String>,
    ) -> Item {
        Item { kind, title, subtitle, icon, action, tag: None, secondary: None, package: None, clip: None }
    }
}

/// Una pestaña de la UI: el tipo de cosa que se busca cuando no se escribe un prefijo.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tab {
    Apps,
    Windows,
    Files,
    Emoji,
    Packages,
    Clipboard,
}

impl Tab {
    pub fn from_name(name: &str) -> Option<Tab> {
        match name {
            "apps" => Some(Tab::Apps),
            "windows" => Some(Tab::Windows),
            "files" => Some(Tab::Files),
            "emoji" => Some(Tab::Emoji),
            "packages" => Some(Tab::Packages),
            "clipboard" => Some(Tab::Clipboard),
            _ => None,
        }
    }

    /// Lo que se busca en esta pestaña sin prefijo. Ventanas y Archivos son de `launcher.extras`:
    /// sin eso buscan aplicaciones.
    pub fn mode(self, extras: bool) -> Mode {
        match self {
            Tab::Apps => Mode::Apps,
            Tab::Windows if extras => Mode::Windows,
            Tab::Files if extras => Mode::Files,
            Tab::Windows | Tab::Files => Mode::Apps,
            Tab::Emoji => Mode::Emoji,
            Tab::Packages => Mode::Packages,
            Tab::Clipboard => Mode::Clipboard,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    /// Aplicaciones y ventanas (lo que busca el CLI sin pestaña).
    Mixed,
    /// Solo aplicaciones.
    Apps,
    Windows,
    Files,
    Emoji,
    Packages,
    Clipboard,
    Command {
        terminal: bool,
    },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Parsed {
    pub mode: Mode,
    pub text: String,
}

/// Separa el prefijo del modo del texto a buscar. Sin prefijo, el modo es mixto. Reconoce todos
/// los prefijos (también los de `launcher.extras`).
pub fn parse(query: &str) -> Parsed {
    parse_in(query, Mode::Mixed, true)
}

/// Como [`parse`], pero sin prefijo el modo es `default` (el de la pestaña activa). Sin `extras`
/// solo valen los prefijos del diseño (`:`, `!`, `;`).
pub fn parse_in(query: &str, default: Mode, extras: bool) -> Parsed {
    let q = query.trim_start();
    let (mode, rest) = if let Some(rest) = q.strip_prefix(':') {
        (Mode::Emoji, rest)
    } else if let Some(rest) = q.strip_prefix('!') {
        (Mode::Packages, rest)
    } else if let Some(rest) = q.strip_prefix(';') {
        (Mode::Clipboard, rest)
    } else if !extras {
        (default, q)
    } else if let Some(rest) = q.strip_prefix(">>") {
        (Mode::Command { terminal: true }, rest)
    } else if let Some(rest) = q.strip_prefix('>') {
        (Mode::Command { terminal: false }, rest)
    } else if let Some(rest) = q.strip_prefix("w ") {
        (Mode::Windows, rest)
    } else if let Some(rest) = q.strip_prefix("f ") {
        (Mode::Files, rest)
    } else if let Some(rest) = q.strip_prefix("e ") {
        (Mode::Emoji, rest)
    } else if let Some(rest) = q.strip_prefix("p ") {
        (Mode::Packages, rest)
    } else {
        (default, q)
    };
    // `w` o `f` solos (todavía sin espacio) son una búsqueda común: puede ser una aplicación.
    Parsed { mode, text: rest.trim().to_string() }
}

/// Lo que se va a buscar con `query` en la pestaña `tab` (sin pestaña, lo mixto del CLI). `food` lo
/// usa para saber qué preparar antes de buscar (el índice de archivos, la fuente de emojis).
pub fn mode_for(query: &str, tab: Option<Tab>, extras: bool) -> Mode {
    parse_in(query, tab.map_or(Mode::Mixed, |t| t.mode(extras)), extras).mode
}

/// Una ventana abierta, tal como la ve el compositor.
#[derive(Debug, Clone)]
pub struct WindowInfo {
    pub id: u64,
    pub title: String,
    pub app_id: String,
    /// Nombre o número del workspace donde está, para mostrarlo.
    pub workspace: Option<String>,
}

/// Estado del índice de archivos al momento de buscar.
pub enum FilesState<'a> {
    /// La búsqueda de archivos está apagada en la configuración.
    Disabled,
    /// Se está armando por primera vez.
    Indexing,
    Ready(&'a Index),
}

/// Todo lo que hace falta para buscar.
pub struct Context<'a> {
    pub apps: &'a [App],
    pub history: &'a History,
    pub now: u64,
    pub windows: &'a [WindowInfo],
    pub files: FilesState<'a>,
    pub home: Option<&'a Path>,
    /// Hay una fuente que dibuja emojis. Si no, se avisa: se verían como cuadros.
    pub emoji_font: bool,
    /// Busca paquetes (`texto`, cuántos). `None` si no se puede (por ejemplo, en las pruebas).
    #[allow(clippy::type_complexity)]
    pub packages: Option<&'a dyn Fn(&str, usize) -> packages::Found>,
    /// El historial del portapapeles (`texto`, cuántos); `None` adentro si no hay `cliphist`.
    #[allow(clippy::type_complexity)]
    pub clipboard: Option<&'a dyn Fn(&str, usize) -> Option<Vec<Clip>>>,
    /// `launcher.extras`: las pestañas y los prefijos que el diseño no tiene.
    pub extras: bool,
    /// `launcher.emoji = type`: elegir un emoji lo copia **y** lo escribe; si no, solo lo copia.
    pub emoji_types: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct Output {
    pub results: Vec<Item>,
    /// Un aviso para mostrar en vez de resultados (por ejemplo "Indexando archivos…").
    pub note: Option<String>,
    /// Cuántos coinciden en total (en Aplicaciones), aunque se muestren menos.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub total: Option<usize>,
}

/// Busca `query` y devuelve hasta `limit` resultados: aplicaciones y ventanas, salvo que un prefijo
/// pida otra cosa.
pub fn search(ctx: &Context, query: &str, limit: usize) -> Output {
    search_in(ctx, query, limit, None)
}

/// Como [`search`], pero con la pestaña activa de la UI: sin prefijo, busca solo lo de esa pestaña.
pub fn search_in(ctx: &Context, query: &str, limit: usize, tab: Option<Tab>) -> Output {
    let parsed = parse_in(query, tab.map_or(Mode::Mixed, |t| t.mode(ctx.extras)), ctx.extras);
    match parsed.mode {
        Mode::Mixed => Output { results: mixed(ctx, &parsed.text, limit), ..Output::default() },
        Mode::Apps => {
            let mut found = search::search_scored(ctx.apps, &parsed.text, ctx.history, ctx.now, usize::MAX);
            let total = found.len();
            found.truncate(limit);
            Output {
                results: found.into_iter().map(|(_, app)| app_item(app)).collect(),
                note: None,
                total: Some(total),
            }
        }
        Mode::Emoji => {
            let found = emoji::search(emoji::all(), &parsed.text, limit, ctx.history, ctx.now);
            let note = (!ctx.emoji_font && !found.is_empty()).then(|| t!("apps-launcher-no-emoji-font"));
            let results = found.into_iter().map(|e| emoji_item(e, ctx.emoji_types)).collect();
            Output { results, note, total: None }
        }
        Mode::Packages => match ctx.packages {
            None => Output { note: Some(t!("apps-launcher-packages-unavailable")), ..Output::default() },
            Some(search_packages) => {
                let found = search_packages(&parsed.text, limit);
                let note = (!found.notes.is_empty()).then(|| found.notes.join(" "));
                Output { results: found.packages.iter().map(package_item).collect(), note, total: None }
            }
        },
        Mode::Clipboard => match ctx.clipboard.and_then(|list| list(&parsed.text, limit)) {
            None => Output { note: Some(t!("apps-launcher-clipboard-unavailable")), ..Output::default() },
            Some(clips) => {
                let note = clips.is_empty().then(|| {
                    if parsed.text.is_empty() {
                        t!("apps-launcher-clipboard-empty")
                    } else {
                        t!("apps-launcher-clipboard-none")
                    }
                });
                Output { results: clips.iter().map(clip_item).collect(), note, total: None }
            }
        },
        Mode::Windows => {
            let mut hits: Vec<(f64, &WindowInfo)> = ctx
                .windows
                .iter()
                .filter_map(|w| {
                    let score = if parsed.text.is_empty() {
                        0.0
                    } else {
                        search::score_window(&parsed.text, &w.title, &w.app_id)?.score
                    };
                    Some((score, w))
                })
                .collect();
            hits.sort_by(|a, b| b.0.partial_cmp(&a.0).unwrap_or(std::cmp::Ordering::Equal));
            let results: Vec<Item> = hits.into_iter().take(limit).map(|(_, w)| window_item(w)).collect();
            let note = results.is_empty().then(|| t!("apps-launcher-no-windows"));
            Output { results, note, total: None }
        }
        Mode::Files => match &ctx.files {
            FilesState::Disabled => Output {
                note: Some(t!("apps-launcher-files-disabled", key = "launcher.files.enabled")),
                ..Output::default()
            },
            FilesState::Indexing => {
                Output { note: Some(t!("apps-launcher-files-indexing")), ..Output::default() }
            }
            FilesState::Ready(index) => {
                let found = files::search(index, &parsed.text, limit);
                let note = if parsed.text.chars().filter(|c| !c.is_whitespace()).count() < 2 {
                    Some(t!("apps-launcher-files-too-short"))
                } else if found.is_empty() {
                    Some(t!("apps-launcher-files-none"))
                } else {
                    None
                };
                let results = found.into_iter().map(|e| file_item(e, ctx.home)).collect();
                Output { results, note, total: None }
            }
        },
        Mode::Command { terminal } => {
            if parsed.text.is_empty() {
                return Output { note: Some(t!("apps-launcher-command-empty")), ..Output::default() };
            }
            let mut action = vec!["run".to_string()];
            if terminal {
                action.push("--terminal".to_string());
            }
            action.push(parsed.text.clone());
            let item = Item::new(
                Kind::Command,
                t!("apps-launcher-command-title", command = parsed.text.as_str()),
                Some(if terminal {
                    t!("apps-launcher-command-in-terminal")
                } else {
                    t!("apps-launcher-command-in-background")
                }),
                Some("utilities-terminal".into()),
                action,
            );
            Output { results: vec![item], ..Output::default() }
        }
    }
}

/// Aplicaciones y ventanas juntas, ordenadas por puntaje. Sin texto, solo las aplicaciones más
/// usadas. Una ventana de la aplicación que se busca va antes que la aplicación: si escribís
/// `fire` y Firefox ya está abierto, lo más probable es que quieras volver a esa ventana y no
/// abrir otra. Una ventana que solo coincide por el título no pasa por delante de una aplicación
/// que se llama así.
fn mixed(ctx: &Context, text: &str, limit: usize) -> Vec<Item> {
    let apps = search::search_scored(ctx.apps, text, ctx.history, ctx.now, limit);
    let mut all: Vec<(f64, Item)> = apps.into_iter().map(|(score, app)| (score, app_item(app))).collect();
    if !text.is_empty() {
        for window in ctx.windows {
            if let Some(found) = search::score_window(text, &window.title, &window.app_id) {
                let bonus = if found.by_app { 30.0 } else { 5.0 };
                all.push((found.score + bonus, window_item(window)));
            }
        }
    }
    all.sort_by(|a, b| b.0.partial_cmp(&a.0).unwrap_or(std::cmp::Ordering::Equal));
    all.into_iter().take(limit).map(|(_, item)| item).collect()
}

fn app_item(app: &App) -> Item {
    Item::new(
        Kind::App,
        app.name.clone(),
        app.comment.clone().or_else(|| app.generic_name.clone()),
        app.icon.clone(),
        vec!["launch".into(), app.id.clone()],
    )
}

fn window_item(window: &WindowInfo) -> Item {
    let title = if window.title.is_empty() { window.app_id.clone() } else { window.title.clone() };
    let app_id = &window.app_id;
    let subtitle = match (app_id.is_empty(), &window.workspace) {
        (false, Some(w)) => Some(t!("apps-launcher-window-app-workspace", app_id = app_id, workspace = w)),
        (false, None) => Some(app_id.clone()),
        (true, Some(w)) => Some(t!("apps-launcher-window-workspace", workspace = w)),
        (true, None) => None,
    };
    Item::new(
        Kind::Window,
        title,
        subtitle,
        (!window.app_id.is_empty()).then(|| window.app_id.to_lowercase()),
        vec!["focus".into(), "window".into(), window.id.to_string()],
    )
}

fn file_item(entry: &files::Entry, home: Option<&Path>) -> Item {
    Item::new(
        if entry.is_dir { Kind::Folder } else { Kind::File },
        entry.name.clone(),
        entry.path.parent().map(|dir| files::tilde(dir, home)),
        Some(if entry.is_dir { "folder" } else { "text-x-generic" }.into()),
        vec!["open".into(), entry.path.display().to_string()],
    )
}

/// Un emoji. El título es el emoji mismo (la UI lo dibuja grande) y activarlo lo copia al
/// portapapeles y, con `types` (`launcher.emoji = type`), además lo escribe en la ventana de antes.
fn emoji_item(emoji: &emoji::Emoji, types: bool) -> Item {
    Item::new(
        Kind::Emoji,
        emoji.emoji.clone(),
        // El nombre en el idioma de la interfaz: la tabla trae español e inglés.
        Some(if foo_i18n::current().locale().starts_with("es") {
            emoji.name_es.clone()
        } else {
            emoji.name_en.clone()
        }),
        None,
        vec!["emoji".into(), if types { "paste" } else { "copy" }.into(), emoji.emoji.clone()],
    )
}

/// Una entrada del portapapeles: activarla la vuelve a copiar; la acción secundaria (Supr) la borra.
fn clip_item(clip: &Clip) -> Item {
    let (title, subtitle) = if clip.kind == ClipKind::Image {
        let format = clip.format.as_deref().unwrap_or("").to_uppercase();
        let size = clip.size.as_deref().unwrap_or("");
        let title = t!("apps-launcher-clip-image-title", format = format.as_str(), size = size);
        let subtitle = match &clip.dimensions {
            Some(d) => t!("apps-launcher-clip-image", dimensions = d.replace('x', "×").as_str()),
            None => t!("apps-launcher-clip-image-plain"),
        };
        (title, subtitle)
    } else {
        (clip.preview.clone(), t!("apps-launcher-clip-text"))
    };
    let mut item = Item::new(
        Kind::Clip,
        title,
        Some(subtitle),
        None,
        vec!["clipboard".into(), "copy".into(), clip.id.clone()],
    );
    item.secondary = Some(vec!["clipboard".into(), "delete".into(), clip.id.clone()]);
    item.clip = Some(clip.kind);
    item
}

/// Un paquete. Si ya está instalado, activarlo muestra su información; si no, lo instala (en
/// segundo plano, ver [`packages`]). Los del AUR y los de Flatpak llevan `--aur` o `--flatpak`: sin
/// bandera es del gestor de la distribución, que `foo` detecta al ejecutar.
fn package_item(package: &packages::Package) -> Item {
    // AUR, Flatpak y CachyOS son nombres propios: no se traducen.
    let tag = if package.installed {
        t!("apps-launcher-tag-installed")
    } else if package.is_aur() {
        "AUR".to_string()
    } else if package.is_flatpak() {
        "Flatpak".to_string()
    } else if package.repo.starts_with("cachyos") {
        "CachyOS".to_string()
    } else {
        t!("apps-launcher-tag-repo")
    };
    // Un paquete del AUR ya instalado es un paquete más del gestor: su información no necesita bandera.
    let verb = if package.installed { "info" } else { "install" };
    let mut action = vec!["package".to_string(), verb.to_string()];
    if package.is_flatpak() {
        action.push("--flatpak".to_string());
    } else if package.is_aur() && !package.installed {
        action.push("--aur".to_string());
    }
    action.push(package.name.clone());
    // Un paquete instalado se puede quitar («Quitar» en el artboard «Launcher»).
    let secondary = package.installed.then(|| {
        let mut remove = vec!["package".to_string(), "remove".to_string()];
        if package.is_flatpak() {
            remove.push("--flatpak".to_string());
        }
        remove.push(package.name.clone());
        remove
    });
    let mut item = Item::new(
        Kind::Package,
        package.name.clone(),
        Some(format!("{} {} · {}", package.repo, package.version, package.description)),
        Some("package-x-generic".into()),
        action,
    );
    item.tag = Some(tag);
    item.secondary = secondary;
    item.package = Some(package.clone());
    item
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::files::Options;

    fn app(id: &str, name: &str) -> App {
        App {
            id: format!("{id}.desktop"),
            name: name.into(),
            comment: Some(format!("Comentario de {name}")),
            exec: id.into(),
            ..App::default()
        }
    }

    fn window(id: u64, title: &str, app_id: &str, workspace: &str) -> WindowInfo {
        WindowInfo { id, title: title.into(), app_id: app_id.into(), workspace: Some(workspace.into()) }
    }

    struct World {
        apps: Vec<App>,
        history: History,
        windows: Vec<WindowInfo>,
        index: Index,
    }

    fn world() -> World {
        // Un directorio por llamada: los tests corren en paralelo.
        static NEXT: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
        let n = NEXT.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        let root = std::env::temp_dir().join(format!("foo-launcher-test-{}-{n}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(root.join("Documentos")).unwrap();
        std::fs::write(root.join("Documentos/informe anual.pdf"), "x").unwrap();
        std::fs::write(root.join("Firefox notas.txt"), "x").unwrap();
        World {
            apps: vec![app("firefox", "Firefox"), app("foot", "Foot"), app("calc", "Calculadora")],
            history: History::default(),
            windows: vec![
                window(11, "Mozilla Firefox", "firefox", "1"),
                window(12, "Cuentas del mes - Calculadora", "calc", "2"),
                window(13, "", "foot", "2"),
            ],
            index: files::build(&Options::new(vec![root])),
        }
    }

    fn ctx<'a>(w: &'a World, files: FilesState<'a>) -> Context<'a> {
        Context {
            apps: &w.apps,
            history: &w.history,
            now: 0,
            windows: &w.windows,
            files,
            home: None,
            emoji_font: true,
            packages: None,
            clipboard: None,
            // Las pruebas de antes usan los prefijos de foo (`w `, `f `, `>`…).
            extras: true,
            emoji_types: true,
        }
    }

    fn pkg(name: &str, repo: &str, installed: bool) -> packages::Package {
        packages::Package {
            name: name.into(),
            repo: repo.into(),
            version: "1.0-1".into(),
            description: format!("Descripción de {name}"),
            installed,
            source: if repo == "aur" { packages::Source::Aur } else { packages::Source::Repo },
        }
    }

    fn flatpak_pkg(app_id: &str, installed: bool) -> packages::Package {
        packages::Package {
            name: app_id.into(),
            repo: "flathub".into(),
            version: "2.0".into(),
            description: format!("App: {app_id}"),
            installed,
            source: packages::Source::Flatpak,
        }
    }

    fn titles(output: &Output) -> Vec<&str> {
        output.results.iter().map(|i| i.title.as_str()).collect()
    }

    #[test]
    fn parses_prefixes() {
        assert_eq!(parse("firefox"), Parsed { mode: Mode::Mixed, text: "firefox".into() });
        assert_eq!(parse("  w  fire "), Parsed { mode: Mode::Windows, text: "fire".into() });
        assert_eq!(parse("f informe"), Parsed { mode: Mode::Files, text: "informe".into() });
        assert_eq!(parse("p kitty"), Parsed { mode: Mode::Packages, text: "kitty".into() });
        assert_eq!(parse("e gato"), Parsed { mode: Mode::Emoji, text: "gato".into() });
        // `p` o `f` sin espacio todavía son una búsqueda común.
        assert_eq!(parse("pcm"), Parsed { mode: Mode::Mixed, text: "pcm".into() });
        // Sin prefijo manda el modo por defecto (el de la pestaña).
        assert_eq!(
            parse_in("kitty", Mode::Windows, true),
            Parsed { mode: Mode::Windows, text: "kitty".into() }
        );
        assert_eq!(
            parse_in("f kitty", Mode::Windows, true),
            Parsed { mode: Mode::Files, text: "kitty".into() }
        );
        // Los del diseño: `:` emojis, `!` paquetes, `;` portapapeles, sin espacio.
        assert_eq!(parse(":fuego"), Parsed { mode: Mode::Emoji, text: "fuego".into() });
        assert_eq!(parse("!android"), Parsed { mode: Mode::Packages, text: "android".into() });
        assert_eq!(parse(";git"), Parsed { mode: Mode::Clipboard, text: "git".into() });
        // Sin `launcher.extras` los de foo no son prefijos: se busca el texto tal cual.
        assert_eq!(
            parse_in("w kitty", Mode::Apps, false),
            Parsed { mode: Mode::Apps, text: "w kitty".into() }
        );
        assert_eq!(parse_in("> ls", Mode::Apps, false), Parsed { mode: Mode::Apps, text: "> ls".into() });
        assert_eq!(parse_in("!kitty", Mode::Apps, false).mode, Mode::Packages);
        assert_eq!(
            parse("> ls -la"),
            Parsed { mode: Mode::Command { terminal: false }, text: "ls -la".into() }
        );
        assert_eq!(parse(">>htop"), Parsed { mode: Mode::Command { terminal: true }, text: "htop".into() });
        // `w` o `f` sin espacio todavía no son un prefijo: pueden ser el comienzo de una aplicación.
        assert_eq!(parse("w"), Parsed { mode: Mode::Mixed, text: "w".into() });
        assert_eq!(parse("fox"), Parsed { mode: Mode::Mixed, text: "fox".into() });
        assert_eq!(parse(""), Parsed { mode: Mode::Mixed, text: String::new() });
    }

    #[test]
    fn mixed_puts_the_open_window_before_the_app() {
        foo_i18n::set_language("es");
        let w = world();
        let out = search(&ctx(&w, FilesState::Disabled), "fire", 10);
        assert_eq!(titles(&out), ["Mozilla Firefox", "Firefox"]);
        assert_eq!(out.results[0].kind, Kind::Window);
        assert_eq!(out.results[0].action, ["focus", "window", "11"]);
        assert_eq!(out.results[0].subtitle.as_deref(), Some("firefox · workspace 1"));
        assert_eq!(out.results[1].action, ["launch", "firefox.desktop"]);
    }

    #[test]
    fn mixed_without_text_lists_only_apps() {
        let w = world();
        let out = search(&ctx(&w, FilesState::Disabled), "", 10);
        assert!(out.results.iter().all(|i| i.kind == Kind::App));
        assert_eq!(out.results.len(), 3);
    }

    #[test]
    fn windows_mode_lists_and_filters_windows() {
        let w = world();
        let all = search(&ctx(&w, FilesState::Disabled), "w ", 10);
        assert_eq!(all.results.len(), 3);
        // Una ventana sin título se muestra con el nombre de su aplicación.
        assert!(titles(&all).contains(&"foot"));
        let some = search(&ctx(&w, FilesState::Disabled), "w cuentas", 10);
        assert_eq!(titles(&some), ["Cuentas del mes - Calculadora"]);
        let none = search(&ctx(&w, FilesState::Disabled), "w zzzz", 10);
        assert!(none.results.is_empty() && none.note.is_some());
    }

    #[test]
    fn files_mode_depends_on_the_index_state() {
        foo_i18n::set_language("es");
        let w = world();
        let off = search(&ctx(&w, FilesState::Disabled), "f informe", 10);
        assert!(off.results.is_empty() && off.note.unwrap().contains("apagada"));
        let building = search(&ctx(&w, FilesState::Indexing), "f informe", 10);
        assert_eq!(building.note.as_deref(), Some("Indexando archivos…"));
        let ready = search(&ctx(&w, FilesState::Ready(&w.index)), "f informe", 10);
        assert_eq!(titles(&ready), ["informe anual.pdf"]);
        assert_eq!(ready.results[0].kind, Kind::File);
        assert_eq!(ready.results[0].action[0], "open");
        assert!(ready.results[0].action[1].ends_with("Documentos/informe anual.pdf"));
        let folder = search(&ctx(&w, FilesState::Ready(&w.index)), "f documentos", 10);
        assert_eq!(folder.results[0].kind, Kind::Folder);
        let short = search(&ctx(&w, FilesState::Ready(&w.index)), "f i", 10);
        assert!(short.results.is_empty() && short.note.unwrap().contains("dos letras"));
        let missing = search(&ctx(&w, FilesState::Ready(&w.index)), "f nadaqueverque", 10);
        assert!(missing.note.unwrap().contains("No se encontraron"));
    }

    #[test]
    fn files_do_not_mix_into_the_default_search() {
        let w = world();
        // `Firefox notas.txt` existe, pero sin prefijo solo salen aplicaciones y ventanas.
        let out = search(&ctx(&w, FilesState::Ready(&w.index)), "firefox", 10);
        assert!(out.results.iter().all(|i| i.kind != Kind::File));
    }

    #[test]
    fn command_mode_offers_to_run_it() {
        foo_i18n::set_language("es");
        let w = world();
        let run = search(&ctx(&w, FilesState::Disabled), "> echo hola | tr a-z A-Z", 10);
        assert_eq!(run.results.len(), 1);
        assert_eq!(run.results[0].kind, Kind::Command);
        assert_eq!(run.results[0].action, ["run", "echo hola | tr a-z A-Z"]);
        let term = search(&ctx(&w, FilesState::Disabled), ">> htop", 10);
        assert_eq!(term.results[0].action, ["run", "--terminal", "htop"]);
        assert_eq!(term.results[0].subtitle.as_deref(), Some("dentro de un terminal"));
        let empty = search(&ctx(&w, FilesState::Disabled), ">", 10);
        assert!(empty.results.is_empty() && empty.note.is_some());
    }

    #[test]
    fn each_tab_searches_only_its_own_kind() {
        let w = world();
        let c = ctx(&w, FilesState::Ready(&w.index));
        // Aplicaciones: solo aplicaciones, aunque haya una ventana de Firefox abierta.
        let apps = search_in(&c, "fire", 10, Some(Tab::Apps));
        assert_eq!(titles(&apps), ["Firefox"]);
        assert_eq!(apps.results[0].kind, Kind::App);
        // Ventanas: solo ventanas.
        let windows = search_in(&c, "fire", 10, Some(Tab::Windows));
        assert_eq!(titles(&windows), ["Mozilla Firefox"]);
        // Archivos: solo archivos.
        let files = search_in(&c, "informe", 10, Some(Tab::Files));
        assert_eq!(titles(&files), ["informe anual.pdf"]);
        // Sin pestaña (el CLI) se mezclan aplicaciones y ventanas, como antes.
        assert_eq!(titles(&search_in(&c, "fire", 10, None)), ["Mozilla Firefox", "Firefox"]);
    }

    #[test]
    fn a_typed_prefix_wins_over_the_tab() {
        let w = world();
        let c = ctx(&w, FilesState::Disabled);
        let out = search_in(&c, "w cuentas", 10, Some(Tab::Apps));
        assert_eq!(titles(&out), ["Cuentas del mes - Calculadora"]);
        // `>` también funciona desde cualquier pestaña.
        let run = search_in(&c, "> ls", 10, Some(Tab::Files));
        assert_eq!(run.results[0].kind, Kind::Command);
    }

    #[test]
    fn packages_become_items_with_tag_and_action() {
        foo_i18n::set_language("es");
        let w = world();
        let fake = |query: &str, _limit: usize| {
            assert_eq!(query, "kitty");
            packages::Found {
                packages: vec![
                    pkg("kitty", "extra", true),
                    pkg("kitty-extras", "cachyos-v3", false),
                    pkg("kitty-git", "aur", false),
                    pkg("kitty-lib", "core", false),
                    flatpak_pkg("org.example.Kitty", false),
                    flatpak_pkg("org.example.Instalado", true),
                ],
                notes: vec!["El AUR no está disponible (falta yay o paru).".into()],
            }
        };
        let c = Context { packages: Some(&fake), ..ctx(&w, FilesState::Disabled) };
        let out = search_in(&c, "kitty", 10, Some(Tab::Packages));
        assert_eq!(
            titles(&out),
            ["kitty", "kitty-extras", "kitty-git", "kitty-lib", "org.example.Kitty", "org.example.Instalado"]
        );
        assert!(out.results.iter().all(|i| i.kind == Kind::Package));
        let tags: Vec<_> = out.results.iter().map(|i| i.tag.as_deref().unwrap()).collect();
        assert_eq!(tags, ["instalado", "CachyOS", "AUR", "Repo", "Flatpak", "instalado"]);
        // Instalado: muestra la información. Los demás se instalan, el del AUR con `--aur`.
        assert_eq!(out.results[0].action, ["package", "info", "kitty"]);
        assert_eq!(out.results[1].action, ["package", "install", "kitty-extras"]);
        assert_eq!(out.results[2].action, ["package", "install", "--aur", "kitty-git"]);
        assert_eq!(out.results[2].subtitle.as_deref(), Some("aur 1.0-1 · Descripción de kitty-git"));
        // Flatpak: con `--flatpak`, tanto para instalar como para ver la información.
        assert_eq!(out.results[4].action, ["package", "install", "--flatpak", "org.example.Kitty"]);
        assert_eq!(out.results[5].action, ["package", "info", "--flatpak", "org.example.Instalado"]);
        assert_eq!(out.note.as_deref(), Some("El AUR no está disponible (falta yay o paru)."));
        // Los instalados se pueden quitar; los datos del paquete van aparte para dibujarlos.
        assert_eq!(
            out.results[0].secondary.as_deref(),
            Some(&["package".to_string(), "remove".into(), "kitty".into()][..])
        );
        assert_eq!(
            out.results[5].secondary.as_deref(),
            Some(
                &["package".to_string(), "remove".into(), "--flatpak".into(), "org.example.Instalado".into()]
                    [..]
            )
        );
        assert!(out.results[1].secondary.is_none());
        assert_eq!(out.results[2].package.as_ref().unwrap().repo, "aur");
        // Con el prefijo `p ` desde otra pestaña.
        assert_eq!(titles(&search_in(&c, "p kitty", 10, Some(Tab::Apps))).len(), 6);
        // Sin forma de buscar paquetes se avisa.
        let none = search_in(&ctx(&w, FilesState::Disabled), "p kitty", 10, None);
        assert!(none.results.is_empty() && none.note.is_some());
    }

    #[test]
    fn the_emoji_tab_returns_emojis_that_copy_themselves() {
        foo_i18n::set_language("es");
        let w = world();
        let c = ctx(&w, FilesState::Disabled);
        let out = search_in(&c, "fuego", 5, Some(Tab::Emoji));
        assert_eq!(out.results[0].kind, Kind::Emoji);
        assert_eq!(out.results[0].title, "🔥");
        assert_eq!(out.results[0].subtitle.as_deref(), Some("fuego"));
        assert_eq!(out.results[0].action, ["emoji", "paste", "🔥"]);
        assert!(out.note.is_none());
        // Con el prefijo desde otra pestaña, y sin texto lista emojis.
        assert_eq!(search_in(&c, "e fuego", 5, Some(Tab::Apps)).results[0].title, "🔥");
        assert_eq!(search_in(&c, "", 7, Some(Tab::Emoji)).results.len(), 7);
        // Sin una fuente de emojis se avisa, pero los resultados salen igual.
        let no_font = Context { emoji_font: false, ..ctx(&w, FilesState::Disabled) };
        let warned = search_in(&no_font, "fuego", 5, Some(Tab::Emoji));
        assert_eq!(warned.results[0].title, "🔥");
        assert!(warned.note.unwrap().contains("fuente de emojis"));
        // Sin resultados no hay nada que avisar.
        assert!(search_in(&no_font, "zzzzxq", 5, Some(Tab::Emoji)).note.is_none());
    }

    #[test]
    fn the_files_tab_asks_for_the_index_without_a_prefix() {
        // Lo que dejaba «Indexando archivos…» para siempre: food solo armaba el índice si se
        // escribía `f `, pero la UI saca el prefijo y manda la pestaña.
        assert_eq!(mode_for("informe", Some(Tab::Files), true), Mode::Files);
        assert_eq!(mode_for("f informe", None, true), Mode::Files);
        assert_eq!(mode_for("informe", Some(Tab::Files), false), Mode::Apps);
        assert_eq!(mode_for(":gato", Some(Tab::Apps), false), Mode::Emoji);
    }

    #[test]
    fn without_extras_only_the_design_tabs_exist() {
        let w = world();
        let c = Context { extras: false, ..ctx(&w, FilesState::Ready(&w.index)) };
        // Ventanas y Archivos buscan aplicaciones; `w ` y `>` no son prefijos.
        assert!(search_in(&c, "fire", 10, Some(Tab::Windows)).results.iter().all(|i| i.kind == Kind::App));
        assert!(search_in(&c, "informe", 10, Some(Tab::Files)).results.iter().all(|i| i.kind == Kind::App));
        assert!(search_in(&c, "> ls", 10, Some(Tab::Apps)).results.iter().all(|i| i.kind != Kind::Command));
        // `:` sí: es del diseño.
        assert_eq!(search_in(&c, ":fuego", 3, Some(Tab::Apps)).results[0].title, "🔥");
    }

    #[test]
    fn apps_say_how_many_match_in_total() {
        let w = world();
        let out = search_in(&ctx(&w, FilesState::Disabled), "", 2, Some(Tab::Apps));
        assert_eq!(out.results.len(), 2);
        assert_eq!(out.total, Some(3));
    }

    #[test]
    fn emojis_copy_unless_they_are_set_to_type() {
        let w = world();
        let c = Context { emoji_types: false, ..ctx(&w, FilesState::Disabled) };
        assert_eq!(search_in(&c, "fuego", 1, Some(Tab::Emoji)).results[0].action, ["emoji", "copy", "🔥"]);
    }

    #[test]
    fn the_clipboard_tab_lists_cliphist() {
        foo_i18n::set_language("es");
        let w = world();
        let list = |query: &str, limit: usize| {
            let clips = crate::clipboard::parse_list(
                "9\tgit status\n8\t[[ binary data 241 KiB png 1920x1080 ]]\n7\t#D0BCFF\n",
                &|word| word == "git",
            );
            Some(crate::clipboard::filter(clips, query, limit))
        };
        let c = Context { clipboard: Some(&list), ..ctx(&w, FilesState::Disabled) };
        let out = search_in(&c, "", 10, Some(Tab::Clipboard));
        assert_eq!(titles(&out), ["git status", "Imagen PNG de 241 KiB", "#D0BCFF"]);
        assert_eq!(out.results[0].clip, Some(ClipKind::Code));
        assert_eq!(out.results[0].subtitle.as_deref(), Some("Texto"));
        assert_eq!(out.results[1].subtitle.as_deref(), Some("Imagen · 1920×1080"));
        assert_eq!(out.results[0].action, ["clipboard", "copy", "9"]);
        assert_eq!(
            out.results[0].secondary.as_deref(),
            Some(&["clipboard".to_string(), "delete".into(), "9".into()][..])
        );
        // Con `;` desde otra pestaña, y lo que no coincide avisa.
        assert_eq!(search_in(&c, ";git", 10, Some(Tab::Apps)).results.len(), 1);
        assert!(search_in(&c, "zzz", 10, Some(Tab::Clipboard)).note.is_some());
        // Sin cliphist se avisa.
        let none = search_in(&ctx(&w, FilesState::Disabled), "", 10, Some(Tab::Clipboard));
        assert!(none.results.is_empty() && none.note.unwrap().contains("cliphist"));
    }

    #[test]
    fn respects_the_limit() {
        let w = world();
        assert_eq!(search(&ctx(&w, FilesState::Disabled), "w ", 2).results.len(), 2);
        assert_eq!(search(&ctx(&w, FilesState::Disabled), "", 1).results.len(), 1);
    }
}
