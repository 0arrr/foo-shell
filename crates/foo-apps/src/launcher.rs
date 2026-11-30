//! El buscador del lanzador: junta aplicaciones, ventanas abiertas, archivos, paquetes y comandos
//! en una sola lista de resultados.
//!
//! La UI tiene una pestaña por tipo ([`Tab`]); sin pestaña (el CLI) se buscan aplicaciones y
//! ventanas abiertas. Un prefijo escrito pasa por encima de la pestaña:
//!
//! | Se escribe | Busca |
//! |---|---|
//! | `w texto` | solo ventanas abiertas |
//! | `f texto` | solo archivos y carpetas |
//! | `e texto` | emojis |
//! | `p texto` | paquetes (repositorios y AUR) |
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
}

/// Una pestaña de la UI: el tipo de cosa que se busca cuando no se escribe un prefijo.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tab {
    Apps,
    Windows,
    Files,
    Emoji,
    Packages,
}

impl Tab {
    pub fn from_name(name: &str) -> Option<Tab> {
        match name {
            "apps" => Some(Tab::Apps),
            "windows" => Some(Tab::Windows),
            "files" => Some(Tab::Files),
            "emoji" => Some(Tab::Emoji),
            "packages" => Some(Tab::Packages),
            _ => None,
        }
    }

    fn mode(self) -> Mode {
        match self {
            Tab::Apps => Mode::Apps,
            Tab::Windows => Mode::Windows,
            Tab::Files => Mode::Files,
            Tab::Emoji => Mode::Emoji,
            Tab::Packages => Mode::Packages,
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
    Command {
        terminal: bool,
    },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Parsed {
    pub mode: Mode,
    pub text: String,
}

/// Separa el prefijo del modo del texto a buscar. Sin prefijo, el modo es mixto.
pub fn parse(query: &str) -> Parsed {
    parse_in(query, Mode::Mixed)
}

/// Como [`parse`], pero sin prefijo el modo es `default` (el de la pestaña activa).
pub fn parse_in(query: &str, default: Mode) -> Parsed {
    let q = query.trim_start();
    let (mode, rest) = if let Some(rest) = q.strip_prefix(">>") {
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
}

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct Output {
    pub results: Vec<Item>,
    /// Un aviso para mostrar en vez de resultados (por ejemplo "Indexando archivos…").
    pub note: Option<String>,
}

/// Busca `query` y devuelve hasta `limit` resultados: aplicaciones y ventanas, salvo que un prefijo
/// pida otra cosa.
pub fn search(ctx: &Context, query: &str, limit: usize) -> Output {
    search_in(ctx, query, limit, None)
}

/// Como [`search`], pero con la pestaña activa de la UI: sin prefijo, busca solo lo de esa pestaña.
pub fn search_in(ctx: &Context, query: &str, limit: usize, tab: Option<Tab>) -> Output {
    let parsed = parse_in(query, tab.map_or(Mode::Mixed, Tab::mode));
    match parsed.mode {
        Mode::Mixed => Output { results: mixed(ctx, &parsed.text, limit), note: None },
        Mode::Apps => {
            let found = search::search_scored(ctx.apps, &parsed.text, ctx.history, ctx.now, limit);
            Output { results: found.into_iter().map(|(_, app)| app_item(app)).collect(), note: None }
        }
        Mode::Emoji => {
            let found = emoji::search(emoji::all(), &parsed.text, limit, ctx.history, ctx.now);
            let note = (!ctx.emoji_font && !found.is_empty()).then(|| t!("apps-launcher-no-emoji-font"));
            Output { results: found.into_iter().map(emoji_item).collect(), note }
        }
        Mode::Packages => match ctx.packages {
            None => Output { results: vec![], note: Some(t!("apps-launcher-packages-unavailable")) },
            Some(search_packages) => {
                let found = search_packages(&parsed.text, limit);
                let note = (!found.notes.is_empty()).then(|| found.notes.join(" "));
                Output { results: found.packages.iter().map(package_item).collect(), note }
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
            Output { results, note }
        }
        Mode::Files => match &ctx.files {
            FilesState::Disabled => Output {
                results: vec![],
                note: Some(t!("apps-launcher-files-disabled", key = "launcher.files.enabled")),
            },
            FilesState::Indexing => {
                Output { results: vec![], note: Some(t!("apps-launcher-files-indexing")) }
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
                Output { results: found.into_iter().map(|e| file_item(e, ctx.home)).collect(), note }
            }
        },
        Mode::Command { terminal } => {
            if parsed.text.is_empty() {
                return Output { results: vec![], note: Some(t!("apps-launcher-command-empty")) };
            }
            let mut action = vec!["run".to_string()];
            if terminal {
                action.push("--terminal".to_string());
            }
            action.push(parsed.text.clone());
            let item = Item {
                kind: Kind::Command,
                title: t!("apps-launcher-command-title", command = parsed.text.as_str()),
                subtitle: Some(if terminal {
                    t!("apps-launcher-command-in-terminal")
                } else {
                    t!("apps-launcher-command-in-background")
                }),
                icon: Some("utilities-terminal".into()),
                action,
                tag: None,
            };
            Output { results: vec![item], note: None }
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
    Item {
        kind: Kind::App,
        title: app.name.clone(),
        subtitle: app.comment.clone().or_else(|| app.generic_name.clone()),
        icon: app.icon.clone(),
        action: vec!["launch".into(), app.id.clone()],
        tag: None,
    }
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
    Item {
        kind: Kind::Window,
        title,
        subtitle,
        icon: (!window.app_id.is_empty()).then(|| window.app_id.to_lowercase()),
        action: vec!["focus".into(), "window".into(), window.id.to_string()],
        tag: None,
    }
}

fn file_item(entry: &files::Entry, home: Option<&Path>) -> Item {
    Item {
        kind: if entry.is_dir { Kind::Folder } else { Kind::File },
        title: entry.name.clone(),
        subtitle: entry.path.parent().map(|dir| files::tilde(dir, home)),
        icon: Some(if entry.is_dir { "folder" } else { "text-x-generic" }.into()),
        action: vec!["open".into(), entry.path.display().to_string()],
        tag: None,
    }
}

/// Un emoji. El título es el emoji mismo (la UI lo dibuja grande) y activarlo lo copia al portapapeles.
fn emoji_item(emoji: &emoji::Emoji) -> Item {
    Item {
        kind: Kind::Emoji,
        title: emoji.emoji.clone(),
        // El nombre en el idioma de la interfaz: la tabla trae español e inglés.
        subtitle: Some(if foo_i18n::current().locale().starts_with("es") {
            emoji.name_es.clone()
        } else {
            emoji.name_en.clone()
        }),
        icon: None,
        action: vec!["emoji".into(), "paste".into(), emoji.emoji.clone()],
        tag: None,
    }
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
    Item {
        kind: Kind::Package,
        title: package.name.clone(),
        subtitle: Some(format!("{} {} · {}", package.repo, package.version, package.description)),
        icon: Some("package-x-generic".into()),
        action,
        tag: Some(tag),
    }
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
        assert_eq!(parse_in("kitty", Mode::Windows), Parsed { mode: Mode::Windows, text: "kitty".into() });
        assert_eq!(parse_in("f kitty", Mode::Windows), Parsed { mode: Mode::Files, text: "kitty".into() });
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
    fn respects_the_limit() {
        let w = world();
        assert_eq!(search(&ctx(&w, FilesState::Disabled), "w ", 2).results.len(), 2);
        assert_eq!(search(&ctx(&w, FilesState::Disabled), "", 1).results.len(), 1);
    }
}
